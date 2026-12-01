//! Groups replacement results and coordinates result mapping.
use crate::FieldSyntax;
use crate::MappedResult;
use crate::RecordSettings;
use crate::astm::results as astm_results;
use crate::inbound::source::Source;
use crate::inbound::{identity, result, value};
use crate::{Error, Input, Output, Position, Problem, finding, identifier, list, text};
use analyte_config::AstmResultLayout;
use analyte_model::{
    Decimal, Dilution, DilutionApplied, EvidenceList, IdentityStatus, NamespacedId,
    NonEmptyEvidenceList, ObservationIdentity, ProcessingMode, Reason, ResultContent,
    ResultDetails, ResultIdentity, ResultPart, ResultStatus, ResultValue, SampleIdentity,
};

pub(crate) fn processing(
    source: &Source<'_>,
    output: &mut Output,
    absent_astm_processing: bool,
    astm_layout: Option<AstmResultLayout>,
    bm500_results: bool,
) -> Result<ProcessingMode, Error> {
    let (field, mode, retain_unknown) = match source.syntax {
        // LIS02 section 6.12: H-12 is one whole code, so a composite or
        // repeated label never counts as its first component.
        FieldSyntax::AstmLis02 => {
            use analyte_astm::ProcessingId;
            let raw = source.raw(0, 12)?.unwrap_or_default();
            let mode = match ProcessingId::from_bytes(raw.as_bytes()) {
                ProcessingId::Production => Some(ProcessingMode::Production),
                ProcessingId::Training => Some(ProcessingMode::Training),
                ProcessingId::Debug => Some(ProcessingMode::Debug),
                ProcessingId::QualityControl => Some(ProcessingMode::QualityControl),
                ProcessingId::Other(_) if raw.is_empty() && absent_astm_processing => {
                    Some(ProcessingMode::Production)
                }
                ProcessingId::Other(_) => None,
            };
            // The measurement-marker layout documents unused H.12 (BioCARE
            // Service Manual V4.2A, Appendix VI §7.1.12). Keep the readings
            // under review without deriving a mode from the empty field.
            let retain_unknown =
                raw.is_empty() && astm_layout == Some(AstmResultLayout::MeasurementMarker);
            (12, mode, retain_unknown)
        }
        FieldSyntax::Hl7V2 => {
            let mode = match source.component(0, 11, 1, 1)?.as_deref() {
                Some("P") => Some(ProcessingMode::Production),
                Some("T") => Some(ProcessingMode::Training),
                Some("D") => Some(ProcessingMode::Debug),
                Some("Q") if bm500_results => Some(ProcessingMode::QualityControl),
                _ => None,
            };
            (11, mode, false)
        }
    };
    if let Some(mode) = mode {
        return Ok(mode);
    }
    finding(
        output,
        source.position(0, field),
        Problem::UnknownProcessing,
    )?;
    if retain_unknown {
        return Ok(ProcessingMode::Unknown);
    }
    // The base record standards require an explicit mode.
    Err(Error::Structure {
        position: source.position(0, field),
        reason: "unknown processing mode",
    })
}

pub(crate) fn message(
    source: &Source<'_>,
    config: &RecordSettings<'_>,
    input: Input<'_>,
    law: Option<&analyte_hl7::law::Results<'_>>,
) -> Result<Output, Error> {
    if source.nodes.len() > config.limits.records() {
        return Err(Error::Limit {
            position: source.position(0, 0),
            resource: "records",
        });
    }
    let mut output = Output::default();
    // Join source occurrences, never clinical identities or buffer addresses.
    let law = law.map(|results| {
        results
            .observations()
            .iter()
            .map(|observation| (observation.segment_index(), observation))
            .collect::<std::collections::BTreeMap<_, _>>()
    });
    let mode = processing(
        source,
        &mut output,
        config.absent_astm_processing,
        config
            .mappings
            .astm_results
            .as_ref()
            .map(|profile| profile.layout),
        config.bm500_results,
    )?;
    map_comments(source, &mut output)?;
    // Group only resolved identities, within the same source order occurrence.
    let mut groups: Vec<(usize, Option<ObservationIdentity>)> = Vec::new();
    for (index, node) in source.nodes.iter().enumerate() {
        if node.name != "R" && node.name != "OBX" {
            continue;
        }
        if config.bm500_results
            && !crate::hl7::bm500::numeric_observation(source, index, &mut output)?
        {
            continue;
        }
        if let Some(mapped) = observation_part(
            source,
            index,
            config,
            input,
            law.as_ref(),
            &mut output,
            mode,
        )? {
            append_result(
                &mut output,
                &mut groups,
                input,
                mode,
                mapped,
                config.bm500_results,
            )?;
        }
    }
    if output.results.is_empty() && output.uncoded.is_empty() && law.is_none() {
        finding(&mut output, source.position(0, 0), Problem::NoObservations)?;
    }
    Ok(output)
}

