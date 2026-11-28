//! Serves what a machine did with orders, kept apart from the order's own state: Cancelled by machine (GET /analyzer-cancelled) and one order item's page with its history (GET /awos/{order}/{item}), whose machine notes show only after the audited "Show the original message" (POST /awos/{order}/{item}/raw).
use super::orders::{look, tests};
use super::page::{Cancelled, CancelledCard, Message, Notes, OrderItem, Original, item_lede};
use super::{next_href, show};
use crate::admin::error::CommandError;
use crate::admin::parked::{RAW_VIEW, RawRequest};
use crate::admin::server::sessions::Session;
use crate::admin::view::list::{Cursor, PAGE, cursor_value, one_page};
use crate::admin::view::{
    Tab, Tone, format,
    format::Line,
    frame::Frame,
    report::{Crumb, Fact, Head, Problem, Section, Status, Value, respond},
};
use crate::admin::{Error, server::Context};
use crate::deadline;
use analyte_i18n::{count as tr_count, message as tr_args, text as tr};
use analyte_model::{AwosExecutionProjection, Identifier, Reason};
use analyte_store::{Audit, CachedOrder, MachineOrder, MachineOrderItem, Store, law::WorkEvidence};
use askama::Template as _;
use axum::{
    Extension, Form,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Response,
};
use jiff::Timestamp;
use serde::Deserialize;
use std::sync::Arc;

pub(in crate::admin) async fn cancelled(
    State(state): State<Arc<Context>>,
    Query(cursor): Query<Cursor>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    show(
        &state,
        session.as_ref(),
        Tab::CancelledByMachine,
        read_cancelled(&state.store, cursor.after),
        |(rows, more), session, now| cancelled_page(&state, session, &rows, more, now).render(),
    )
    .await
}

/// One cancelled item with the lab app's copy of its order, when one is kept.
type CancelledRow = (
    analyte_store::law::AnalyzerCancelledItem,
    Option<CachedOrder>,
);

async fn read_cancelled(
    store: &analyte_store::Handle,
    after: u64,
) -> Result<(Vec<CancelledRow>, bool), Error> {
    let after = i64::try_from(after)?;
    Ok(store
        .read::<_, CommandError>(deadline()?, move |s| {
            // This page shows every row of the store's read, not the admin page size.
            let (rows, more) = one_page::<_, CommandError>(
                s.analyzer_cancelled_items(after)?,
                usize::MAX,
                |last| Ok(!s.analyzer_cancelled_items(last.cursor)?.is_empty()),
            )?;
            let rows = rows
                .into_iter()
                .map(|row| {
                    let cached =
                        s.cached_order(&row.order.key.destination, &row.order.key.order)?;
                    Ok::<_, CommandError>((row, cached))
                })
                .collect::<Result<_, _>>()?;
            Ok((rows, more))
        })
        .await?)
}

fn cancelled_page(
    state: &Context,
    session: Option<&Session>,
    rows: &[CancelledRow],
    more: bool,
    now: Timestamp,
) -> Cancelled {
    let next = rows
        .last()
        .filter(|_| more)
        .map(|(last, _)| next_href(Tab::CancelledByMachine.href(), last.cursor));
    Cancelled {
        frame: Frame::new(
            state,
            Tab::CancelledByMachine,
            Tab::CancelledByMachine.label(),
            None,
            session,
            now,
        ),
        cards: rows
            .iter()
            .map(|(row, cached)| {
                let model = state
                    .machine_model(row.order.key.machine.as_str())
                    .map(str::to_owned);
                card(model, &row.order, &row.item, cached.as_ref(), now)
            })
            .collect(),
        next,
    }
}

