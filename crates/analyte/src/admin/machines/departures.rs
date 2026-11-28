//! Serves how one stored message was read (GET /receipts/{id}/departures): the reading, the accepted differences from the standard (departures) switched on and used for it, and each result part's status as sent and as shown.
//!
//! Switched on is not the same as used: a machine's settings switch a
//! departure on, and each reading records which ones it used for those bytes.
//! The page shows both from the stored reading, never from today's settings.
use super::page::{Applied, Departures};
use crate::admin::error::CommandError;
use crate::admin::server::Context;
use crate::admin::server::sessions::Session;
use crate::admin::view::parts::Notice;
use crate::admin::view::report::{Button, Crumb, Head, Problem, Section, read_within, respond};
use crate::admin::view::report::{Fact, Value};
use crate::admin::view::{Tab, Tone, format, frame::Frame};
use crate::deadline;
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{DepartureEvidence, DepartureMeaning, ReceiptId, ReceiptMetadata};
use analyte_store::{Handle, Interpretation, OperatorError, Reading};
use axum::{
    Extension,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Response,
};
use jiff::Timestamp;
use serde::Deserialize;
use std::sync::Arc;

/// Which reading of the message to show; the first one when none is asked for.
#[derive(Deserialize)]
pub(in crate::admin) struct Version {
    #[serde(default = "first")]
    version: i64,
}

const fn first() -> i64 {
    1
}

/// What the page reads in one store request.
struct Read {
    interpretation: Interpretation,
    /// The message's metadata; none once data keeping removed it.
    metadata: Option<ReceiptMetadata>,
    /// A later reading exists.
    next: bool,
}

pub(in crate::admin) async fn receipt(
    State(state): State<Arc<Context>>,
    Path(id): Path<ReceiptId>,
    Query(version): Query<Version>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let session = session.as_ref().map(|Extension(session)| session.as_ref());
    let version = version.version;
    if version < 1 {
        return Problem::ReadingNumber.page(&state, session, Section::Machines(None));
    }
    let now = Timestamp::now();
    match read_within(read(&state.store, id, version)).await {
        Ok(Some(read)) => {
            let machine = read
                .metadata
                .as_ref()
                .map(|metadata| metadata.machine.as_str().to_owned());
            let html = askama::Template::render(&page(&state, session, id, version, read, now));
            respond(
                &state,
                session,
                Section::Machines(machine.as_deref()),
                StatusCode::OK,
                html,
            )
        }
        Ok(None) => Problem::ReadingNotFound.page(&state, session, Section::Machines(None)),
        Err(problem) => problem.page(&state, session, Section::Machines(None)),
    }
}

async fn read(
    store: &Handle,
    id: ReceiptId,
    version: i64,
) -> Result<Option<Read>, crate::admin::Error> {
    Ok(store
        .read::<_, CommandError>(deadline()?, move |store| {
            let Some(interpretation) = store.interpretation(id, version)? else {
                return Ok(None);
            };
            let metadata = match store.receipt_metadata(id) {
                Ok(metadata) => metadata,
                Err(OperatorError::Purged) => None,
                Err(error) => return Err(error.into()),
            };
            let next = match version.checked_add(1) {
                Some(next) => store.interpretation(id, next)?.is_some(),
                None => false,
            };
            Ok(Some(Read {
                interpretation,
                metadata,
                next,
            }))
        })
        .await?)
}

fn page(
    state: &Context,
    session: Option<&Session>,
    id: ReceiptId,
    version: i64,
    read: Read,
    now: Timestamp,
) -> Departures {
    let Read {
        interpretation,
        metadata,
        next,
    } = read;
    let title = format::how_read();
    let mut crumbs = vec![Crumb::link(Tab::Machines.label(), Tab::Machines.href())];
    crumbs.extend(metadata.as_ref().map(|metadata| {
        Crumb::link(
            metadata.machine.as_str(),
            format::machine_href(metadata.machine.as_str()),
        )
    }));
    let digest = analyte_contract::content_digest(&interpretation.config);
    let Outcome {
        notices,
        stored,
        statuses,
    } = outcome(&interpretation);
    let links = readings(id, version, next);
    let id = uuid::Uuid::from(id);
    Departures {
        frame: Frame::new(state, Tab::Machines, title, None, session, now),
        head: Head {
            crumbs,
            title: title.into(),
            status: None,
            lede: metadata.as_ref().map(|metadata| {
                format::arrived(metadata.machine.as_str(), metadata.received_at, now).then(
                    format::Line::text(tr_args(
                        "admin-reading",
                        [("version", (version).to_string().into())],
                    )),
                )
            }),
        },
        notices,
        facts: reading_facts(&interpretation, version, &digest),
        enabled: interpretation.departures.as_ref().map(enabled),
        applied: interpretation.departures.as_ref().map(applied),
        statuses,
        links,
        support: [
            tr_args("admin-message-2", [("id", (id).to_string().into())]),
            tr_args(
                "admin-reading-2",
                [("version", (version).to_string().into())],
            ),
            tr_args(
                "admin-read-by",
                [("driver", (interpretation.driver).to_string().into())],
            ),
            tr_args(
                "admin-settings-version",
                [("digest", (format::digest_hex(&digest)).to_string().into())],
            ),
        ]
        .into_iter()
        .chain(stored)
        .collect(),
    }
}

