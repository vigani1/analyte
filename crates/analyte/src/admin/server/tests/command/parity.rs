//! Compares the browser and terminal views against the same protected installation.
use super::*;
use crate::admin::command::live::{self, Lines};
use crate::admin::more::{
    DeliveryShow, OrderShow, deliveries::delivery_lines, orders::order_lines,
};
use analyte_i18n::{Language, text as tr};
use analyte_model::Reason;

fn languages() -> [Language; 2] {
    ["en", "de"].map(|tag| {
        let language = Language::select([tag]);
        assert_eq!(language.tag(), tag);
        language
    })
}

fn installed(scene: &Scene, folder: &Path) -> Result<Program, Error> {
    Ok(Program::load(&program_file(
        folder,
        scene.directory.path(),
        Some(port(&scene.started.3)?),
        "",
    )?)?)
}

fn terminal(lines: Lines) -> Result<String, Error> {
    let mut output = Vec::new();
    lines.write(&mut output)?;
    Ok(String::from_utf8(output)?)
}

async fn page(scene: &Scene, route: &str, language: Language) -> Result<String, Error> {
    let headers = format!("{}Accept-Language: {}\r\n", scene.auth, language.tag());
    let response = request(&scene.started.3, route, &headers, None).await?;
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    Ok(response)
}

fn common_facts(html: &str, terminal: &str, facts: &[&str]) {
    for fact in facts {
        assert!(html.contains(fact), "page missing {fact}: {html}");
        assert!(
            terminal.contains(fact),
            "terminal missing {fact}: {terminal}"
        );
    }
    for protected in [machines::VALUE, machines::CODE] {
        assert!(!terminal.contains(protected), "{terminal}");
    }
}

// ADR 0039: the engine renders its active page facts in the CLI's requested language.
#[tokio::test]
async fn settings_and_machine_show_match_the_live_pages() -> Result<(), Error> {
    let scene = Scene::with_live_detail().await?;
    let folder = tempfile::tempdir()?;
    let program = installed(&scene, folder.path())?;
    let machine = Identifier::new("chemistry-analyzer")?;
    let revision = more::SOFTWARE_REVISION;
    let first = "2026-11-19T12:00:00Z".parse()?;
    let later = "2026-11-19T12:01:00Z".parse()?;
    let version = Identifier::new("2.0-test")?;
    scene
        .store
        .request::<_, FixtureError>(fixture_deadline()?, {
            let machine = machine.clone();
            let version = version.clone();
            move |store| {
                Ok(store.observe_software_warning(&machine, revision, Some(&version), first)?)
            }
        })
        .await?;
    crate::admin::machines::software_version::confirm(
        &scene.store,
        machine.clone(),
        revision,
        version,
        first,
        Identifier::new("it-confirmed-software")?,
    )
    .await?;
    scene
        .store
        .request::<_, FixtureError>(fixture_deadline()?, move |store| {
            let version = Identifier::new("3.0-test")?;
            Ok(store.observe_software_warning(&machine, revision, Some(&version), later)?)
        })
        .await?;
    for language in languages() {
        language
            .scope(async {
                let settings = terminal(live::read(&program, "/command/settings").await?)?;
                common_facts(
                    &page(&scene, "/settings", language).await?,
                    &settings,
                    &[
                        tr("admin-largest-database"),
                        tr("admin-shutdown-limit"),
                        tr("admin-page-reads"),
                        tr("admin-reminder-every"),
                        tr("admin-wait-for-an-answer"),
                        "lab-alerts",
                        "alerts-signing",
                        "admin-token",
                    ],
                );
                assert!(
                    !settings.contains("synthetic-secret-value-0451"),
                    "{settings}"
                );
                assert!(!settings.contains("hospital.internal"), "{settings}");
                let detail =
                    terminal(live::read(&program, "/command/machines/chemistry-analyzer").await?)?;
                common_facts(
                    &page(&scene, "/machines/chemistry-analyzer", language).await?,
                    &detail,
                    &[
                        tr("admin-definition-evidence"),
                        tr("setup-built-from-the-manuals"),
                        tr("admin-repeated-results"),
                        crate::admin::view::format::last_data(),
                        tr("admin-software-confirmation-history"),
                        tr("admin-last-unexpected-software-version"),
                        "it-confirmed-software",
                        "2.0-test",
                        "3.0-test",
                        "COM3",
                        "261119-038",
                    ],
                );
                let listener = terminal(
                    live::read(&program, "/command/machines/immunoassay-analyzer").await?,
                )?;
                common_facts(
                    &page(&scene, "/machines/immunoassay-analyzer", language).await?,
                    &listener,
                    &["192.0.2.51", "5600"],
                );
                Ok::<_, Error>(())
            })
            .await?;
    }
    let guest = request(
        &scene.started.3,
        "/command/machines/chemistry-analyzer",
        "",
        None,
    )
    .await?;
    assert!(guest.starts_with("HTTP/1.1 401"), "{guest}");
    scene.stop().await
}