/// One cancelled item: its sample from the lab app's copy, its machine and
/// test count, when the machine's cancel was recorded and the lab app's own
/// status as its copy says.
fn card(
    model: Option<String>,
    order: &MachineOrder,
    item: &MachineOrderItem,
    cached: Option<&CachedOrder>,
    now: Timestamp,
) -> CancelledCard {
    let mut lines = Vec::new();
    if let Some(execution) = &item.execution {
        lines.push(
            Line::text(tr("admin-cancelled-by-the-machine-recorded"))
                .time(format::moment_unix(execution.recorded_at, now)),
        );
    }
    lines.push(Line::text(match cached.map(lab_app_state) {
        Some(Some(state)) => tr_args(
            "admin-the-lab-app-s-copy-says",
            [("state", (state).to_string().into())],
        ),
        Some(None) => tr("admin-the-lab-app-s-copy-cannot-be-read").to_owned(),
        None => tr("admin-no-copy-of-this-order-from-the-lab-app").to_owned(),
    }));
    CancelledCard {
        sample: cached.map(|cached| cached.sample.as_str().to_owned()),
        order: order.key.order.as_str().to_owned(),
        machine: order.key.machine.as_str().to_owned(),
        model,
        tests: item
            .coverage_known
            .then(|| format::test_count(item.tests.len())),
        exact: identity(order, item),
        lines,
        href: format::order_item_href(order.id, item.index),
    }
}

/// One order item a machine cancelled, as `analyte orders cancelled` prints
/// it: the page's card in words. The sample ID comes from the lab app's copy,
/// as on the page; no result value is ever part of it.
#[derive(serde::Serialize)]
pub(in crate::admin) struct Printed {
    /// The page's title for the card: the sample, or the order without one.
    pub(in crate::admin) sample: Option<String>,
    pub(in crate::admin) order: String,
    pub(in crate::admin) machine: String,
    pub(in crate::admin) model: Option<String>,
    /// "2 tests"; none when an older version did not record them.
    pub(in crate::admin) tests: Option<String>,
    /// When the machine's cancel was recorded and what the lab app's copy says.
    pub(in crate::admin) lines: Vec<String>,
    /// The lab app, the version sent and Analyte's own numbers.
    pub(in crate::admin) identity: String,
}

/// One page of Cancelled by machine for the command line, after the store's
/// cursor `after`, and the cursor to pass as `--after` when more follow.
/// `models` names each machine's model by its ID.
/// # Errors
/// Reports cursor, deadline and store read failures.
pub(in crate::admin) async fn printed(
    store: &analyte_store::Handle,
    models: &std::collections::BTreeMap<String, String>,
    after: u64,
) -> Result<(Vec<Printed>, Option<i64>), Error> {
    let (rows, more) = read_cancelled(store, after).await?;
    let now = Timestamp::now();
    let next = rows.last().filter(|_| more).map(|(last, _)| last.cursor);
    let printed = rows
        .iter()
        .map(|(row, cached)| {
            let model = models.get(row.order.key.machine.as_str()).cloned();
            let card = card(model, &row.order, &row.item, cached.as_ref(), now);
            Printed {
                sample: card.sample,
                order: card.order,
                machine: card.machine,
                model: card.model,
                tests: card.tests,
                lines: card.lines.iter().map(Line::plain).collect(),
                identity: card.exact,
            }
        })
        .collect();
    Ok((printed, next))
}

/// The lab app's own order status as its kept copy says, in its spelling;
/// none when the copy cannot be read.
fn lab_app_state(cached: &CachedOrder) -> Option<String> {
    let document: serde_json::Value = serde_json::from_str(&cached.document).ok()?;
    Some(
        document
            .get("state")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(tr("admin-not-known"))
            .to_owned(),
    )
}

/// An order item's identity for the hover: its lab app, the version sent and
/// Analyte's own numbers.
fn identity(order: &MachineOrder, item: &MachineOrderItem) -> String {
    tr_args(
        "admin-lab-app-order-version-sent-machine-order-item",
        [
            (
                "destination",
                (order.key.destination.as_str()).to_string().into(),
            ),
            ("version", (order.version).to_string().into()),
            ("id", (order.id).to_string().into()),
            ("index", (item.index).to_string().into()),
        ],
    )
}

