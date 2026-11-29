//! Tests read-only operator pages and retained evidence.
use super::*;
use analyte_model::{Digest, NamespacedId, ReceiptId, ReceiptMetadata, SampleId};
use analyte_store::{Audit, CachedOrder, OrderPage, Parked};

pub(super) fn encode(text: &str) -> String {
    text.bytes().map(|byte| format!("%{byte:02X}")).collect()
}
pub(super) fn csrf(html: &str) -> Result<String, Error> {
    Ok(html
        .split("name=\"csrf\"")
        .nth(1)
        .and_then(|s| s.split("value=\"").nth(1))
        .and_then(|s| s.split('"').next())
        .ok_or("CSRF field missing")?
        .to_owned())
}
pub(super) fn cookie(response: &str) -> Result<String, Error> {
    Ok(response
        .lines()
        .find_map(|line| line.strip_prefix("set-cookie: "))
        .and_then(|line| line.split(';').next())
        .ok_or("cookie missing")?
        .to_owned())
}

pub(super) async fn login(host: &str, bearer: &str) -> Result<String, Error> {
    let challenge = request(host, "/login", "", None).await?;
    assert!(challenge.starts_with("HTTP/1.1 401"));
    let csrf = csrf(&challenge)?;
    let challenge_cookie = cookie(&challenge)?;
    let response = request(
        host,
        "/login",
        &format!(
            "Cookie: {challenge_cookie}\r\nContent-Type: application/x-www-form-urlencoded\r\n"
        ),
        Some(&format!("csrf={}&token={}", encode(&csrf), encode(bearer))),
    )
    .await?;
    assert!(response.starts_with("HTTP/1.1 303"), "{response}");
    cookie(&response)
}

// Plan section 11, rules 2/10: lists never disclose bytes; every raw page needs
// its session's CSRF POST and a durable audit, including repeated views.
// Plan §11
#[tokio::test(flavor = "multi_thread")]
async fn raw_views_are_audited_and_lists_paginate() -> Result<(), Error> {
    let directory = crate::admin::private_tempdir()?;
    let bearer = crate::admin::rotate_token(directory.path())?;
    let limits = {
        let mut limits = analyte_fixtures::store_limits();
        limits.reserve_bytes = 1;
        limits.page_rows = 1;
        limits.busy_timeout = Duration::from_millis(100);
        limits
    };
    let store = Arc::new(
        analyte_store::Handle::start(
            directory.path().join("analyte.db"),
            limits,
            Box::new(Space),
            4,
            fixture_deadline()?,
        )
        .await
        .map_err(|error| format!("admin pages fixture migration: {error}"))?,
    );
    let (receipt_id, parked_id, other_receipt) = seed_pages(&store).await?;
    let (state, stop, owner, host) = start_pages_server(directory.path(), &store).await?;
    let session = login(&host, &bearer).await?;
    let auth = format!("Cookie: {session}\r\n");
    assert_paginated_lists(&host, &auth, parked_id).await?;
    assert_next_page_only_when_more(&host, &auth, parked_id).await?;
    let view =
        assert_raw_authorization(&host, &bearer, &auth, receipt_id, parked_id, other_receipt)
            .await?;
    assert_raw_views_audited(&store, &state, &host, &session, parked_id, &view).await?;
    assert_cache_version_stays_distinct(&store, &host, &auth).await?;
    assert_frame_pagination(&store, &host, &view).await?;
    let RawPage {
        raw_path,
        post_auth,
        form,
        ..
    } = view;
    // Fault injection: durable audit refusal must suppress all raw output.
    let database = directory.path().join("analyte.db");
    rusqlite::Connection::open(&database)?.execute_batch("CREATE TRIGGER test_refuse_raw_audit BEFORE INSERT ON audit BEGIN SELECT RAISE(ABORT,'synthetic audit refusal'); END;")?;
    let refused = request(&host, &raw_path, &post_auth, Some(&form)).await?;
    assert!(refused.starts_with("HTTP/1.1 503"));
    assert!(!shows_raw(&refused));
    assert!(!refused.contains("3c 73 63"));
    rusqlite::Connection::open(database)?.execute_batch("DROP TRIGGER test_refuse_raw_audit;")?;
    drop(state);
    stop.send_replace(true);
    tokio::time::timeout(analyte_fixtures::HANG_GUARD, owner).await???;
    let mut store = Arc::try_unwrap(store).map_err(|_| "pages retained store")?;
    store.shutdown(fixture_deadline()?).await?;
    Ok(())
}

