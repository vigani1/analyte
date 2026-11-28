//! Shows retained software observations and confirms one exact software warning.
use crate::admin::Error;
use crate::admin::error::CommandError;
use crate::admin::server::{Context, sessions::Session};
use crate::admin::view::{
    Tone, format,
    report::{Fact, Problem, Section, Value},
};
use analyte_config::software_version::{Check, ExpectedVersions};
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{Digest, Identifier, Reason};
use analyte_store::{Audit, Handle};
use axum::{
    Extension, Form,
    extract::{Path, State},
    response::{IntoResponse, Redirect, Response},
};
use jiff::Timestamp;
use std::sync::Arc;

const CONFIRMED_ACTION: &str = "settings-checked-for-software-version";

#[derive(Default)]
pub(super) struct Software {
    pub(super) warning: Option<Panel>,
    pub(super) facts: Vec<Fact>,
    pub(super) history: Vec<String>,
    pub(super) older: bool,
}

pub(super) struct Panel {
    pub(super) tone: Tone,
    pub(super) text: String,
    pub(super) first_seen: Timestamp,
    pub(super) confirm: Option<Confirmation>,
}

pub(super) struct Confirmation {
    pub(super) action: String,
    pub(super) csrf: String,
    pub(super) version: Identifier,
}

pub(super) async fn detail(
    state: &Context,
    session: Option<&Session>,
    id: &str,
    now: Timestamp,
) -> Result<Software, Error> {
    let Some(machine) = state.machines.iter().find(|entry| entry.id.as_str() == id) else {
        return Ok(Software::default());
    };
    let check = machine.software.as_ref().and_then(Check::expected);
    let machine_id = machine.id.clone();
    let revision = check.map(|check| check.revision);
    let action = Identifier::new(CONFIRMED_ACTION)?;
    let (observation, audits, older) = state
        .store
        .read::<_, CommandError>(crate::deadline()?, move |store| {
            let observation = revision
                .map(|revision| store.software_observation(&machine_id, revision))
                .transpose()?
                .flatten();
            let (audits, older) = store.audits_with_primary_target(&machine_id, &action)?;
            Ok((observation, audits, older))
        })
        .await?;
    let mut facts = Vec::new();
    if let Some(check) = check {
        facts.push(Fact {
            term: tr("admin-software-versions-checked"),
            value: Value::Text(
                check
                    .checked
                    .iter()
                    .map(Identifier::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        });
    } else if machine.software.is_some() {
        facts.push(Fact {
            term: tr("admin-software-version"),
            value: Value::Text(crate::machine::software_version::unchecked_warning().to_owned()),
        });
    }
    let mut warning = None;
    if let Some((check, observed)) = check.zip(observation) {
        let report = observed.warning;
        facts.extend([
            Fact {
                term: tr("admin-last-unexpected-software-version"),
                value: Value::Text(
                    report
                        .reported
                        .as_ref()
                        .map_or(tr("admin-unknown"), Identifier::as_str)
                        .to_owned(),
                ),
            },
            Fact {
                term: tr("admin-first-seen"),
                value: Value::Time(Some(format::moment(report.first_seen, now))),
            },
            Fact {
                term: tr("admin-last-seen"),
                value: Value::Time(Some(format::moment(observed.last_seen, now))),
            },
        ]);
        if !observed.confirmed {
            warning = Some(Panel {
                tone: Tone::Attention,
                text: crate::machine::software_version::message(&machine.id, check, &report),
                first_seen: report.first_seen,
                confirm: session
                    .zip(report.reported)
                    .map(|(session, version)| Confirmation {
                        action: format!("{}/confirm-software", format::machine_href(id)),
                        csrf: session.csrf.form_value().to_owned(),
                        version,
                    }),
            });
        }
    }
    let history = audits
        .iter()
        .rev()
        .filter_map(|audit| {
            let [_, version] = audit.targets.as_slice() else {
                return None;
            };
            Some(tr_args(
                "admin-software-confirmation",
                [
                    ("version", version.as_str().into()),
                    ("actor", audit.actor.as_str().into()),
                    ("time", format::moment_unix(audit.time, now).exact.into()),
                ],
            ))
        })
        .collect();
    Ok(Software {
        warning,
        facts,
        history,
        older,
    })
}

/// Form identity comes from the reviewed warning. The session supplies the actor.
#[derive(serde::Deserialize)]
pub(in crate::admin) struct Submitted {
    version: Identifier,
    first_seen: Timestamp,
}

pub(in crate::admin) async fn submit(
    State(state): State<Arc<Context>>,
    Extension(session): Extension<Arc<Session>>,
    Path(id): Path<String>,
    Form(form): Form<Submitted>,
) -> Response {
    let Some(machine) = state.machines.iter().find(|entry| entry.id.as_str() == id) else {
        return Problem::NotFound.page(&state, Some(&session), Section::Machines(None));
    };
    let refusal =
        |text| Problem::Refused(text).page(&state, Some(&session), Section::Machines(Some(&id)));
    let (Some(check), Some(actor)) = (
        machine.software.as_ref().and_then(Check::expected),
        session.actor(),
    ) else {
        return refusal(tr("admin-this-machine-has-no-software-warning-you-can-confirm").into());
    };
    match confirm(
        &state.store,
        machine.id.clone(),
        check.revision,
        form.version,
        form.first_seen,
        actor.clone(),
    )
    .await
    {
        Ok(()) => Redirect::to(&format::machine_href(&id)).into_response(),
        Err(error) => refusal(error.to_string()),
    }
}

/// Applies a confirmation for the exact warning and appends the operator audit.
pub(in crate::admin) async fn confirm(
    store: &Handle,
    machine: Identifier,
    revision: Digest,
    version: Identifier,
    first_seen: Timestamp,
    actor: Identifier,
) -> Result<(), Error> {
    let audit = Audit {
        actor,
        action: Identifier::new(CONFIRMED_ACTION)?,
        targets: vec![machine.clone(), version.clone()],
        time: Timestamp::now().as_second(),
        reason: Reason::new("Settings checked for this version")?,
    };
    store
        .request::<_, CommandError>(crate::deadline()?, move |store| {
            Ok(store.confirm_software_warning(&machine, revision, &version, first_seen, &audit)?)
        })
        .await?;
    Ok(())
}

/// Reads warnings for the explicitly active checks in a single store request.
pub(in crate::admin) async fn warnings(
    store: &Handle,
    until: std::time::Instant,
    checks: Vec<(Identifier, ExpectedVersions)>,
) -> Result<Vec<(Identifier, String)>, Error> {
    if checks.is_empty() {
        return Ok(Vec::new());
    }
    Ok(store
        .read::<_, CommandError>(until, move |store| {
            let mut warnings = Vec::new();
            for (machine, check) in checks {
                if let Some(warning) = store.software_warning(&machine, check.revision)? {
                    let text =
                        crate::machine::software_version::message(&machine, &check, &warning);
                    warnings.push((machine, text));
                }
            }
            Ok(warnings)
        })
        .await?)
}