pub(in crate::admin) async fn detail(
    State(state): State<Arc<Context>>,
    Path((order, item)): Path<(i64, u16)>,
    Query(cursor): Query<Cursor>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let after = cursor.after;
    show(
        &state,
        session.as_ref(),
        Tab::MachineOrders,
        read_detail(&state.store, order, item, cursor.after),
        |read, session, now| {
            detail_page(&state, session, read, Reveal::Hidden { after }, now).render()
        },
    )
    .await
}

/// Whether an order item's page shows the machine's notes: hidden behind
/// the audited form for the page of messages after `after`, or shown once
/// the view was recorded.
#[derive(Clone, Copy)]
enum Reveal {
    Hidden { after: u64 },
    Shown,
}

/// What "Show the original message" posts on an order item's page: the
/// fields of Needs review's form ([`RawRequest`]), for one page of messages.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::admin) struct NotesForm {
    csrf: String,
    target: String,
    source: String,
    #[serde(default, deserialize_with = "cursor_value")]
    after: u64,
    #[serde(default, deserialize_with = "cursor_value")]
    offset: u64,
    #[serde(default)]
    reason: String,
}

/// The form's `target` and `source`: the machine's notes, which are shown
/// whole, so the form's offset is always 0.
const NOTES: &str = "notes";

/// POST /awos/{order}/{item}/raw: records in the audit who asked to see the
/// machine's notes on this page of messages and why, then shows the page
/// with them. Nothing shows unless that record was stored; a page with no
/// notes records nothing.
pub(in crate::admin) async fn notes(
    State(state): State<Arc<Context>>,
    Path((order, item)): Path<(i64, u16)>,
    Extension(session): Extension<Arc<Session>>,
    Form(form): Form<NotesForm>,
) -> Response {
    let section = Section::More(Tab::MachineOrders);
    let Some(actor) = session.actor().cloned() else {
        return Problem::SignIn.page(&state, None, section);
    };
    if !session.csrf_valid(&form.csrf)
        || form.target != NOTES
        || form.source != NOTES
        || form.offset != 0
    {
        return Problem::Refused(tr("admin-this-form-is-not-one-analyte-sent-for-this").into())
            .page(&state, Some(&session), section);
    }
    let after = form.after;
    let read = read_notes(&state.store, order, item, after, actor, &form.reason).await;
    match read {
        Ok(read) => respond(
            &state,
            Some(&session),
            section,
            StatusCode::OK,
            detail_page(
                &state,
                Some(&session),
                read,
                Reveal::Shown,
                Timestamp::now(),
            )
            .render(),
        ),
        Err(error) => Problem::from(error).page(&state, Some(&session), section),
    }
}

async fn read_notes(
    store: &analyte_store::Handle,
    order: i64,
    item: u16,
    after: u64,
    actor: Identifier,
    reason: &str,
) -> Result<DetailRead, Error> {
    let audit = Audit {
        actor,
        action: Identifier::new(RAW_VIEW)?,
        targets: vec![
            Identifier::new(&format!("awos:{order}:{item}"))?,
            Identifier::new(NOTES)?,
            Identifier::new(&format!("notes-after:{after}"))?,
        ],
        time: Timestamp::now().as_second(),
        reason: Reason::new(if reason.is_empty() {
            "operator requested the machine's notes"
        } else {
            reason
        })?,
    };
    let after = i64::try_from(after)?;
    let read = store
        .request::<_, CommandError>(deadline()?, move |s| {
            let read = read_in(s, order, item, after)?;
            let id = read.order.id;
            if read
                .messages
                .iter()
                .any(|message| !notes_of(message, id, item).is_empty())
            {
                s.audit(&audit)?;
            }
            Ok(read)
        })
        .await?;
    settle(read, item)
}

