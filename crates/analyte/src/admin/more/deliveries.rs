//! Serves Deliveries (GET /deliveries) with its All and Not delivered filters, and the audited Send again: its confirmation drawn over the list (GET /deliveries/{id}/resend) and the action (POST), which keeps the same delivery ID and bytes.
//!
//! No script: the dialog is the list with a `.scrim`, its Cancel is a link
//! back to the list, and the form posts with the session's form token. The
//! shared request guard already refused a post without a session or with a
//! wrong token; the action checks again and asks for a signed-in session.
//! Sending again never sends an order to a machine: it only queues the kept
//! delivery for the lab app again (safety rules 4 and 8).
use super::page::{Deliveries, DeliveryRow, List, Look, ResendDialog};
use super::{Outcome, next_href, report};
use crate::admin::command::{
    live::Lines,
    pages::{audit, with_store},
};
use crate::admin::error::CommandError;
use crate::admin::parked::checked;
use crate::admin::server::sessions::{Session, signed_in};
use crate::admin::view::list::{Empty, PAGE, cursor_value, one_page};
use crate::admin::view::parts::ReasonDialog;
use crate::admin::view::{
    Tab, Tone, format,
    frame::Frame,
    report::{Chip, Problem, Section, read_within, respond},
};
use crate::admin::{Error, server::Context};
use crate::deadline;
use crate::installation::config::Program;
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{DeliveryId, Identifier, Reason};
use analyte_store::{
    DeliveryCounts, DeliveryFilter, DeliveryKind, DeliveryState, Handle, ListedDelivery,
    RecentOutcome, StoredDelivery,
};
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

/// Which deliveries the list shows; the sidebar's link opens them all.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum DeliveryShow {
    /// Every delivery.
    #[default]
    #[value(help = tr("admin-all"))]
    All,
    /// Every delivery the lab app has not accepted yet.
    #[value(help = tr("admin-not-delivered"))]
    Undelivered,
}

impl DeliveryShow {
    const fn filter(self) -> DeliveryFilter {
        match self {
            Self::All => DeliveryFilter::All,
            Self::Undelivered => DeliveryFilter::Undelivered,
        }
    }

    const fn href(self) -> &'static str {
        match self {
            Self::All => "/deliveries",
            Self::Undelivered => "/deliveries?show=undelivered",
        }
    }
}

/// GET /deliveries's query: the filter and the cursor of the page.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::admin) struct DeliveriesQuery {
    #[serde(default)]
    show: DeliveryShow,
    #[serde(default, deserialize_with = "cursor_value")]
    after: u64,
}

/// What the list reads in one store request.
struct Read {
    counts: DeliveryCounts,
    rows: Vec<ListedDelivery>,
    more: bool,
}

pub(in crate::admin) async fn deliveries(
    State(state): State<Arc<Context>>,
    Query(query): Query<DeliveriesQuery>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let show = query.show;
    super::show(
        &state,
        session.as_ref(),
        Tab::Deliveries,
        read(&state.store, show, query.after),
        |read, session, now| page(&state, session, show, &read, None, now).render(),
    )
    .await
}

/// Prints the bounded delivery list after recording the operator's reason.
/// # Errors
/// Reports store, audit, cursor and output failures.
pub async fn print_deliveries(
    program: &Program,
    actor: Identifier,
    after: u64,
    show: DeliveryShow,
    reason: Reason,
) -> Result<(), Error> {
    delivery_lines(program, actor, after, show, reason)
        .await?
        .print()
}

pub(in crate::admin) async fn delivery_lines(
    program: &Program,
    actor: Identifier,
    after: u64,
    show: DeliveryShow,
    reason: Reason,
) -> Result<Lines, Error> {
    let read = with_store(program, async |store| {
        let rows = read(store, show, after).await?;
        audit(store, actor, "deliveries-list", reason.as_str()).await?;
        Ok(rows)
    })
    .await?;
    Ok(super::printed::deliveries(list(
        show,
        &read,
        Timestamp::now(),
    )))
}

async fn read(store: &Handle, show: DeliveryShow, after: u64) -> Result<Read, Error> {
    let after = i64::try_from(after)?;
    let filter = show.filter();
    Ok(store
        .read::<_, CommandError>(deadline()?, move |s| {
            let (rows, more) = one_page::<_, CommandError>(
                s.listed_deliveries_up_to(after, filter, PAGE + 1)?,
                PAGE,
                |last| {
                    Ok(!s
                        .listed_deliveries_up_to(last.delivery.sequence, filter, 1)?
                        .is_empty())
                },
            )?;
            Ok(Read {
                counts: s.delivery_counts()?,
                rows,
                more,
            })
        })
        .await?)
}

