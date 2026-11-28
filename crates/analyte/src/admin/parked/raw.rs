//! Shows bounded original bytes of an item's linked record (POST /parked/{id}/raw), only after an authenticated session's view is recorded durably.
//!
//! The reason someone gives is optional and recorded with the view; the page
//! warns that the bytes may contain patient data and keeps the record's ID and
//! the session's ID under "Details for support".
use super::page::{Raw, RawRequest};
use super::receipt_id;
use crate::admin::view::list::cursor_value;
use crate::admin::view::report::{Problem, Section, respond};
use crate::admin::view::{Tab, frame::Frame};
use crate::{
    admin::{
        Error,
        server::{Context, sessions::Session},
    },
    deadline,
};
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{Identifier, Reason};
use analyte_store::{Audit, OperatorError, ParkedCounts, Store};
use askama::Template as _;
use axum::{
    Extension, Form,
    extract::{Path, State},
    http::StatusCode,
    response::Response,
};
use jiff::Timestamp;
use serde::Deserialize;
use std::sync::Arc;
/// Refusals and boundary failures of an audited raw-evidence page.
#[derive(Debug, thiserror::Error)]
pub enum RawError {
    /// Retained evidence could not be queried.
    #[error(transparent)]
    Evidence(#[from] OperatorError),
    /// Disclosure could not be audited durably.
    #[error(transparent)]
    Audit(#[from] analyte_store::StorageError),
    /// A supplied cursor does not fit its representation.
    #[error(transparent)]
    Integer(#[from] std::num::TryFromIntError),
    /// Receipt pages do not support a frame offset.
    #[error("{}", analyte_i18n::text("admin-raw-receipt-offset"))]
    ReceiptOffsetNotAllowed,
    /// The cursor lies outside retained bytes.
    #[error("{}", analyte_i18n::text("admin-raw-cursor-outside"))]
    RawCursorOutsideEvidence,
    /// The next cursor cannot be represented.
    #[error("{}", analyte_i18n::text("admin-raw-cursor-overflow"))]
    RawCursorOverflow,
    /// A retained frame sequence is invalid.
    #[error("{}", analyte_i18n::text("admin-raw-corrupt"))]
    Corruption,
}
impl From<analyte_store::WorkerError> for RawError {
    fn from(error: analyte_store::WorkerError) -> Self {
        Self::Evidence(error.into())
    }
}
const RAW_PAGE: usize = 4096;

/// The audit action of every view of original bytes or of a machine's free
/// text; Activity does not list these views as changes.
pub(in crate::admin) const RAW_VIEW: &str = "admin-raw-view";

/// Which protected bytes to display for a parked item's linked record.
#[derive(clap::ValueEnum, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    /// The complete message as stored.
    #[value(help = tr("admin-the-message-as-stored"))]
    Receipt,
    /// Individual frames as received.
    #[value(help = tr("admin-the-pieces-as-they-arrived-from-the-machine"))]
    Frames,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::admin) struct RawForm {
    csrf: String,
    target: Identifier,
    source: Source,
    #[serde(default, deserialize_with = "cursor_value")]
    after: u64,
    #[serde(default, deserialize_with = "cursor_value")]
    offset: u64,
    #[serde(default)]
    reason: String,
}

/// The linked record and cursor for an audited view of protected bytes.
#[derive(clap::Args)]
pub struct Request {
    #[arg(help = tr("cli-help-main-parked-raw-target"), value_parser = Identifier::new)]
    target: Identifier,
    #[arg(long, value_enum, help = tr("cli-help-main-parked-raw-source"))]
    source: Source,
    #[arg(long, default_value_t = 0, help = tr("cli-help-main-parked-raw-after"))]
    after: u64,
    #[arg(long, default_value_t = 0, help = tr("cli-help-main-parked-raw-offset"))]
    offset: u64,
    #[arg(long, help = tr("cli-help-main-parked-reason"))]
    reason: String,
}

struct RawPage {
    bytes: Vec<u8>,
    next: Option<RawCursor>,
}

#[derive(Clone, Copy, Default)]
struct RawCursor {
    after: u64,
    offset: u64,
}

fn read_raw(s: &Store, form: &Request) -> Result<Option<RawPage>, RawError> {
    match form.source {
        Source::Receipt => {
            if form.offset != 0 {
                return Err(RawError::ReceiptOffsetNotAllowed);
            }
            let Some(id) = receipt_id(&form.target) else {
                return Ok(None);
            };
            let Some(receipt) = s.receipt(id)? else {
                return Ok(None);
            };
            let after = usize::try_from(form.after).map_err(RawError::Integer)?;
            let Some(tail) = receipt.raw.get(after..) else {
                return Err(RawError::RawCursorOutsideEvidence);
            };
            let bytes: Vec<u8> = tail.iter().take(RAW_PAGE).copied().collect();
            let next = after
                .checked_add(bytes.len())
                .ok_or(RawError::RawCursorOverflow)?;
            Ok(Some(RawPage {
                bytes,
                next: if next < receipt.raw.len() {
                    Some(RawCursor {
                        after: u64::try_from(next).map_err(RawError::Integer)?,
                        offset: 0,
                    })
                } else {
                    None
                },
            }))
        }
        Source::Frames => {
            let after = i64::try_from(form.after).map_err(RawError::Integer)?;
            let frames = s.frames(&form.target, after)?;
            let Some(frame) = frames.first() else {
                return Ok(None);
            };
            let offset = usize::try_from(form.offset).map_err(RawError::Integer)?;
            let tail = frame
                .raw
                .get(offset..)
                .ok_or(RawError::RawCursorOutsideEvidence)?;
            let bytes: Vec<_> = tail.iter().take(RAW_PAGE).copied().collect();
            let end = offset
                .checked_add(bytes.len())
                .ok_or(RawError::RawCursorOverflow)?;
            Ok(Some(RawPage {
                bytes,
                next: Some(if end < frame.raw.len() {
                    RawCursor {
                        after: form.after,
                        offset: u64::try_from(end).map_err(RawError::Integer)?,
                    }
                } else {
                    RawCursor {
                        after: u64::try_from(frame.sequence).map_err(|_| RawError::Corruption)?,
                        offset: 0,
                    }
                }),
            }))
        }
    }
}

/// What the store answered for a raw view.
enum Shown {
    /// No parked item has this number.
    NoItem,
    /// Nothing follows at this cursor, so nothing was recorded.
    Nothing,
    /// The view was recorded; these bytes may be shown.
    Page(RawPage, ParkedCounts),
}

impl Source {
    const fn as_str(&self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::Frames => "frames",
        }
    }

    /// What the bytes are, as the page names them.
    fn what(&self) -> &'static str {
        match self {
            Self::Receipt => tr("admin-the-message-as-stored"),
            Self::Frames => tr("admin-the-pieces-as-they-arrived-from-the-machine"),
        }
    }
}