/// Prints the order item as the page reads it. The notes, when requested, go
/// through the page's audited read before they can reach the terminal.
pub(in crate::admin) async fn print_item(
    program: &crate::installation::config::Program,
    actor: Identifier,
    (order, item): (i64, u16),
    after: u64,
    notes_reason: Option<&str>,
) -> Result<(), Error> {
    use crate::admin::command::{evidence_line as say, facts};
    let mut store = crate::open_system_store(program).await?;
    let read = read_for_terminal(&store, actor, (order, item), after, notes_reason).await;
    store.shutdown(deadline()?).await?;
    let read = read?;
    let now = Timestamp::now();
    let models = crate::admin::command::models(program);
    let model = models
        .get(read.order.key.machine.as_str())
        .map(String::as_str);
    say(&identity(&read.order, &read.item))?;
    facts(&order_facts(model, &read.order, read.cached.as_ref(), now))?;
    facts(&item_facts(&read.item, now))?;
    let (copy, copy_note) = lab_app_copy(&read.order, read.cached.as_ref(), now);
    facts(&copy)?;
    if let Some(note) = copy_note {
        say(&note)?;
    }
    let reveal = match notes_reason {
        Some(_) => {
            say(tr("setup-bytes-received-may-contain-patient-data"))?;
            Reveal::Shown
        }
        None => Reveal::Hidden { after },
    };
    for message in &read.messages {
        let page = message_of(message, order, item, reveal, now);
        say(&page.title)?;
        facts(&page.facts)?;
        match page.notes {
            Notes::None => {}
            Notes::Hidden(hint) => say(&hint)?,
            Notes::Shown(notes) => {
                for note in notes {
                    say(&note)?;
                }
            }
        }
    }
    if let Some(last) = read.messages.last().filter(|_| read.more) {
        let options = format!("--after {}", last.cursor);
        say(&tr_args(
            "cli-continue-with-options",
            [("options", options.into())],
        ))?;
    }
    Ok(())
}

async fn read_for_terminal(
    store: &analyte_store::Handle,
    actor: Identifier,
    (order, item): (i64, u16),
    after: u64,
    notes_reason: Option<&str>,
) -> Result<DetailRead, Error> {
    let audit = Audit {
        actor: actor.clone(),
        action: Identifier::new("orders-item")?,
        targets: vec![Identifier::new(&format!("awos:{order}:{item}"))?],
        time: Timestamp::now().as_second(),
        reason: Reason::new("operator inspected the order item")?,
    };
    store
        .request::<_, CommandError>(deadline()?, move |s| Ok(s.audit(&audit)?))
        .await?;
    match notes_reason {
        Some(reason) => read_notes(store, order, item, after, actor, reason).await,
        None => read_detail(store, order, item, after).await,
    }
}

/// What an order item's page reads in one store request.
struct DetailRead {
    order: MachineOrder,
    item: MachineOrderItem,
    cached: Option<CachedOrder>,
    messages: Vec<WorkEvidence>,
    /// More messages follow this page.
    more: bool,
}

/// What [`read_in`] reads, before its item is found among the order's.
struct Stored {
    order: MachineOrder,
    cached: Option<CachedOrder>,
    messages: Vec<WorkEvidence>,
    more: bool,
}

async fn read_detail(
    store: &analyte_store::Handle,
    order: i64,
    item: u16,
    after: u64,
) -> Result<DetailRead, Error> {
    let after = i64::try_from(after)?;
    let read = store
        .read::<_, CommandError>(deadline()?, move |s| read_in(s, order, item, after))
        .await?;
    settle(read, item)
}

/// The order, the lab app's copy and one page of the machine's messages
/// about `item` after `after`, within the caller's store request.
fn read_in(s: &Store, order: i64, item: u16, after: i64) -> Result<Stored, CommandError> {
    let order = s.machine_order_by_id(order)?;
    let cached = s.cached_order(&order.key.destination, &order.key.order)?;
    let id = order.id;
    let (messages, more) =
        one_page::<_, CommandError>(s.law_work_evidence(id, item, after)?, PAGE, |last| {
            Ok(!s.law_work_evidence(id, item, last.cursor)?.is_empty())
        })?;
    Ok(Stored {
        order,
        cached,
        messages,
        more,
    })
}