struct RawPage {
    csrf: String,
    form: String,
    raw_path: String,
    post_auth: String,
}

async fn seed_pages(store: &analyte_store::Handle) -> Result<(ReceiptId, i64, ReceiptId), Error> {
    let (receipt_id, parked_id, other_receipt) = store.request::<_, FixtureError>(fixture_deadline()?, |store| {
        let id = |text: &str| Identifier::new(text).map_err(FixtureError::Text);
        let mut first = None;
        for name in ["first", "second"] {
            let mut raw = b"<script>RAW&\"'\x00\xff".to_vec(); raw.extend(vec![b'A'; 4100]); raw.extend(b"TAIL");
            let config = b"config";
            let receipt_id = ReceiptId::try_from(uuid::Uuid::now_v7()).map_err(FixtureError::Identity)?;
            store.receive(&ReceiptMetadata {id: receipt_id, raw_digest: Digest(analyte_contract::content_digest(&raw)), connection: id("test")?, machine: id("machine")?, driver: NamespacedId {namespace: id("synthetic")?, value: id("1")?}, config_version: id("1")?, config_digest: Digest(analyte_contract::content_digest(config)), received_at: jiff::Timestamp::UNIX_EPOCH}, &raw, config)?;
            let target = id(&uuid::Uuid::from(receipt_id).to_string())?;
            let parked_id = store.park(&Parked {kind: id(name)?, reason: Reason::new("<script>hostile reason</script>").map_err(FixtureError::Text)?, targets: vec![target]})?;
            store.order_page(&OrderPage {destination: id("app")?, cursor: id(name)?, complete: true, polled: 100, orders: vec![CachedOrder {id: id(name)?, sample: SampleId::new("<script>sample</script>").map_err(FixtureError::Text)?, document: serde_json::json!({"id": name,"version":1,"state":"requested","sample_id":"<script>sample</script>","tests":[{"namespace":"local","value":"<test>"}],"priority":"routine","target_analyzers":null,"expires_at":null,"tombstone":false}).to_string(), tombstone: false, expiry: 200}]})?;
            let key = analyte_store::MachineOrderKey {destination: id("app")?, order: id(name)?, machine: id("machine")?};
            let record = store.reserve_send(&analyte_store::OrderReservation { model: &id("example/synthetic")?, identity: &key, version: std::num::NonZeroU64::MIN, now: 101, freshness: 30 }, analyte_store::ReserveOptions::default())?.map_err(|_| FixtureError::Conflict)?;
            store.transition_order(record.id, OrderState::Uncertain, analyte_model::SourceText::new("timeout").map_err(FixtureError::Text)?, 102, |order| Ok(analyte_store::OrderEventDelivery {id: analyte_model::DeliveryId::try_from(uuid::Uuid::now_v7()).map_err(analyte_store::OrderError::Identity)?, destination: order.key.destination.clone(), order_id: order.key.order.clone(), payload: b"not a raw view".to_vec(), contract_version: 1}))?;
            if let Some((receipt, parked)) = first {
                store.audit(&Audit {actor: id("operator")?, action: id("store-restore")?, targets: Vec::new(), time: 103, reason: Reason::new("synthetic restore").map_err(FixtureError::Text)?})?;
                return Ok((receipt, parked, receipt_id));
            }
            first = Some((receipt_id, parked_id));
        }
        Err(FixtureError::UnknownReceipt)
    }).await?;
    Ok((receipt_id, parked_id, other_receipt))
}