fn reading_facts(interpretation: &Interpretation, version: i64, digest: &[u8; 32]) -> Vec<Fact> {
    vec![
        Fact {
            term: tr("admin-reading-3"),
            value: Value::Text(version.to_string()),
        },
        Fact {
            term: tr("admin-read-by-2"),
            value: Value::Text(format::driver(&interpretation.driver)),
        },
        Fact {
            term: tr("admin-settings-label"),
            value: Value::Text(interpretation.config_version.as_str().to_owned()),
        },
        Fact {
            term: tr("admin-settings-version-2"),
            value: Value::Code {
                shown: format::digest_short(digest),
                exact: format::digest_hex(digest),
            },
        },
    ]
}

/// Prints one stored reading and the same protocol evidence shown on its page.
///
/// # Errors
/// Reports missing readings, store failures and output errors.
pub async fn print_reading(
    program: &crate::installation::config::Program,
    id: ReceiptId,
    version: i64,
) -> Result<(), crate::admin::Error> {
    use crate::admin::command::{evidence_line as say, facts};

    let mut store = crate::open_system_store(program).await?;
    let reading = read(&store, id, version).await;
    store.shutdown(deadline()?).await?;
    let Some(Read {
        interpretation,
        metadata,
        next,
    }) = reading?
    else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            tr("admin-interpretation-not-found"),
        )
        .into());
    };
    if let Some(metadata) = metadata {
        say(&format::arrived(
            metadata.machine.as_str(),
            metadata.received_at,
            Timestamp::now(),
        )
        .plain())?;
    }
    let digest = analyte_contract::content_digest(&interpretation.config);
    facts(&reading_facts(&interpretation, version, &digest))?;
    let outcome = outcome(&interpretation);
    for notice in outcome.notices {
        say(&notice.title)?;
        say(&notice.text)?;
    }
    print_departures(interpretation.departures.as_ref())?;
    if let Some(statuses) = outcome.statuses {
        say(tr("admin-result-statuses"))?;
        if statuses.is_empty() {
            say(tr("admin-this-reading-produced-no-results"))?;
        }
        for (sent, shown) in statuses {
            let sent = if sent.is_empty() {
                tr("admin-none-sent")
            } else {
                &sent
            };
            say(&format!("{sent} → {shown}"))?;
        }
    }
    for (offset, label) in [
        (-1, tr("admin-earlier-reading")),
        (1, tr("admin-next-reading")),
    ] {
        if let Some(other) = version
            .checked_add(offset)
            .filter(|&other| other > 0 && (offset < 0 || next))
        {
            say(&format!("{label}: --version {other}"))?;
        }
    }
    Ok(())
}

fn print_departures(evidence: Option<&DepartureEvidence>) -> Result<(), crate::admin::Error> {
    use crate::admin::command::{evidence_line as say, facts};

    say(tr("admin-differences-switched-on-for-this-machine"))?;
    if let Some(evidence) = evidence {
        let declarations = enabled(evidence);
        if declarations.is_empty() {
            say(tr("admin-none-were-switched-on"))?;
        }
        for declaration in declarations {
            say(&declaration)?;
        }
        say(tr("admin-differences-used-for-this-message"))?;
        for departure in applied(evidence) {
            say(&departure.rule)?;
            if let Some(note) = departure.note {
                say(&note.title)?;
                say(&note.text)?;
            }
            facts(&departure.facts)?;
            for detail in departure.declaration {
                say(&detail)?;
            }
        }
    } else {
        say(tr(
            "admin-not-recorded-by-the-version-that-read-this-message",
        ))?;
    }
    Ok(())
}