fn page(
    state: &Context,
    session: Option<&Session>,
    show: DeliveryShow,
    read: &Read,
    dialog: Option<ResendDialog>,
    now: Timestamp,
) -> Deliveries {
    Deliveries {
        frame: Frame::new(
            state,
            Tab::Deliveries,
            Tab::Deliveries.label(),
            None,
            session,
            now,
        ),
        list: list(show, read, now),
        dialog,
    }
}

fn list(show: DeliveryShow, read: &Read, now: Timestamp) -> List<DeliveryRow> {
    let chips = [
        (DeliveryShow::All, tr("admin-all"), read.counts.all),
        (
            DeliveryShow::Undelivered,
            tr("admin-not-delivered"),
            read.counts.undelivered,
        ),
    ]
    .into_iter()
    .map(|(filter, label, count)| Chip {
        href: filter.href(),
        label,
        count,
        current: filter == show,
    })
    .collect();
    let shown = match show {
        DeliveryShow::All => read.counts.all,
        DeliveryShow::Undelivered => read.counts.undelivered,
    };
    List {
        chips,
        empty: read.rows.is_empty().then(|| empty(show, shown)),
        next: read.rows.last().filter(|_| read.more).map(|last| {
            (
                last.delivery.sequence,
                next_href(show.href(), last.delivery.sequence),
            )
        }),
        rows: read.rows.iter().map(|row| delivery_row(row, now)).collect(),
    }
}

/// What a filter with nothing on this page says.
fn empty(show: DeliveryShow, shown: u64) -> Empty {
    if shown > 0 {
        return Empty {
            good: false,
            title: tr("admin-no-more-deliveries"),
            text: tr("admin-this-page-is-past-the-last-delivery"),
            link: Some((DeliveryShow::All.href(), format::first_page().into())),
        };
    }
    match show {
        DeliveryShow::All => Empty {
            good: false,
            title: tr("admin-no-deliveries-yet"),
            text: tr("admin-results-and-order-messages-analyte-sends-to-a-lab"),
            link: None,
        },
        DeliveryShow::Undelivered => Empty {
            good: false,
            title: tr("admin-nothing-waits-for-a-lab-app"),
            text: tr("admin-every-delivery-listed-was-accepted-by-its-lab-app"),
            link: Some((
                DeliveryShow::All.href(),
                tr("admin-show-all-deliveries").into(),
            )),
        },
    }
}

/// One delivery's row: what it carries, from which machine to which lab app,
/// and how it stands in the existing delivery words; its ID stays on hover.
fn delivery_row(row: &ListedDelivery, now: Timestamp) -> DeliveryRow {
    let delivery = &row.delivery;
    let (sample, results) = match &row.reading {
        Some(RecentOutcome::Results { results, samples }) => {
            (format::samples(samples), Some(*results))
        }
        Some(RecentOutcome::Failed) | None => (None, None),
    };
    let id = uuid::Uuid::from(delivery.id);
    DeliveryRow {
        position: tr_args(
            "admin-delivery-position",
            [
                ("sequence", delivery.sequence.to_string().into()),
                ("tries", row.tries.to_string().into()),
            ],
        ),
        queued: row.queued_at.map(|at| format::moment_unix(at, now)),
        sample,
        kind: match row.kind {
            DeliveryKind::Result => None,
            DeliveryKind::OrderEvent => Some(tr("admin-order-message")),
            DeliveryKind::ReviewNotice => Some(tr("admin-needs-review-notice")),
        },
        from: (!row.machines.is_empty()).then(|| {
            row.machines
                .iter()
                .map(Identifier::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        }),
        to: delivery.destination.as_str().to_owned(),
        results,
        outcome: outcome(delivery),
        resend: resendable(delivery.state).then(|| resend_href(id)),
    }
}

/// How a delivery stands, as every page shows its state; its ID and stored
/// state on hover.
fn outcome(delivery: &StoredDelivery) -> Look {
    let look = format::delivery_look(delivery.state);
    Look {
        tone: look.tone,
        icon: look.icon,
        word: look.word,
        exact: tr_args(
            "admin-delivery",
            [
                ("id", (uuid::Uuid::from(delivery.id)).to_string().into()),
                ("state", (delivery.state).to_string().into()),
            ],
        ),
        note: None,
    }
}

/// Whether the page offers Send again for a delivery in `state`; the store
/// checks again when it runs.
const fn resendable(state: DeliveryState) -> bool {
    match state {
        DeliveryState::Done
        | DeliveryState::Parked
        | DeliveryState::Paused
        | DeliveryState::Declined => true,
        DeliveryState::Pending | DeliveryState::InFlight | DeliveryState::Conflict => false,
    }
}

/// The Send again dialog's address for delivery `id`.
fn resend_href(id: uuid::Uuid) -> String {
    format!("/deliveries/{id}/resend")
}

fn delivery_id(text: &str) -> Result<DeliveryId, Error> {
    Ok(uuid::Uuid::parse_str(text)?.try_into()?)
}

/// The form the Send again dialog posts; its fields are unchanged.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::admin) struct Confirmation {
    csrf: String,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    confirm: String,
    #[serde(default)]
    acknowledge_superseded: bool,
}