async fn start_pages_server(
    root: &std::path::Path,
    store: &Arc<analyte_store::Handle>,
) -> Result<
    (
        Arc<Context>,
        watch::Sender<bool>,
        tokio::task::JoinHandle<Result<(), crate::admin::Error>>,
        String,
    ),
    Error,
> {
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let host = socket.local_addr()?.to_string();
    let mut machines = Vec::new();
    for index in 0..61 {
        machines.push(machine(
            &format!("machine-{index}"),
            true,
            crate::machine::link::status::Reporter::new(crate::machine::link::status::Link::Serial)
                .subscribe(),
            "app",
        )?);
    }
    let (released, release) = tokio::sync::oneshot::channel();
    let (closing, closed) = watch::channel(false);
    let state = Arc::new(Context {
        alert_endpoints: vec![],
        retention: Vec::new(),
        token: Token::load(root)?,
        sessions: Sessions::default(),
        windows: Arc::new(windows::SignIn::new(None)),
        origin: format!("http://{host}"),
        host: host.clone(),
        store: store.clone(),
        machines,
        destinations: Vec::new(),
        retired: crate::admin::Draining::new(),
        directory: root.to_owned(),
        reserve: 1,
        setup: Arc::new(crate::admin::setup::Setup::for_test(
            &root.join("program.toml"),
            root,
        )),
        assets: crate::admin::view::assets::Root::of_this_build(),
        installed: crate::admin::more::Installed::for_test(Vec::new()),
        write_budget: WRITE_BUDGET,
        recording_copy: Arc::new(Semaphore::new(1)),
        live: crate::admin::server::live::Bounds::standard(),
        closing: closed,
        _released: released,
    });
    let (stop, owner) = run_fixture(
        socket,
        state.clone(),
        watch::channel(false).1,
        closing,
        release,
    )?;
    Ok((state, stop, owner, host))
}

async fn assert_paginated_lists(host: &str, auth: &str, parked_id: i64) -> Result<(), Error> {
    // Each listed item is one card on the restyled Needs review and Cancelled
    // by machine, or one table row with its name on the restyled Machines and
    // its order number on the restyled Machine orders.
    for (path, item, sections) in [
        ("/parked", "<article class=\"card\"", 1),
        ("/orders", "<td class=\"num\"><span title=\"Lab app ", 1),
        ("/analyzer-cancelled", "<li class=\"card\">", 0),
        ("/machines", "<div class=\"cell-main\">", 50),
        ("/machines?after=50", "<div class=\"cell-main\">", 11),
    ] {
        let response = request(host, path, auth, None).await?;
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        headers_present(&response);
        assert_eq!(response.matches(item).count(), sections);
        assert!(!shows_raw(&response));
        assert!(!shows_tail(&response));
    }
    let list = request(host, "/parked", auth, None).await?;
    assert_parked_list(&list);
    let page2 = request(host, &format!("/parked?after={parked_id}"), auth, None).await?;
    assert!(page2.contains("</svg>second</span>"));
    assert!(!page2.contains("</svg>first</span>"));
    let orders = request(host, "/orders", auth, None).await?;
    assert!(orders.contains("Uncertain"));
    assert!(
        orders.contains("<p class=\"alert__title\">Order sending is paused after a restore</p>")
    );
    assert!(orders.contains("&#60;script&#62;sample&#60;/script&#62;"));
    // Owner decision 2026-11-20 (admin restyle b5): test codes never appear.
    assert!(!orders.contains("&#60;test&#62;") && !orders.contains("&lt;test&gt;"));
    let orders2 = request(host, "/orders?after=1", auth, None).await?;
    assert!(orders2.contains("\">second</span>"));
    assert!(!orders2.contains("\">first</span>"));
    for route in ["/machines", "/orders", "/parked", "/analyzer-cancelled"] {
        for query in [
            "after=-1",
            "after=18446744073709551615",
            "after=1&limit=100000",
        ] {
            let invalid = request(host, &format!("{route}?{query}"), auth, None).await?;
            assert!(invalid.starts_with("HTTP/1.1 400"), "{invalid}");
            headers_present(&invalid);
        }
    }
    Ok(())
}