/// The read with its item, which the order must still hold.
fn settle(read: Stored, item: u16) -> Result<DetailRead, Error> {
    let Stored {
        order,
        cached,
        messages,
        more,
    } = read;
    let item = order
        .items
        .iter()
        .find(|kept| kept.index == item)
        .cloned()
        .ok_or(Error::AwosItemNotRetained)?;
    Ok(DetailRead {
        order,
        item,
        cached,
        messages,
        more,
    })
}

fn detail_page(
    state: &Context,
    session: Option<&Session>,
    read: DetailRead,
    reveal: Reveal,
    now: Timestamp,
) -> OrderItem {
    let DetailRead {
        order,
        item,
        cached,
        messages,
        more,
    } = read;
    let index = item.index;
    let number = order.key.order.as_str();
    let title = if order.items.len() > 1 {
        tr_args(
            "admin-order-item",
            [
                ("number", (number).to_string().into()),
                ("index", (index).to_string().into()),
            ],
        )
    } else {
        tr_args("admin-order-2", [("number", (number).to_string().into())])
    };
    let status = look(item.state, &item.source_code);
    let (copy, copy_note) = lab_app_copy(&order, cached.as_ref(), now);
    let next = messages
        .last()
        .filter(|_| more)
        .map(|last| next_href(&format::order_item_href(order.id, index), last.cursor));
    let mut support = vec![identity(&order, &item)];
    support.extend(messages.iter().map(|message| {
        tr_args(
            "admin-message-receipt-reading",
            [
                (
                    "message",
                    (message.custody.message.as_str()).to_string().into(),
                ),
                (
                    "receipt",
                    (uuid::Uuid::from(message.receipt)).to_string().into(),
                ),
                ("version", (message.version).to_string().into()),
            ],
        )
    }));
    let messages: Vec<Message> = messages
        .iter()
        .map(|message| message_of(message, order.id, index, reveal, now))
        .collect();
    let shown = messages
        .iter()
        .any(|message| matches!(message.notes, Notes::Shown(_)));
    let original = original(session, reveal, &messages, order.id, index);
    OrderItem {
        frame: Frame::new(state, Tab::MachineOrders, title.clone(), None, session, now),
        head: Head {
            crumbs: vec![
                Crumb::link(Tab::MachineOrders.label(), Tab::MachineOrders.href()),
                Crumb::here(tr_args(
                    "admin-order-2",
                    [("number", (number).to_string().into())],
                )),
            ],
            title,
            status: Some(Status {
                tone: status.tone,
                icon: status.icon,
                word: status.word.to_owned(),
                exact: status.exact,
                note: None,
            }),
            lede: Some(Line::text(item_lede())),
        },
        order: order_facts(
            state.machine_model(order.key.machine.as_str()),
            &order,
            cached.as_ref(),
            now,
        ),
        item: item_facts(&item, now),
        others: order
            .items
            .iter()
            .filter(|other| other.index != index)
            .map(|other| {
                (
                    format::order_item_href(order.id, other.index),
                    tr_args(
                        "admin-item-number",
                        [("index", other.index.to_string().into())],
                    ),
                )
            })
            .collect(),
        copy,
        copy_note,
        messages,
        original,
        shown,
        next,
        support,
    }
}

/// "Show the original message" while `messages` hold hidden notes: the
/// audited form for the page of messages it shows, or none for the admin key
/// alone, which has no session to record the view with.
fn original(
    session: Option<&Session>,
    reveal: Reveal,
    messages: &[Message],
    order: i64,
    item: u16,
) -> Option<Original> {
    let Reveal::Hidden { after } = reveal else {
        return None;
    };
    messages
        .iter()
        .any(|message| matches!(message.notes, Notes::Hidden(_)))
        .then(|| Original {
            form: session
                .filter(|session| session.is_signed_in())
                .map(|session| RawRequest {
                    action: format!("{}/raw", format::order_item_href(order, item)),
                    csrf: session.csrf.form_value().to_owned(),
                    target: NOTES.to_owned(),
                    after,
                    offset: 0,
                    field: "notes-reason".into(),
                    reason: String::new(),
                    buttons: vec![(NOTES, tr("admin-show-the-notes"))],
                }),
        })
}