/// What a reading says beside its facts.
struct Outcome {
    /// An incomplete record of differences, or a reading that failed.
    notices: Vec<Notice>,
    /// Their reasons exactly as stored, for support.
    stored: Vec<String>,
    /// Each result part's status as sent and as shown, when it was read.
    statuses: Option<Vec<(String, String)>>,
}

/// What `interpretation` says beside its facts.
fn outcome(interpretation: &Interpretation) -> Outcome {
    let mut notices = Vec::new();
    let mut stored = Vec::new();
    if let Some(reason) = interpretation
        .departures
        .as_ref()
        .and_then(|evidence| evidence.incomplete.as_ref())
    {
        notices.push(Notice {
            tone: Tone::Problem,
            title: tr("admin-not-sent-to-the-lab-app-the-record-of").into(),
            text: format::reason_words(reason.as_str())
                .unwrap_or_else(|| reason.as_str().to_owned()),
        });
        stored.push(tr_args(
            "admin-incomplete-record-reason-as-stored",
            [("reason", (reason.as_str()).to_string().into())],
        ));
    }
    let statuses = match &interpretation.outcome {
        Reading::Results(results) => Some(
            results
                .iter()
                .flat_map(|result| result.parts.as_slice())
                .map(|part| {
                    (
                        part.source_status.as_str().to_owned(),
                        part.status.to_string(),
                    )
                })
                .collect(),
        ),
        Reading::Failed(reason) => {
            notices.push(Notice {
                tone: Tone::Problem,
                title: tr("admin-this-message-could-not-be-read").into(),
                text: format::reason_words(reason.as_str())
                    .unwrap_or_else(|| reason.as_str().to_owned()),
            });
            stored.push(tr_args(
                "admin-reason-as-stored",
                [("reason", (reason.as_str()).to_string().into())],
            ));
            None
        }
    };
    Outcome {
        notices,
        stored,
        statuses,
    }
}

/// The links to the earlier and the next reading, each only when it exists.
fn readings(id: ReceiptId, version: i64, next: bool) -> Vec<Button> {
    let id = uuid::Uuid::from(id);
    let href = |version: i64| format!("/receipts/{id}/departures?version={version}");
    let mut links = Vec::new();
    if let Some(earlier) = version.checked_sub(1).filter(|&earlier| earlier >= 1) {
        links.push(Button {
            href: href(earlier),
            label: tr("admin-earlier-reading"),
            class: "btn--outline btn--sm",
        });
    }
    if next && let Some(later) = version.checked_add(1) {
        links.push(Button {
            href: href(later),
            label: tr("admin-next-reading"),
            class: "btn--outline btn--sm",
        });
    }
    links
}

/// Each departure switched on for the reading, as its declaration.
fn enabled(evidence: &DepartureEvidence) -> Vec<String> {
    evidence
        .enabled
        .as_slice()
        .iter()
        .map(|declaration| declaration.as_str().to_owned())
        .collect()
}

/// Each departure used for the message: what was received, how it was read,
/// where, and what that means for the result.
fn applied(evidence: &DepartureEvidence) -> Vec<Applied> {
    evidence
        .applied
        .as_slice()
        .iter()
        .map(|applied| Applied {
            rule: applied.rule.as_str().to_owned(),
            note: note(applied.meaning),
            facts: vec![
                Fact {
                    term: tr("admin-as-received"),
                    value: Value::Text(applied.source.as_str().to_owned()),
                },
                Fact {
                    term: tr("admin-read-as"),
                    value: Value::Text(applied.meaning.to_string()),
                },
                Fact {
                    term: tr("admin-standard"),
                    value: Value::Text(applied.standard.as_str().to_owned()),
                },
                Fact {
                    term: tr("admin-where-in-the-message"),
                    value: Value::Code {
                        shown: tr_args(
                            "admin-record-field",
                            [
                                ("record", (applied.record).to_string().into()),
                                ("field", (applied.field).to_string().into()),
                            ],
                        ),
                        exact: tr_args(
                            "admin-coordinates-spans",
                            [
                                (
                                    "coordinates",
                                    (applied.coordinates.as_str()).to_string().into(),
                                ),
                                ("spans", (applied.spans).to_string().into()),
                            ],
                        ),
                    },
                },
            ],
            declaration: vec![applied.declaration.as_str().to_owned()],
        })
        .collect()
}

