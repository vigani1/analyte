//! Lists stored recordings and serves audited de-identified copies to signed-in operators.
use crate::admin::server::{Context, sessions::Session};
use crate::admin::view::{
    Column, Tab,
    format::{self, Part},
    frame::Frame,
    report::{Crumb, Head, Problem, Section, respond},
};
use crate::operator::captures::{self, EncodedCopy, Recording};
use analyte_i18n::{Language, text as tr};
use analyte_model::Identifier;
use askama::Template as _;
use axum::{
    Extension, Form,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use std::{sync::Arc, time::Duration};

/// Includes form URL encoding of the full reason and filename bounds.
pub(in crate::admin) const FORM_LIMIT: usize = 4096;

/// Leaves time for the audit and bounded file I/O around de-identification.
pub(in crate::admin) const DOWNLOAD_BUDGET: Duration =
    Duration::from_secs(captures::deidentify::TIME_LIMIT_SECONDS + 10);

pub(super) fn href(id: &str) -> String {
    format!("{}/recordings", format::machine_href(id))
}

#[derive(askama::Template)]
#[template(path = "pages/machines/recordings.html")]
struct Page {
    frame: Frame,
    head: Head,
    action: String,
    csrf: String,
    recordings: Vec<Recording>,
}

fn columns() -> [Column; 4] {
    [
        Column::text(tr("admin-recording-file")),
        Column::text(tr("admin-recording-size")),
        Column::text(tr("admin-recording-last-change")),
        Column::text(tr("admin-recording-action")),
    ]
}

fn section(id: &str) -> Section<'_> {
    Section::Machines(Some(id))
}

async fn known_machine(state: &Arc<Context>, id: &str) -> Result<(), Problem> {
    if state
        .machines
        .iter()
        .any(|machine| machine.id.as_str() == id)
    {
        return Ok(());
    }
    let listed = crate::admin::setup::listed(state)
        .await
        .map_err(|error| Problem::Settings(error.to_string()))?;
    if listed.iter().any(|machine| machine.id == id) {
        Ok(())
    } else {
        Err(Problem::NotFound)
    }
}

/// Shows only filenames and filesystem metadata, after auditing the list.
pub(in crate::admin) async fn show(
    State(state): State<Arc<Context>>,
    Path(id): Path<String>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let session = session.as_ref().map(|Extension(session)| session.as_ref());
    let Some((session, actor)) = session.and_then(|session| Some((session, session.actor()?)))
    else {
        return Problem::SignIn.page(&state, session, section(&id));
    };
    match read_list(&state, &id, actor.clone()).await {
        Ok(recordings) => {
            let title = tr("admin-recordings");
            let page = Page {
                frame: Frame::new(
                    &state,
                    Tab::Machines,
                    title,
                    None,
                    Some(session),
                    jiff::Timestamp::now(),
                ),
                head: Head {
                    crumbs: vec![
                        Crumb::link(Tab::Machines.label(), Tab::Machines.href()),
                        Crumb::link(&id, format::machine_href(&id)),
                        Crumb::here(title),
                    ],
                    title: title.into(),
                    status: None,
                    lede: None,
                },
                action: href(&id),
                csrf: session.csrf.form_value().to_owned(),
                recordings,
            };
            respond(
                &state,
                Some(session),
                section(&id),
                StatusCode::OK,
                page.render(),
            )
        }
        Err(problem) => problem.page(&state, Some(session), section(&id)),
    }
}

async fn read_list(
    state: &Arc<Context>,
    id: &str,
    actor: Identifier,
) -> Result<Vec<Recording>, Problem> {
    known_machine(state, id).await?;
    let audit = captures::list_audit(actor, Some(id)).map_err(refuse)?;
    captures::record_audit(&state.store, audit)
        .await
        .map_err(refuse)?;
    let directory = state.directory.clone();
    let machine = id.to_owned();
    let language = Language::current();
    tokio::task::spawn_blocking(move || {
        language.sync_scope(|| captures::list_in(&directory, &machine))
    })
    .await
    .map_err(refuse)?
    .map_err(refuse)
}

/// Form inputs only; the operator comes from the signed-in session.
#[derive(serde::Deserialize)]
pub(in crate::admin) struct Submitted {
    file: String,
    #[serde(default)]
    reason: String,
}

/// Audits the request and downloads a complete copy without serving the source.
pub(in crate::admin) async fn download(
    State(state): State<Arc<Context>>,
    Path(id): Path<String>,
    Extension(session): Extension<Arc<Session>>,
    Form(form): Form<Submitted>,
) -> Response {
    let Some(actor) = session.actor() else {
        return Problem::SignIn.page(&state, Some(&session), section(&id));
    };
    match make_copy(&state, &id, actor.clone(), form)
        .await
        .and_then(attachment)
    {
        Ok(copy) => copy,
        Err(problem) => problem.page(&state, Some(&session), section(&id)),
    }
}

async fn make_copy(
    state: &Arc<Context>,
    id: &str,
    actor: Identifier,
    form: Submitted,
) -> Result<EncodedCopy, Problem> {
    known_machine(state, id).await?;
    if form.reason.trim().is_empty() {
        return Err(Problem::Recording(
            tr("admin-recording-reason-required").into(),
        ));
    }
    let audit = captures::copy_audit(actor, id, &form.file, &form.reason).map_err(refuse)?;
    let slot = state
        .recording_copy
        .clone()
        .try_acquire_owned()
        .map_err(|_| Problem::Recording(tr("admin-recording-download-busy").into()))?;
    // If the browser disconnects after the audit, the bounded worker can finish
    // in memory. It holds the slot until then and leaves the original untouched.
    captures::record_audit(&state.store, audit)
        .await
        .map_err(refuse)?;
    let directory = state.directory.clone();
    let machine = id.to_owned();
    let language = Language::current();
    tokio::task::spawn_blocking(move || {
        let _slot = slot;
        language.sync_scope(|| captures::copy_for_download(&directory, &machine, &form.file))
    })
    .await
    .map_err(refuse)?
    .map_err(refuse)
}

fn attachment(copy: EncodedCopy) -> Result<Response, Problem> {
    let file = format::path_segment(&copy.file);
    let disposition =
        HeaderValue::from_str(&format!("attachment; filename*=UTF-8''{file}")).map_err(refuse)?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        copy.bytes,
    )
        .into_response())
}

fn refuse(error: impl std::fmt::Display) -> Problem {
    Problem::Recording(error.to_string())
}