pub(in crate::admin) async fn raw(
    State(state): State<Arc<Context>>,
    Path(id): Path<i64>,
    Extension(session): Extension<Arc<Session>>,
    Form(form): Form<RawForm>,
) -> Response {
    let Some(actor) = session.actor().cloned() else {
        return Problem::SignIn.page(&state, None, Section::NeedsReview(Some(id)));
    };
    if !session.csrf_valid(&form.csrf) {
        return Problem::FormExpired.page(&state, Some(&session), Section::NeedsReview(Some(id)));
    }
    let form = Request {
        target: form.target,
        source: form.source,
        after: form.after,
        offset: form.offset,
        reason: form.reason,
    };
    let target = form.target.clone();
    let source = form.source.as_str();
    let what = form.source.what();
    let cursor = RawCursor {
        after: form.after,
        offset: form.offset,
    };
    let typed = form.reason.clone();
    let shown = read_audited(&state.store, id, actor.clone(), form).await;
    let (page, counts) = match shown {
        Ok(Shown::Page(page, counts)) => (page, counts),
        Ok(Shown::NoItem) => {
            return Problem::NotFound.page(&state, Some(&session), Section::NeedsReview(Some(id)));
        }
        Ok(Shown::Nothing) => {
            return Problem::NothingMore.page(
                &state,
                Some(&session),
                Section::NeedsReview(Some(id)),
            );
        }
        Err(Error::Raw(RawError::Evidence(OperatorError::Purged))) => {
            return Problem::Purged.page(&state, Some(&session), Section::NeedsReview(Some(id)));
        }
        Err(error) => {
            return Problem::from(error).page(
                &state,
                Some(&session),
                Section::NeedsReview(Some(id)),
            );
        }
    };
    let view = shown_page(
        &state,
        (&session, &actor),
        id,
        (target, source, what),
        cursor,
        typed,
        &page,
        counts,
    );
    respond(
        &state,
        Some(&session),
        Section::NeedsReview(Some(id)),
        StatusCode::OK,
        view.render(),
    )
}