// Owner request 2026-11-19 (Needs review item 3): every paged list shows "Next
// page" only while more rows follow, so the last page has none. The store returns
// one row per query here, so each list of two rows has exactly two pages.
async fn assert_next_page_only_when_more(
    host: &str,
    auth: &str,
    parked_id: i64,
) -> Result<(), Error> {
    for (route, pages) in [
        ("/parked", 2),
        ("/orders", 2),
        ("/deliveries", 2),
        ("/machines", 2),
        ("/analyzer-cancelled", 1),
    ] {
        let mut path = route.to_owned();
        let mut seen: usize = 1;
        loop {
            let page = request(host, &path, auth, None).await?;
            assert!(page.starts_with("HTTP/1.1 200"), "{path}: {page}");
            let Some((_, rest)) = page.split_once("rel=\"next\" href=\"") else {
                assert!(!page.contains("Next page"), "{path}");
                break;
            };
            path = rest.split('"').next().ok_or("next link")?.to_owned();
            seen = seen.checked_add(1).ok_or("page count")?;
            assert!(seen <= pages, "{route}: Next page on its last page");
        }
        assert_eq!(seen, pages, "{route}");
    }
    let item = request(host, &format!("/parked/{parked_id}"), auth, None).await?;
    assert!(
        !item.contains("Next page"),
        "an item with one linked record"
    );
    Ok(())
}

async fn assert_raw_authorization(
    host: &str,
    bearer: &str,
    auth: &str,
    receipt_id: ReceiptId,
    parked_id: i64,
    other_receipt: ReceiptId,
) -> Result<RawPage, Error> {
    let detail = request(host, &format!("/parked/{parked_id}"), auth, None).await?;
    assert!(detail.starts_with("HTTP/1.1 200"));
    assert!(detail.contains("1970-01-01T00:00:00Z"));
    assert!(!shows_raw(&detail));
    assert!(!shows_tail(&detail));
    let csrf = csrf(&detail)?;
    let form = format!(
        "csrf={}&target={}&source=receipt&after=0&reason=review",
        encode(&csrf),
        encode(&uuid::Uuid::from(receipt_id).to_string())
    );
    let raw_path = format!("/parked/{parked_id}/raw");
    let post_auth = format!("{auth}Content-Type: application/x-www-form-urlencoded\r\n");
    let get = request(host, &raw_path, auth, None).await?;
    assert!(get.starts_with("HTTP/1.1 405"));
    for rejected in [
        form.rewrite(&encode(&csrf), "wrong"),
        form.rewrite(&format!("csrf={}&", encode(&csrf)), ""),
    ] {
        let response = request(host, &raw_path, &post_auth, Some(&rejected)).await?;
        assert!(response.starts_with("HTTP/1.1 403"));
        assert!(!shows_raw(&response));
    }
    let other_session = login(host, bearer).await?;
    let wrong_session = request(
        host,
        &raw_path,
        &format!("Cookie: {other_session}\r\nContent-Type: application/x-www-form-urlencoded\r\n"),
        Some(&form),
    )
    .await?;
    assert!(wrong_session.starts_with("HTTP/1.1 403"));
    let unrelated = request(
        host,
        &raw_path,
        &post_auth,
        Some(&form.rewrite(
            &encode(&uuid::Uuid::from(receipt_id).to_string()),
            &encode(&uuid::Uuid::from(other_receipt).to_string()),
        )),
    )
    .await?;
    assert!(!unrelated.starts_with("HTTP/1.1 200"));
    assert!(!shows_raw(&unrelated));
    Ok(RawPage {
        csrf,
        form,
        raw_path,
        post_auth,
    })
}