/// What a departure means for the result, when it needs saying.
fn note(meaning: DepartureMeaning) -> Option<Notice> {
    match meaning {
        DepartureMeaning::FinalReportFromDocumentation
        | DepartureMeaning::FinalObservationFromDocumentation => Some(Notice {
            tone: Tone::Attention,
            title: tr("admin-marked-final-because-the-manual-says-so-not-because").into(),
            text: tr("admin-it-waits-on-the-needs-review-page-instead-of").into(),
        }),
        DepartureMeaning::ProductionFromDocumentation => Some(Notice {
            tone: Tone::Attention,
            title: tr("admin-production-mode-supplied-by-the-machine-definition").into(),
            text: tr("admin-the-received-astm-header-had-an-empty-processing-id").into(),
        }),
        DepartureMeaning::ControlCharacterKept
        | DepartureMeaning::CharsetFromDefinition
        | DepartureMeaning::ZoneFromSite => Some(Notice {
            tone: Tone::Good,
            title: tr("admin-accepted-on-purpose-values-are-kept-exactly-as-received").into(),
            text: String::new(),
        }),
        DepartureMeaning::PackedRecords | DepartureMeaning::WireCompatibility => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;
    use analyte_model::{AppliedDeparture, EvidenceList, Identifier, SourceText};

    /// The departures used for a message on their own, as the page draws them.
    #[derive(askama::Template)]
    #[template(
        source = "{% import \"components/display.html\" as display %}{% call display::departures_used(applied) %}{% endcall %}",
        ext = "html"
    )]
    struct Used {
        applied: Option<Vec<Applied>>,
    }

    fn used(evidence: &DepartureEvidence) -> Result<String, askama::Error> {
        askama::Template::render(&Used {
            applied: Some(applied(evidence)),
        })
    }

    // ADR 0015
    #[test]
    fn shows_empty_and_documented_final_without_injection() -> Result<(), Error> {
        let html = used(&DepartureEvidence::default())?;
        assert!(html.contains("None were used."), "{html}");
        assert!(!html.contains("Marked final because the manual says so"));
        let application = AppliedDeparture {
            rule: Identifier::new("hl7_absent_obx11_means_final")?,
            declaration: SourceText::new("scope = '<script>bad</script>'\nlevel = 'documented'")?,
            standard: Identifier::new("HL7 §7.4.2.11")?,
            record: 3,
            field: 11,
            source: SourceText::new("absent; source unchanged")?,
            meaning: DepartureMeaning::FinalObservationFromDocumentation,
            coordinates: Identifier::new("syntax_bytes")?,
            spans: EvidenceList::default(),
        };
        let ledger = DepartureEvidence {
            enabled: EvidenceList::default(),
            incomplete: None,
            applied: EvidenceList::new(vec![application])?,
        };
        let html = used(&ledger)?;
        assert!(
            html.contains("Marked final because the manual says so"),
            "{html}"
        );
        assert!(html.contains("not because the machine sent a final status"));
        assert!(
            html.contains("&#60;script&#62;bad&#60;/script&#62;"),
            "{html}"
        );
        assert!(!html.contains("<script>"));
        Ok(())
    }

    // Deliberate tolerances are listed with their note for operators.
    // CLSI LIS02-A2 §5.1
    #[test]
    fn shows_tolerance_note() -> Result<(), Error> {
        let note = AppliedDeparture {
            rule: Identifier::new("astm_control_character_in_text")?,
            declaration: SourceText::new("always on: deliberate tolerance")?,
            standard: Identifier::new("LIS02-A2 §5.1")?,
            record: 5,
            field: 4,
            source: SourceText::new("value kept byte for byte")?,
            meaning: DepartureMeaning::ControlCharacterKept,
            coordinates: Identifier::new("syntax_bytes")?,
            spans: EvidenceList::default(),
        };
        let ledger = DepartureEvidence {
            enabled: EvidenceList::default(),
            incomplete: None,
            applied: EvidenceList::new(vec![note])?,
        };
        let html = used(&ledger)?;
        assert!(
            html.contains("Accepted on purpose: values are kept exactly as received"),
            "{html}"
        );
        assert!(html.contains("astm_control_character_in_text"));
        assert!(html.contains("ControlCharacterKept"));
        assert!(!html.contains("Marked final because the manual says so"));
        Ok(())
    }
}