/// Show one bounded, audited page of original bytes. Output can contain patient data.
///
/// # Errors
/// Reports invalid evidence or cursor, store and audit failures, and output errors.
pub async fn print(
    program: &crate::installation::config::Program,
    id: i64,
    actor: Identifier,
    request: Request,
) -> Result<(), Error> {
    use crate::operator::display::line;

    let mut store = crate::open_system_store(program).await?;
    let shown = read_audited(&store, id, actor, request).await;
    store.shutdown(deadline()?).await?;
    match shown? {
        Shown::NoItem => Err(OperatorError::Conflict.into()),
        Shown::Nothing => Ok(line(tr("cli-no-more-raw-evidence"))?),
        Shown::Page(page, _) => {
            line(tr("setup-bytes-received-may-contain-patient-data"))?;
            for text in dump(&page.bytes) {
                line(&text)?;
            }
            if let Some(next) = page.next {
                let options = format!("--after {} --offset {}", next.after, next.offset);
                line(&tr_args(
                    "cli-continue-with-options",
                    [("options", options.into())],
                ))?;
            }
            Ok(())
        }
    }
}

async fn read_audited(
    store: &analyte_store::Handle,
    id: i64,
    actor: Identifier,
    form: Request,
) -> Result<Shown, Error> {
    let reason = Reason::new(if form.reason.is_empty() {
        "operator requested raw evidence"
    } else {
        &form.reason
    })?;
    let audit = Audit {
        actor,
        action: Identifier::new(RAW_VIEW)?,
        targets: vec![
            Identifier::new(&format!("parked:{id}"))?,
            form.target.clone(),
            Identifier::new(&format!(
                "{}-offset:{}:{}",
                form.source.as_str(),
                form.after,
                form.offset
            ))?,
        ],
        time: Timestamp::now().as_second(),
        reason,
    };
    Ok(store
        .request::<_, RawError>(deadline()?, move |s| {
            let Some(row) = s.parked_item(id)? else {
                return Ok(Shown::NoItem);
            };
            let evidence = row.details().map_err(OperatorError::from)?;
            if !evidence.targets.contains(&form.target) {
                return Err(OperatorError::AuditMismatch.into());
            }
            let Some(page) = read_raw(s, &form)? else {
                return Ok(Shown::Nothing);
            };
            s.audit(&audit)?;
            Ok(Shown::Page(page, s.parked_counts()?))
        })
        .await?)
}

/// The page showing `page`'s bytes of `target`, read from `source` at `cursor`,
/// with the form for the next part carrying the reason typed before.
#[expect(
    clippy::too_many_arguments,
    reason = "each value is one fact the page shows"
)]
fn shown_page(
    state: &Context,
    (session, actor): (&Session, &Identifier),
    id: i64,
    (target, source, what): (Identifier, &'static str, &'static str),
    cursor: RawCursor,
    typed: String,
    page: &RawPage,
    counts: ParkedCounts,
) -> Raw {
    let continued = cursor.after != 0 || cursor.offset != 0;
    Raw {
        frame: Frame::new(
            state,
            Tab::NeedsReview,
            crate::admin::view::format::original_message(),
            Some(counts.open),
            Some(session),
            Timestamp::now(),
        ),
        head: Section::NeedsReview(Some(id)).head(crate::admin::view::format::original_message()),
        what: if continued {
            tr_args("admin-raw-continued", [("what", what.into())])
        } else {
            what.to_owned()
        },
        lines: dump(&page.bytes),
        more: page.next.map(|next| RawRequest {
            action: format!("/parked/{id}/raw"),
            csrf: session.csrf.form_value().to_owned(),
            target: target.as_str().to_owned(),
            after: next.after,
            offset: next.offset,
            field: "raw-reason".into(),
            reason: typed,
            buttons: vec![(source, tr("admin-show-the-next-part"))],
        }),
        support: vec![
            tr_args(
                "admin-linked-record-3",
                [("target", (target.as_str()).to_string().into())],
            ),
            tr_args(
                "admin-source-cursor-offset",
                [
                    ("source", (source).to_string().into()),
                    ("after", (cursor.after).to_string().into()),
                    ("offset", (cursor.offset).to_string().into()),
                ],
            ),
            tr_args(
                "admin-view-recorded-for",
                [("actor", (actor.as_str()).to_string().into())],
            ),
        ],
    }
}

/// Each 16 bytes as one line: every byte exactly in hex, then the same bytes as
/// text, with bytes that are not plain letters or signs shown as dots.
fn dump(bytes: &[u8]) -> Vec<String> {
    bytes
        .chunks(16)
        .map(|chunk| {
            let hex: String = chunk.iter().map(|byte| format!("{byte:02x} ")).collect();
            let text: String = chunk
                .iter()
                .map(|byte| {
                    if byte.is_ascii_graphic() || *byte == b' ' {
                        char::from(*byte)
                    } else {
                        '.'
                    }
                })
                .collect();
            format!("{hex:<48} | {text}")
        })
        .collect()
}