async fn assert_raw_views_audited(
    store: &analyte_store::Handle,
    state: &Context,
    host: &str,
    session: &str,
    parked_id: i64,
    view: &RawPage,
) -> Result<(), Error> {
    let RawPage {
        form,
        raw_path,
        post_auth,
        ..
    } = view;
    let count = store
        .request::<_, FixtureError>(fixture_deadline()?, |s| {
            Ok::<_, FixtureError>(s.audits(1)?.len())
        })
        .await?;
    assert_eq!(count, 0);
    for _ in 0..2 {
        let response = request(host, raw_path, post_auth, Some(form)).await?;
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        headers_present(&response);
        assert!(response.contains("&#60;script&#62;RAW&#38;&#34;&#39;"));
        assert!(!response.contains("<script>"));
        assert!(response.contains("3c 73 63 72 69 70 74 3e"));
        assert_raw_page(&response);
        assert!(!shows_tail(&response));
    }
    let tail = request(
        host,
        raw_path,
        post_auth,
        Some(&form.rewrite("after=0", "after=4096")),
    )
    .await?;
    assert!(tail.starts_with("HTTP/1.1 200"));
    assert!(shows_tail(&tail));
    let first_audit = store.request(fixture_deadline()?, |s| s.audits(1)).await?;
    let (sequence, audit) = first_audit.first().ok_or("raw audit absent")?;
    assert_eq!(audit.action.as_str(), "admin-raw-view");
    assert_eq!(audit.reason.as_str(), "review");
    assert!(audit.actor.as_str().starts_with("admin-session-"));
    assert!(
        audit
            .targets
            .iter()
            .any(|t| t.as_str() == format!("parked:{parked_id}"))
    );
    let sequence = *sequence;
    let second = store
        .request(fixture_deadline()?, move |s| s.audits(sequence))
        .await?;
    assert_eq!(second.len(), 1);
    let sequence = second.first().ok_or("second audit missing")?.0;
    assert_eq!(
        store
            .request::<_, FixtureError>(fixture_deadline()?, move |s| Ok(s.audits(sequence)?.len()))
            .await?,
        1
    );
    let actor = state
        .sessions
        .lookup(session.strip_prefix("analyte_session="))?
        .ok_or("session lost")?
        .actor()
        .cloned()
        .ok_or("session not signed in")?;
    assert_eq!(audit.actor, actor);
    Ok(())
}

async fn assert_cache_version_stays_distinct(
    store: &analyte_store::Handle,
    host: &str,
    auth: &str,
) -> Result<(), Error> {
    // Current cache evidence is explicitly distinguished from a reservation's
    // historical version; operator reads never resend or reconcile an order.
    store
        .request::<_, FixtureError>(fixture_deadline()?, |s| {
            let destination = Identifier::new("app").map_err(FixtureError::Text)?;
            let key = Identifier::new("first").map_err(FixtureError::Text)?;
            let mut cached = s
                .cached_order(&destination, &key)?
                .ok_or(FixtureError::Conflict)?;
            let mut document: serde_json::Value = serde_json::from_str(&cached.document)?;
            *document
                .get_mut("version")
                .ok_or(FixtureError::MissingOrderField { field: "version" })? =
                serde_json::json!(2);
            *document
                .get_mut("tests")
                .ok_or(FixtureError::MissingOrderField { field: "tests" })? =
                serde_json::json!([{"namespace":"local","value":"<newtest>"}]);
            cached.document = serde_json::to_string(&document)?;
            Ok::<_, FixtureError>(s.order_page(&OrderPage {
                destination,
                cursor: Identifier::new("new").map_err(FixtureError::Text)?,
                complete: true,
                polled: 200,
                orders: vec![cached],
            })?)
        })
        .await?;
    // The lab app's copy now shows on the order item's page, opened from the list.
    let list = request(host, "/orders", auth, None).await?;
    let item = list
        .split("href=\"/awos/")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .ok_or("order item link")?;
    let mismatch = request(host, &format!("/awos/{item}"), auth, None).await?;
    assert!(mismatch.contains(
        "a different version from the one sent, so its tests are not the ones the machine got"
    ));
    assert!(mismatch.contains("Uncertain"));
    // Owner decision 2026-11-20 (admin restyle b5): test codes never appear,
    // neither those sent nor the lab app's newer ones.
    for code in ["test&#62;", "newtest", "test&gt;"] {
        assert!(!mismatch.contains(code), "{code}");
    }
    Ok(())
}