// ADR 0039 and safety rule 10: identical filters and metadata, with the local views audited.
#[tokio::test]
async fn order_and_delivery_lists_match_the_filtered_pages() -> Result<(), Error> {
    let scene = Scene::start(true).await?;
    let folder = tempfile::tempdir()?;
    let program = installed(&scene, folder.path())?;
    let actor = Identifier::new("it-checked-queues")?;
    let rejected = scene
        .seeded
        .rejected
        .ok_or("fixture has a rejected delivery")?;
    let delivered = scene
        .seeded
        .delivered
        .ok_or("fixture has an accepted delivery")?
        .to_string();
    {
        let database = rusqlite::Connection::open(scene.database())?;
        database.execute(
            "INSERT INTO attempts(delivery,outcome,time) VALUES (?1,?2,?3)",
            rusqlite::params![
                serde_json::to_string(&rejected)?,
                serde_json::to_string(&analyte_store::Attempt::RetryAt(machines::AT))?,
                machines::AT,
            ],
        )?;
    }
    let rejected = rejected.to_string();
    for language in languages() {
        language
            .scope(async {
                let orders = terminal(
                    order_lines(&program, actor.clone(), 0, None, OrderShow::Unknown).await?,
                )?;
                let html = page(&scene, "/orders?show=unknown", language).await?;
                common_facts(
                    &html,
                    &orders,
                    &[
                        tr("admin-all"),
                        tr("admin-unknown"),
                        tr("admin-cancelled"),
                        "ORD-1021",
                        "261119-021",
                    ],
                );
                assert!(
                    orders.contains(&format!("[{}]: 1", tr("admin-unknown"))),
                    "{orders}"
                );
                assert!(!orders.contains("ORD-1047"), "{orders}");
                let deliveries = terminal(
                    delivery_lines(
                        &program,
                        actor.clone(),
                        0,
                        DeliveryShow::Undelivered,
                        Reason::new("Daily check")?,
                    )
                    .await?,
                )?;
                let html = page(&scene, "/deliveries?show=undelivered", language).await?;
                let position = analyte_i18n::message(
                    "admin-delivery-position",
                    [("sequence", "4".into()), ("tries", "1".into())],
                );
                common_facts(
                    &html,
                    &deliveries,
                    &[
                        tr("admin-not-delivered"),
                        &position,
                        &rejected,
                        "261119-038",
                    ],
                );
                assert!(!deliveries.contains(&delivered), "{deliveries}");
                Ok::<_, Error>(())
            })
            .await?;
    }
    let audited = scene
        .store
        .read::<_, FixtureError>(fixture_deadline()?, move |store| {
            Ok(store
                .audits(0)?
                .into_iter()
                .filter(|(_, audit)| audit.actor == actor)
                .map(|(_, audit)| audit.action)
                .collect::<Vec<_>>())
        })
        .await?;
    for action in ["orders-list", "deliveries-list"] {
        assert_eq!(audited.iter().filter(|id| id.as_str() == action).count(), 2);
    }
    scene.stop().await
}

// Safety rules 1 and 7: CLI and browser both commit the restart audit before
// signaling the admin owner, which exits through the existing shutdown path.
#[tokio::test]
async fn restart_matches_the_page_and_records_the_reason() -> Result<(), Error> {
    for language in languages() {
        let browser = Scene::start(false).await?;
        let cli = Scene::start(false).await?;
        let folder = tempfile::tempdir()?;
        let program = installed(&cli, folder.path())?;
        let form = format!("csrf={}", browser.token().await?);
        let headers = format!("{}Accept-Language: {}\r\n", browser.post, language.tag());
        let html = request(&browser.started.3, "/setup/restart", &headers, Some(&form)).await?;
        let actor = Identifier::new("it-restart-parity")?;
        let reason = Reason::new("Apply saved choices")?;
        let printed = language
            .scope(async {
                terminal(live::restart(&program, actor.clone(), reason.clone()).await?)
            })
            .await?;
        let heading = language.sync_scope(|| tr("setup-restarting"));
        common_facts(&html, &printed, &[heading]);
        let page_audit = restart_audit(browser).await?;
        let cli_audit = restart_audit(cli).await?;
        assert_eq!(cli_audit.action, page_audit.action);
        assert_eq!(cli_audit.targets, page_audit.targets);
        assert_eq!(cli_audit.actor, actor);
        assert_eq!(cli_audit.reason, reason);
    }
    Ok(())
}

async fn restart_audit(scene: Scene) -> Result<analyte_store::Audit, Error> {
    let (state, _stopper, owner, _) = scene.started;
    drop(state);
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(5), owner).await??,
        Err(crate::admin::Error::RestartRequested)
    ));
    let audit = scene
        .store
        .read::<_, FixtureError>(fixture_deadline()?, |store| {
            Ok(store
                .audits(0)?
                .into_iter()
                .map(|(_, audit)| audit)
                .find(|audit| audit.action.as_str() == "setup-restart"))
        })
        .await?
        .ok_or("missing restart audit")?;
    let mut store =
        Arc::try_unwrap(scene.store).map_err(|_| "store still owned after admin drain")?;
    store.shutdown(fixture_deadline()?).await?;
    Ok(audit)
}

// Safety rule 1: a failed audit write leaves the engine serving requests.
#[tokio::test]
async fn restart_refuses_when_the_audit_cannot_be_written() -> Result<(), Error> {
    let scene = Scene::start(false).await?;
    let folder = tempfile::tempdir()?;
    let program = installed(&scene, folder.path())?;
    let database = rusqlite::Connection::open(scene.database())?;
    database.execute_batch(
        "CREATE TRIGGER fail_restart_audit BEFORE INSERT ON audit BEGIN
           SELECT RAISE(ABORT,'synthetic audit failure');
         END;",
    )?;
    let result = live::restart(
        &program,
        Identifier::new("it-restart-parity")?,
        Reason::new("Apply saved choices")?,
    )
    .await;
    assert!(
        matches!(result, Err(crate::admin::Error::EngineReport(detail)) if detail.contains("synthetic audit failure"))
    );
    assert!(!*scene.started.0.setup.restart_requested().borrow());
    assert!(scene.get("/settings").await?.starts_with("HTTP/1.1 200"));
    drop(database);
    scene.stop().await
}