/// The order as a whole: its machine, lab app, state, the version sent, its
/// sample from the lab app's copy, how many tests it sent and its last change.
fn order_facts(
    model: Option<&str>,
    order: &MachineOrder,
    cached: Option<&CachedOrder>,
    now: Timestamp,
) -> Vec<Fact> {
    let machine = order.key.machine.as_str();
    let order_status = look(order.state, &order.source_code);
    let mut facts = vec![
        Fact {
            term: format::machine(),
            value: Value::Page {
                href: format::machine_href(machine),
                label: match model {
                    Some(model) => format!("{machine} ({model})"),
                    None => machine.to_owned(),
                },
            },
        },
        Fact {
            term: format::lab_app(),
            value: Value::Page {
                href: format::lab_app_href(order.key.destination.as_str()),
                label: order.key.destination.as_str().to_owned(),
            },
        },
        Fact {
            term: tr("admin-order-status"),
            value: Value::Status(Status {
                tone: order_status.tone,
                icon: order_status.icon,
                word: order_status.word.to_owned(),
                exact: order_status.exact,
                note: order_status.note,
            }),
        },
        Fact {
            term: tr("admin-order-version-sent"),
            value: Value::Text(order.version.to_string()),
        },
    ];
    if let Some(cached) = cached {
        facts.push(Fact {
            term: tr("admin-sample"),
            value: Value::Code {
                shown: cached.sample.as_str().to_owned(),
                exact: cached.sample.as_str().to_owned(),
            },
        });
    }
    facts.push(Fact {
        term: tr("admin-tests-sent"),
        value: Value::Text(tests(order).map_or_else(
            || tr("admin-not-recorded-older-data-analyte-does-not-guess-them").to_owned(),
            format::test_count,
        )),
    });
    facts.push(Fact {
        term: tr("admin-last-change"),
        value: Value::Time(Some(format::moment_unix(order.updated_at, now))),
    });
    facts
}

/// This item: its state, what the machine reports, how many tests it covers,
/// the number Analyte gave it on the machine and the last note recorded.
fn item_facts(item: &MachineOrderItem, now: Timestamp) -> Vec<Fact> {
    let status = look(item.state, &item.source_code);
    vec![
        Fact {
            term: tr("admin-status"),
            value: Value::Status(Status {
                tone: status.tone,
                icon: status.icon,
                word: status.word.to_owned(),
                exact: status.exact,
                note: None,
            }),
        },
        Fact {
            term: tr("admin-what-the-machine-reports"),
            value: execution(item.execution.as_ref(), now),
        },
        Fact {
            term: tr("admin-tests"),
            value: Value::Text(if item.coverage_known {
                tr_count("admin-count-tests", item.tests.len() as u64)
            } else {
                tr("admin-not-recorded-older-data").to_owned()
            }),
        },
        Fact {
            term: tr("admin-order-number-on-the-machine"),
            value: Value::Code {
                shown: item.placer.clone(),
                exact: item.placer_namespace.as_ref().map_or_else(
                    || tr("admin-namespace-not-recorded").to_owned(),
                    |namespace| {
                        tr_args(
                            "admin-namespace",
                            [("namespace", namespace.as_str().into())],
                        )
                    },
                ),
            },
        },
        Fact {
            term: tr("admin-last-note"),
            value: Value::Text(item.source_code.as_str().to_owned()),
        },
    ]
}