async fn assert_frame_pagination(
    store: &analyte_store::Handle,
    host: &str,
    view: &RawPage,
) -> Result<(), Error> {
    let RawPage {
        csrf, post_auth, ..
    } = view;
    let frame_park = store
        .request::<_, FixtureError>(fixture_deadline()?, |s| {
            let transfer = Identifier::new("transfer").map_err(FixtureError::Text)?;
            let mut bytes = b"<frame>".to_vec();
            bytes.extend(vec![b'B'; 4100]);
            bytes.extend(b"FRAME-TAIL");
            s.journal_frame(
                &transfer,
                analyte_store::FrameSequence::new(1, 7)?,
                &bytes,
                &analyte_store::FrameProvenance {
                    machine: Identifier::new("synthetic").map_err(FixtureError::Text)?,
                    driver: NamespacedId {
                        namespace: Identifier::new("synthetic").map_err(FixtureError::Text)?,
                        value: Identifier::new("1").map_err(FixtureError::Text)?,
                    },
                    config: b"synthetic config".to_vec(),
                },
            )?;
            Ok::<_, FixtureError>(s.park(&Parked {
                kind: Identifier::new("transfer").map_err(FixtureError::Text)?,
                reason: Reason::new("incomplete transfer").map_err(FixtureError::Text)?,
                targets: vec![transfer],
            })?)
        })
        .await?;
    let frame_form = format!(
        "csrf={}&target=transfer&source=frames&after=0&offset=0",
        encode(csrf)
    );
    let frame_path = format!("/parked/{frame_park}/raw");
    let frame = request(host, &frame_path, post_auth, Some(&frame_form)).await?;
    assert!(frame.starts_with("HTTP/1.1 200"));
    assert!(frame.contains("&#60;frame&#62;"));
    assert!(!frame.contains("FRAME-TAIL"));
    let frame_tail = request(
        host,
        &frame_path,
        post_auth,
        Some(&frame_form.rewrite("offset=0", "offset=4096")),
    )
    .await?;
    assert!(frame_tail.starts_with("HTTP/1.1 200"));
    // Hex/text chunks may split the text marker; the bytes are still all shown.
    let hex = frame_tail
        .lines()
        .filter_map(|line| line.split_once(" | "))
        .map(|(hex, _)| hex.trim())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(hex.contains("46 52 41 4d 45 2d 54 41 49 4c"));
    Ok(())
}

/// The Needs review list escapes the stored reason and, by owner decision
/// 2026-11-19 (admin restyle b1), shows when a linked message arrived, as the
/// item page does; its ID stays on the item page. Askama escapes with numeric
/// entities.
fn assert_parked_list(list: &str) {
    assert!(list.contains("&#60;script&#62;hostile reason&#60;/script&#62;"));
    assert!(list.contains("<time datetime=\"1970-01-01T00:00:00Z\""));
    assert!(!list.contains("Linked record"));
}

/// Owner decision 2026-11-19 (admin restyle b1): the audited view keeps its
/// patient-data notice and offers the next part with the same reason.
fn assert_raw_page(response: &str) {
    assert!(response.contains("<p class=\"alert__title\">May contain patient data</p>"));
    assert!(response.contains("value=\"review\""));
    assert!(response.contains("name=\"source\" value=\"receipt\">Show the next part</button>"));
}

// Pages carry a random base64 session token, which can contain the letters
// "RAW" or "TAIL" by chance; match the seeded message's own surroundings
// instead, in raw and HTML-escaped form, which base64 cannot contain.
fn shows_raw(page: &str) -> bool {
    page.contains("<script>RAW") || page.contains("&#60;script&#62;RAW")
}

fn shows_tail(page: &str) -> bool {
    page.contains("AAAATAIL")
}