fn observation_part(
    source: &Source<'_>,
    index: usize,
    config: &RecordSettings<'_>,
    input: Input<'_>,
    law: Option<&std::collections::BTreeMap<usize, &analyte_hl7::law::Observation<'_>>>,
    output: &mut Output,
    mode: ProcessingMode,
) -> Result<Option<MappedPart>, Error> {
    crate::reserve_evidence(output, source, index)?;
    let position = source.position(index, 0);
    let finding_start = output.findings.len();
    let layout = config
        .mappings
        .astm_results
        .as_ref()
        .map(|profile| profile.layout);
    let order = order_owner(source, index)?;
    let mut details = ResultDetails::default();
    let structured = layout.filter(|layout| astm_results::is_structured(*layout));
    let bm500_control = config.bm500_results && mode == ProcessingMode::QualityControl;
    let mut sample = if bm500_control {
        None
    } else if let Some(layout) = structured {
        if astm_results::specimen(source, order, layout, &mut details, output)? {
            identity::sample(source, index, config, output)?
        } else {
            None
        }
    } else {
        identity::sample(source, index, config, output)?
    };
    let readings = if config.categorized_patient {
        crate::hl7::categorized::patient_values(source, index, output)?
    } else {
        None
    };
    let Some((test, values, dilution)) = observation_values(
        source,
        index,
        config,
        layout,
        readings.as_ref(),
        &mut details,
        output,
    )?
    else {
        return Ok(None);
    };
    let observation = if bm500_control {
        None
    } else if config.categorized_patient && config.mappings.identity.evidence.is_none() {
        finding(
            output,
            position,
            Problem::MissingIdentity {
                setting: crate::IdentitySetting::Run,
            },
        )?;
        None
    } else {
        identity::observation(
            source,
            index,
            config,
            test.clone(),
            sample.as_ref(),
            output,
            law,
        )?
    };
    let mut part = result::part(source, index, config, input, test, values, output)?;
    let policy = &config.mappings.identity;
    let correction = !config.categorized_patient && apply_status_policy(&mut part, policy);
    part.dilution = dilution;
    if let Some(layout) = layout {
        astm_results::enrich(
            source,
            index,
            order,
            layout,
            &mut part,
            &mut details,
            output,
        )?;
        part.details = Some(details);
    }
    // A documented recipe describes one measurement per observation record.
    // Compare two claims to the same key in the store, including in one upload.
    let order = if policy.evidence.is_some() {
        index
    } else {
        order
    };
    if config.categorized_patient {
        crate::hl7::categorized::patient_part(source, index, &mut part, sample.as_mut(), output)?;
    }
    Ok(Some(MappedPart {
        order,
        observation,
        sample,
        part,
        correction,
        position,
        finding_start,
    }))
}

fn order_owner(source: &Source<'_>, index: usize) -> Result<usize, Error> {
    Ok(source
        .ancestors(index)?
        .into_iter()
        .rfind(|ancestor| {
            source
                .nodes
                .get(*ancestor)
                .is_some_and(|node| matches!(node.name.as_str(), "O" | "OBR" | "SPM"))
        })
        .unwrap_or(index))
}

type ObservationValues = (NamespacedId, EvidenceList<ResultValue>, Option<Dilution>);

fn observation_values(
    source: &Source<'_>,
    index: usize,
    config: &RecordSettings<'_>,
    layout: Option<AstmResultLayout>,
    readings: Option<&EvidenceList<ResultValue>>,
    details: &mut ResultDetails,
    output: &mut Output,
) -> Result<Option<ObservationValues>, Error> {
    let astm = source.syntax == FieldSyntax::AstmLis02;
    let value_field = if astm { 4 } else { 5 };
    let codes = map_codes(source, index, config, output)?;
    let test = codes
        .as_ref()
        .map(|codes| map_test(source, index, config, codes))
        .transpose()?
        .flatten();
    let expected = if config.bm500_results {
        analyte_config::ValueKind::Numeric
    } else {
        test.as_ref()
            .map_or(analyte_config::ValueKind::Either, |test| {
                crate::value_kind(config.mappings, test)
            })
    };
    let values = if let Some(readings) = readings {
        readings.clone()
    } else if let Some(layout) = layout.filter(|layout| astm_results::is_structured(*layout)) {
        astm_results::structured_values(source, index, layout, expected, details, output)?
    } else if layout == Some(AstmResultLayout::MeasurementMarker) {
        astm_results::measurement_values(source, index, output)?
    } else {
        value::values(source, index, value_field, output)?
    };
    let Some(codes) = codes else {
        output.uncoded.push(crate::UncodedObservation {
            position: source.position(index, 3),
            values,
        });
        return Ok(None);
    };
    let Some(test) = test else {
        output.missing_test(source.position(index, 3), values)?;
        return Ok(None);
    };
    if !layout.is_some_and(astm_results::is_structured) {
        value::check_kind(
            &values,
            expected,
            source.position(index, value_field),
            output,
        )?;
    }
    Ok(Some((test, values, codes.dilution)))
}