/// What the machine last reported doing with an item, kept apart from the
/// item's own state: its words, when Analyte recorded it and whether a cancel
/// request was pending then; the message it came in stays on hover.
fn execution(projection: Option<&AwosExecutionProjection>, now: Timestamp) -> Value {
    let Some(projection) = projection else {
        return Value::Text(format::nothing_yet().into());
    };
    let recorded = format::moment_unix(projection.recorded_at, now);
    let tone = match projection.state {
        analyte_model::AwosExecution::Scheduled | analyte_model::AwosExecution::InProgress => {
            Tone::Neutral
        }
        analyte_model::AwosExecution::AnalyzerCancelled => Tone::Attention,
    };
    Value::Status(Status {
        tone,
        icon: tone.icon(),
        word: format::execution(projection.state).to_owned(),
        exact: tr_args(
            "admin-receipt-reading",
            [
                (
                    "receipt",
                    (uuid::Uuid::from(projection.receipt)).to_string().into(),
                ),
                (
                    "interpretation",
                    (projection.interpretation).to_string().into(),
                ),
            ],
        ),
        note: Some(tr_args(
            "admin-recorded-2",
            [
                ("shown", (recorded.shown).to_string().into()),
                (
                    "else",
                    (if projection.cancel_outstanding {
                        tr("admin-a-cancel-request-was-pending-then")
                    } else {
                        ""
                    })
                    .to_string()
                    .into(),
                ),
            ],
        )),
    })
}

/// The lab app's kept copy of the order: its sample, whether the lab app
/// cancelled it, how long it is kept and whether it is the version sent; or
/// why it is not shown. Its tests never show.
fn lab_app_copy(
    order: &MachineOrder,
    cached: Option<&CachedOrder>,
    now: Timestamp,
) -> (Vec<Fact>, Option<String>) {
    let Some(cached) = cached else {
        return (
            Vec::new(),
            Some(tr("admin-no-copy-of-this-order-from-the-lab-app").into()),
        );
    };
    let mut facts = vec![
        Fact {
            term: tr("admin-cancelled-in-the-lab-app"),
            value: Value::Text(format::yes_no(cached.tombstone).into()),
        },
        Fact {
            term: tr("admin-kept-until"),
            value: Value::Time(Some(format::moment_unix(cached.expiry, now))),
        },
    ];
    let note = match analyte_contract::decode::<analyte_contract::Order>(cached.document.as_bytes())
    {
        Ok(document) => {
            let version = document.fields().version;
            facts.push(Fact {
                term: tr("admin-its-version"),
                value: Value::Text(if version == order.version {
                    tr_args(
                        "admin-the-same-version-that-was-sent",
                        [("version", (version).to_string().into())],
                    )
                } else {
                    tr_args(
                        "admin-a-different-version-from-the-one-sent-so-its",
                        [("version", (version).to_string().into())],
                    )
                }),
            });
            None
        }
        Err(error) => Some(tr_args(
            "admin-the-lab-app-s-copy-cannot-be-read-so",
            [("error", (error).to_string().into())],
        )),
    };
    (facts, note)
}

/// The free text `message` carries about `item` of `order`: the machine's
/// notes, or its source as stored when Analyte cannot read it.
fn notes_of(message: &WorkEvidence, order: i64, item: u16) -> Vec<String> {
    message
        .custody
        .work
        .iter()
        .filter(|work| work.order == order && work.item == item)
        .flat_map(|work| source_evidence(work.source.as_str()).1)
        .collect()
}