pub(in crate::admin) async fn confirm_resend(
    State(state): State<Arc<Context>>,
    Path(text): Path<String>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let Some(session) = signed_in(session.as_ref()) else {
        return Problem::SignIn.page(&state, None, Section::More(Tab::Deliveries));
    };
    open(&state, session, &text, "", false, None).await
}

/// The first page of the list under the Send again dialog: OK on a first look,
/// 400 with `error` when a sent reason was refused; a delivery that is not
/// found is refused instead.
async fn open(
    state: &Context,
    session: &Session,
    text: &str,
    typed: &str,
    superseded: bool,
    error: Option<&'static str>,
) -> Response {
    let section = Section::More(Tab::Deliveries);
    let id = match delivery_id(text) {
        Ok(id) => id,
        Err(error) => {
            return Problem::Refused(error.to_string()).page(state, Some(session), section);
        }
    };
    let both = async {
        let until = deadline()?;
        let delivery = state
            .store
            .read::<_, CommandError>(until, move |s| Ok(s.delivery(id)?))
            .await?;
        Ok::<_, Error>((delivery, read(&state.store, DeliveryShow::All, 0).await?))
    };
    let (delivery, read) = match read_within(both).await {
        Ok((Some(delivery), read)) => (delivery, read),
        Ok((None, _)) => {
            return Problem::Refused(analyte_store::DeliveryError::UnknownDelivery.to_string())
                .page(state, Some(session), section);
        }
        Err(problem) => return problem.page(state, Some(session), section),
    };
    let form = ReasonDialog {
        action: resend_href(uuid::Uuid::from(id)),
        title: tr("admin-send-this-delivery-again"),
        text: tr_args(
            "admin-analyte-sends-it-to-lab-app-again-unchanged-and",
            [
                (
                    "destination",
                    (delivery.destination.as_str()).to_string().into(),
                ),
                (
                    "word",
                    (format::delivery_look(delivery.state).word)
                        .to_string()
                        .into(),
                ),
            ],
        ),
        placeholder: tr("admin-for-example-the-lab-app-team-asked-for-it"),
        hint: tr("admin-required-up-to-256-characters-recorded-with-the-action"),
        button: format::send_again(),
        csrf: session.csrf.form_value().to_owned(),
        cancel: Tab::Deliveries.href().into(),
        reason: typed.to_owned(),
        error,
    };
    let dialog = ResendDialog {
        form,
        support: vec![tr_args(
            "admin-support-delivery",
            [("id", uuid::Uuid::from(id).to_string().into())],
        )],
        superseded,
    };
    let html = page(
        state,
        Some(session),
        DeliveryShow::All,
        &read,
        Some(dialog),
        Timestamp::now(),
    )
    .render();
    let status = if error.is_some() {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::OK
    };
    respond(state, Some(session), section, status, html)
}

pub(in crate::admin) async fn resend(
    State(state): State<Arc<Context>>,
    Path(text): Path<String>,
    Extension(session): Extension<Arc<Session>>,
    Form(form): Form<Confirmation>,
) -> Response {
    let section = Section::More(Tab::Deliveries);
    let Some(actor) = session
        .actor()
        .filter(|_| session.csrf_valid(&form.csrf) && form.confirm == "yes")
        .cloned()
    else {
        return Problem::SignIn.page(&state, None, section);
    };
    let reason = match checked(&form.reason) {
        Ok(reason) => reason,
        Err(error) => {
            return open(
                &state,
                &session,
                &text,
                &form.reason,
                form.acknowledge_superseded,
                Some(error),
            )
            .await;
        }
    };
    let id = match delivery_id(&text) {
        Ok(id) => id,
        Err(error) => {
            return Problem::Refused(error.to_string()).page(&state, Some(&session), section);
        }
    };
    match crate::operator::recovery::resend(
        &state.store,
        id,
        form.acknowledge_superseded,
        actor,
        reason,
    )
    .await
    {
        Ok(()) => report(
            &state,
            &session,
            Tab::Deliveries,
            StatusCode::OK,
            Outcome {
                title: tr("admin-queued-to-send-again"),
                tone: Tone::Good,
                alert: tr("admin-the-delivery-is-queued-to-send-again").into(),
                text: tr("admin-it-goes-to-the-lab-app-unchanged-with-the").into(),
            },
            vec![tr_args(
                "admin-support-delivery",
                [("id", uuid::Uuid::from(id).to_string().into())],
            )],
        ),
        Err(error) => Problem::Refused(error.to_string()).page(&state, Some(&session), section),
    }
}