fn apply_status_policy(part: &mut ResultPart, policy: &analyte_config::IdentityEvidence) -> bool {
    let status_text = part.source_status.as_str();
    let correction = policy
        .correction_status_codes
        .iter()
        .any(|code| code.as_str() == status_text);
    if policy
        .rerun_status_codes
        .iter()
        .any(|code| code.as_str() == status_text)
    {
        // A rerun describes how the measurement was produced, with no release claim.
        part.status = ResultStatus::Unknown;
    } else if correction && policy.evidence.is_some() {
        part.status = ResultStatus::Corrected;
    }
    correction
}

fn nonempty(
    parts: Vec<ResultPart>,
    position: Position,
) -> Result<NonEmptyEvidenceList<ResultPart>, Error> {
    NonEmptyEvidenceList::new(list(parts, position)?).map_err(|_| Error::Structure {
        position,
        reason: "replacement unit has no parts",
    })
}

fn map_comments(source: &Source<'_>, output: &mut Output) -> Result<(), Error> {
    for (index, node) in source.nodes.iter().enumerate() {
        if node.name == "C" || node.name == "NTE" {
            crate::reserve_evidence(output, source, index)?;
            let position = source.position(index, if node.name == "C" { 4 } else { 3 });
            let parent = node.parent.ok_or(Error::Structure {
                position,
                reason: "note has no parent",
            })?;
            let original = source.raw(index, position.field)?.unwrap_or_default();
            let problem = if node.name == "NTE"
                && original.contains(char::from(source.component_separator))
            {
                Some(Problem::UnsupportedFormatting)
            } else {
                source.text_problem(&original)
            };
            if let Some(problem) = problem {
                finding(output, position, problem)?;
            }
            output.comments.push(crate::SourceComment {
                position,
                parent_path: result::source_path(source, parent)?,
                text: text(&original, position)?,
            });
        }
    }
    Ok(())
}

struct Codes {
    code: Option<String>,
    system: Option<String>,
    dilution: Option<Dilution>,
}

// LIS02 section 5.6.1: R.3 holds the test ID; the definition names which
// component carries the machine's code. HL7 OBX-3 carries the code in CE.1
// and the coding system the machine names in CE.3.
fn map_codes(
    source: &Source<'_>,
    index: usize,
    config: &RecordSettings<'_>,
    output: &mut Output,
) -> Result<Option<Codes>, Error> {
    let Some(component) = config.mappings.test_component else {
        return Ok(Some(Codes {
            code: source.present(source.component(index, 3, 1, 1)?),
            system: source.present(source.component(index, 3, 1, 3)?),
            dilution: None,
        }));
    };
    let component = usize::from(component.number());
    if config
        .mappings
        .astm_results
        .as_ref()
        .is_some_and(|profile| astm_results::uses_slash(profile.layout))
    {
        return Ok(Some(Codes {
            code: astm_results::slash_code(source, index, output)?,
            system: None,
            dilution: None,
        }));
    }
    let Some(parts) = &config.mappings.component_parts else {
        return Ok(Some(Codes {
            code: source.present(source.component(index, 3, 1, component)?),
            system: None,
            dilution: None,
        }));
    };
    let original = source
        .component(index, 3, 1, component)?
        .unwrap_or_default();
    // The message may declare non-default delimiters: never split one as data.
    let header = source.nodes.first().and_then(|n| match n.record {
        crate::inbound::source::Record::Astm(r) => Some(r.raw()),
        crate::inbound::source::Record::Hl7(_) => None,
    });
    let collision = header
        .and_then(|h| h.get(1..5))
        .is_some_and(|h| h.contains(&(parts.separator as u8)))
        && parts.separator.is_ascii();
    let split: Vec<_> = original.split(parts.separator).collect();
    if collision || split.len() != usize::from(parts.count) {
        finding(output, source.position(index, 3), Problem::ComponentParts)?;
        return Ok(None);
    }
    let code = split
        .get(usize::from(parts.code.saturating_sub(1)))
        .map(|s| (*s).to_owned())
        .filter(|s| !s.is_empty());
    let mut dilution = None;
    if let Some(part) = parts
        .dilution
        .and_then(|i| split.get(usize::from(i.saturating_sub(1))))
    {
        let mut applied = DilutionApplied::Unknown;
        if let Some(setting) = &parts.applied {
            let reported = source.selected(index, &setting.field)?;
            if reported.as_deref() == Some(setting.yes.as_str()) {
                applied = DilutionApplied::Yes;
            }
            if reported.as_deref() == Some(setting.no.as_str()) {
                applied = DilutionApplied::No;
            }
        }
        dilution = Some(Dilution {
            original: Some(text(part, source.position(index, 3))?),
            factor: Decimal::new(part).ok(),
            applied,
        });
    }
    Ok(Some(Codes {
        code,
        system: None,
        dilution,
    }))
}