/// One message from the machine about this item: who recorded it and how it
/// was applied, what the machine reported and the times it sent, as sent;
/// its notes as `reveal` says.
fn message_of(
    message: &WorkEvidence,
    order: i64,
    item: u16,
    reveal: Reveal,
    now: Timestamp,
) -> Message {
    let mut facts = vec![
        Fact {
            term: tr("admin-recorded-by-analyte"),
            value: Value::Time(Some(format::moment_unix(message.custody.recorded_at, now))),
        },
        Fact {
            term: tr("admin-outcome"),
            value: Value::Text(message.disposition.to_string()),
        },
    ];
    let mut notes = Vec::new();
    for work in message
        .custody
        .work
        .iter()
        .filter(|work| work.order == order && work.item == item)
    {
        facts.push(Fact {
            term: tr("admin-what-the-machine-reports"),
            value: Value::Text(
                work.execution
                    .map_or(tr("admin-execution-nothing"), format::execution)
                    .to_owned(),
            ),
        });
        facts.push(Fact {
            term: tr("admin-results-came-with-it"),
            value: Value::Text(format::yes_no(work.complete).into()),
        });
        let (times, written) = source_evidence(work.source.as_str());
        facts.extend(times);
        notes.extend(written);
    }
    let notes = match reveal {
        _ if notes.is_empty() => Notes::None,
        Reveal::Hidden { .. } => Notes::Hidden(tr_args(
            "admin-from-the-machine-hidden",
            [(
                "notes",
                (tr_count(
                    "admin-count-notes",
                    u64::try_from(notes.len()).unwrap_or(u64::MAX),
                ))
                .to_string()
                .into(),
            )],
        )),
        Reveal::Shown => Notes::Shown(notes),
    };
    Message {
        title: tr_args(
            "admin-message-received-2",
            [(
                "now",
                (message
                    .received_at
                    .as_str()
                    .parse::<Timestamp>()
                    .map_or_else(
                        |_| message.received_at.as_str().to_owned(),
                        |at| format::clock(at, now),
                    ))
                .to_string()
                .into(),
            )],
        ),
        facts,
        notes,
    }
}

/// The times the machine sent with its message, as sent, and its notes; a
/// source Analyte cannot read is shown as one note, unchanged.
fn source_evidence(source: &str) -> (Vec<Fact>, Vec<String>) {
    let unread = || (Vec::new(), vec![source.to_owned()]);
    let Ok(value) = serde_json::from_str::<serde_json::Value>(source) else {
        return unread();
    };
    let control = value
        .get("control")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let Ok(control) = analyte_hl7::law::RetainedControl::parse(control) else {
        return unread();
    };
    let estimate = match control.estimate() {
        "" => tr("admin-not-sent-the-earlier-expected-time-is-kept"),
        "\"\"" => tr("admin-sent-as-empty-cleared-by-the-machine"),
        supplied => supplied,
    };
    let header = value
        .get("header_time")
        .and_then(serde_json::Value::as_str)
        .unwrap_or(format::not_recorded());
    let event = match control.event_time() {
        "" => tr("admin-not-sent"),
        supplied => supplied,
    };
    let facts = vec![
        Fact {
            term: tr("admin-expected-ready-time-as-sent"),
            value: Value::Text(estimate.to_owned()),
        },
        Fact {
            term: tr("admin-message-time-and-zone"),
            value: Value::Text(header.to_owned()),
        },
        Fact {
            term: tr("admin-event-time-as-sent"),
            value: Value::Text(event.to_owned()),
        },
    ];
    let notes = value
        .get("notes")
        .and_then(serde_json::Value::as_array)
        .map(|notes| {
            notes
                .iter()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    (facts, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    // ADR 0016
    #[test]
    fn estimates_keep_null_and_absence_and_keep_notes_as_sent() {
        for (estimate, expected) in [
            ("", "Not sent; the earlier expected time is kept"),
            ("\"\"", "Sent as empty (cleared by the machine)"),
            ("20260101", "20260101"),
        ] {
            let mut fields = vec![""; 28];
            fields[0] = "ORC";
            fields[27] = estimate;
            let source = serde_json::json!({
                "control": fields.join("|"),
                "header_time": "20260101120000+0130",
                "notes": ["NTE|||<script>patient</script>"],
            })
            .to_string();
            let (facts, notes) = source_evidence(&source);
            let texts: Vec<&str> = facts
                .iter()
                .filter_map(|fact| match &fact.value {
                    Value::Text(text) => Some(text.as_str()),
                    Value::Code { .. }
                    | Value::Status(_)
                    | Value::Link(_)
                    | Value::Time(_)
                    | Value::Page { .. } => None,
                })
                .collect();
            assert!(texts.contains(&expected), "{texts:?}");
            assert!(texts.contains(&"20260101120000+0130"));
            assert_eq!(notes, ["NTE|||<script>patient</script>"]);
        }
        let (facts, notes) = source_evidence("not json");
        assert!(facts.is_empty());
        assert_eq!(notes, ["not json"]);
    }
}