struct MappedPart {
    order: usize,
    observation: Option<ObservationIdentity>,
    sample: Option<SampleIdentity>,
    part: ResultPart,
    correction: bool,
    position: Position,
    finding_start: usize,
}

fn append_result(
    output: &mut Output,
    groups: &mut Vec<(usize, Option<ObservationIdentity>)>,
    input: Input<'_>,
    mode: ProcessingMode,
    mapped: MappedPart,
    bm500_results: bool,
) -> Result<(), Error> {
    let MappedPart {
        order,
        observation,
        sample,
        part,
        correction,
        position,
        finding_start,
    } = mapped;
    let existing = observation.as_ref().and_then(|key| {
        groups
            .iter()
            .position(|(owner, other)| *owner == order && Some(key) == other.as_ref())
    });
    if let Some(group_index) = existing {
        let result = output
            .results
            .get_mut(group_index)
            .ok_or(Error::Structure {
                position,
                reason: "replacement group missing",
            })?;
        if result.content.sample != sample {
            return Err(Error::Structure {
                position,
                reason: "same replacement identity reports different sample identities",
            });
        }
        let mut parts = result.content.parts.as_slice().to_vec();
        parts.push(part);
        if parts.len() > 256 {
            return Err(Error::Limit {
                position,
                resource: "replacement parts",
            });
        }
        let mut corrections = result.corrections.as_slice().to_vec();
        corrections.resize(parts.len(), correction);
        result.content.parts = nonempty(parts, position)?;
        result.corrections = list(corrections, position)?;
    } else {
        let identity = match observation.clone() {
            Some(observation) => IdentityStatus::Resolved(ResultIdentity {
                observation,
                revision: input.revision,
            }),
            None if bm500_results && mode == ProcessingMode::QualityControl => {
                IdentityStatus::Unresolved(
                    Reason::new("QC upload does not establish a measurement identity")
                        .map_err(|source| Error::Text { position, source })?,
                )
            }
            None => unresolved_identity(output, finding_start, position)?,
        };
        // Keep group slots aligned with result slots, including unresolved units.
        groups.push((order, observation));
        let corrections = list(vec![correction], position)?;
        output.results.push(MappedResult {
            content: ResultContent {
                receipt: input.receipt,
                sample,
                processing: mode,
                identity,
                parts: nonempty(vec![part], position)?,
            },
            corrections,
        });
    }
    Ok(())
}

fn unresolved_identity(
    output: &Output,
    finding_start: usize,
    position: Position,
) -> Result<IdentityStatus, Error> {
    // Identity mapping returns nothing only after a MissingIdentity finding.
    let reason = output
        .findings
        .iter()
        .skip(finding_start)
        .rev()
        .find_map(|f| match f.problem {
            Problem::MissingIdentity { setting } => Some(crate::Unidentified::Missing {
                setting,
                position: f.position,
            }),
            Problem::ValueKindMismatch { .. }
            | Problem::ComponentParts
            | Problem::MissingSample
            | Problem::MissingTest
            | Problem::UnsupportedValue
            | Problem::UnsupportedFormatting
            | Problem::UnsupportedEscape
            | Problem::UnknownProcessing
            | Problem::ConflictingClassification
            | Problem::InvalidTime
            | Problem::NoObservations
            | Problem::UnsupportedLawStatusOnly
            | Problem::UnqualifiedHl7Report
            | Problem::DepartureConflict
            | Problem::DerivedStatusContract
            | Problem::PreliminaryAstmReport
            | Problem::IncompleteAstmReport => None,
        })
        .ok_or(Error::Structure {
            position,
            reason: "unresolved identity has no missing-identity finding",
        })?;
    Ok(IdentityStatus::Unresolved(
        Reason::new(&reason.to_string()).map_err(|source| Error::Text { position, source })?,
    ))
}

// The code passes through exactly as sent (ADR 0029). Its namespace is the
// coding system the message names, else the machine's declared test_system.
fn map_test(
    source: &Source<'_>,
    index: usize,
    config: &RecordSettings<'_>,
    codes: &Codes,
) -> Result<Option<NamespacedId>, Error> {
    let machine = config.mappings;
    let position = source.position(index, 3);
    let Some(code) = codes.code.as_deref() else {
        return Ok(None);
    };
    let test = NamespacedId {
        value: identifier(code, position)?,
        namespace: match codes.system.as_deref() {
            Some(system) => identifier(system, position)?,
            None => machine.test_system.clone(),
        },
    };
    Ok(Some(test))
}
