//! Records enabled declarations and wire applications even when syntax or mapping is parked.
#[cfg(test)]
mod tests;
use crate::installation::config::Machine;
use crate::intake::{Mapping, ParkReason};
use EvidenceError as Error;
use analyte_config::MachineDeparture;
use analyte_model::{
    AppliedDeparture, DepartureEvidence, DepartureMeaning, DepartureSpan, EvidenceList, Identifier,
    SourceText,
};

/// Source note stored when a declared wire compatibility is exercised.
const WIRE_COMPATIBILITY_SOURCE: &str =
    "Declared wire compatibility exercised; original bytes and semantic values retained";

pub(crate) fn for_receipt(
    machine: &Machine,
    receipt: &analyte_store::Receipt,
    wire: Option<&analyte_hl7::WireCompatibility>,
    mapping: Mapping,
) -> Result<(Mapping, DepartureEvidence), Error> {
    let applied = mapping
        .output()
        .map_or(&[][..], |output| output.applied_departures.as_slice());
    let mut evidence = collect(machine, &receipt.raw, applied)?;
    let preserved = mapping.output().is_some_and(|output| {
        output
            .findings
            .iter()
            .any(|f| f.problem == analyte_mapping::Problem::UnsupportedEscape)
    });
    let mut entries = evidence.applied.as_slice().to_vec();
    if let Err(error) = compatibility(machine, &receipt.raw, wire, preserved, &mut entries)
        .and_then(|()| tolerances(machine, &receipt.raw, wire, &mut entries))
    {
        evidence.incomplete = Some(analyte_model::Reason::new(&format!(
            "departure-evidence failure: {error}"
        ))?);
    }
    evidence.applied = EvidenceList::new(entries)?;
    let mapping = if let Some(reason) = &evidence.incomplete
        && mapping.output().is_some()
    {
        Mapping::Parked(ParkReason::IncompleteDepartures(reason.clone()))
    } else {
        mapping
    };
    Ok((mapping, evidence))
}

pub(crate) fn collect(
    machine: &Machine,
    raw: &[u8],
    applied: &[AppliedDeparture],
) -> Result<DepartureEvidence, Error> {
    match try_collect(machine, raw, applied) {
        Ok(evidence) => Ok(evidence),
        Err(error) => Ok(DepartureEvidence {
            enabled: EvidenceList::new(
                machine
                    .snapshot
                    .effective()
                    .machine()
                    .deviations
                    .iter()
                    .map(MachineDeparture::evidence_snapshot)
                    .collect::<Result<Vec<_>, _>>()?,
            )?,
            applied: EvidenceList::new(applied.to_vec())?,
            incomplete: Some(analyte_model::Reason::new(&format!(
                "departure-evidence failure: {error}"
            ))?),
        }),
    }
}

fn try_collect(
    machine: &Machine,
    raw: &[u8],
    applied: &[AppliedDeparture],
) -> Result<DepartureEvidence, Error> {
    let declarations = &machine.snapshot.effective().machine().deviations;
    let enabled = declarations
        .iter()
        .map(MachineDeparture::evidence_snapshot)
        .collect::<Result<Vec<_>, _>>()?;
    let mut entries = applied.to_vec();
    if let Some(settings) = machine.snapshot.effective().stack().astm_link()
        && let Some(declaration) = declarations
            .iter()
            .find(|d| matches!(d, MachineDeparture::AstmPackedRecordsInFrame(_)))
    {
        packed(raw, settings, declaration, &mut entries)?;
    }
    Ok(DepartureEvidence {
        enabled: EvidenceList::new(enabled)?,
        applied: EvidenceList::new(entries)?,
        incomplete: None,
    })
}

fn packed(
    raw: &[u8],
    settings: &analyte_config::AstmStack,
    declaration: &MachineDeparture,
    entries: &mut Vec<AppliedDeparture>,
) -> Result<(), Error> {
    use analyte_framing::astm::{Decoder, Event, Limit};
    let mut decoder = Decoder::new(
        Limit::new(settings.settings().frame_limit())?,
        crate::machine::astm::settings::checksum_policy(settings),
    );
    let mut record = 1usize;
    let mut spans = Vec::new();
    let mut continued_packing = false;
    for (index, byte) in raw.iter().enumerate() {
        if let Some(Event::Frame(frame)) = decoder.push(*byte) {
            let start = index
                .saturating_add(1)
                .checked_sub(frame.raw().len())
                .ok_or_else(|| Error::AstmEvidenceFrameSpanUnderflow)?;
            let nonstandard = frame.has_packed_records();
            for (fragment, ends_record) in frame.record_fragments() {
                let fragment_start = start
                    .checked_add(fragment.start)
                    .ok_or(Error::AstmRecordSpanOverflow)?;
                let end = start
                    .checked_add(fragment.end)
                    .ok_or(Error::AstmRecordSpanOverflow)?;
                spans.push(
                    DepartureSpan::try_from(fragment_start..end)
                        .map_err(|_| Error::ReversedSpan)?,
                );
                if ends_record {
                    if nonstandard || continued_packing {
                        push(
                            entries,
                            AppliedDeparture {
                                rule: Identifier::new(declaration.tag())?,
                                declaration: declaration.evidence_snapshot()?,
                                standard: Identifier::new("LIS01-A2 §§3.3.2, 6.3.1.1, 8.3.1.1")?,
                                record,
                                field: 0,
                                source: SourceText::new(
                                    "CR-ended records share a verified source frame; no semantic values derived",
                                )?,
                                meaning: DepartureMeaning::PackedRecords,
                                coordinates: Identifier::new("receipt_bytes")?,
                                spans: EvidenceList::new(std::mem::take(&mut spans))?,
                            },
                        )?;
                    } else {
                        spans.clear();
                    }
                    continued_packing = false;
                    record = record
                        .checked_add(1)
                        .ok_or(Error::AstmRecordCountOverflow)?;
                } else {
                    continued_packing |= nonstandard;
                }
            }
        }
    }
    Ok(())
}

fn compatibility(
    machine: &Machine,
    raw: &[u8],
    hl7: Option<&analyte_hl7::WireCompatibility>,
    preserved_escape: bool,
    entries: &mut Vec<AppliedDeparture>,
) -> Result<(), Error> {
    let effective = machine.snapshot.effective();
    for declaration in &effective.machine().deviations {
        let (exercised, standard) = match declaration {
            MachineDeparture::Hl7CrLfTerminators(_) => (
                hl7.as_ref().is_some_and(|v| v.crlf),
                "HL7 §2.4 segment boundaries",
            ),
            MachineDeparture::Hl7LfTerminators(_) => (
                hl7.as_ref().is_some_and(|v| v.lf),
                "HL7 §2.4 segment boundaries",
            ),
            MachineDeparture::Hl7Msh16MessageCategory(_) => (
                hl7.is_some_and(|v| v.msh16_message_category.is_some()),
                "HL7 2.3.1 section 2.24.1.16",
            ),
            MachineDeparture::Hl7Utf8InV231(_) => (
                hl7.as_ref().is_some_and(|v| v.legacy_utf8),
                "HL7 2.3.1 §2.24.1.18",
            ),
            MachineDeparture::Hl7Bm500ResultEnvelope(_) => (
                hl7.is_some_and(|v| v.bm500_control_id_bytes.is_some()),
                "HL7 2.3.1 sections 2.24.1.10, 2.24.1.11 and 2.24.1.18",
            ),
            MachineDeparture::Hl7PreserveUnsupportedEscapes(_) => {
                (preserved_escape, "HL7 §2.7 escape sequences")
            }
            MachineDeparture::AstmLowercaseChecksumHex(_) => {
                (lowercase_checksum(machine, raw)?, "LIS01-A2 §§6.3.3, 8.3")
            }
            MachineDeparture::Hl7CategorizedOruResults(_)
            | MachineDeparture::Hl7CategorizedResultAck(_)
            | MachineDeparture::Hl7RecordDisplayQuery(_)
            | MachineDeparture::Hl7AbsentObr25MeansFinal(_)
            | MachineDeparture::Hl7AbsentObx11MeansFinal(_)
            | MachineDeparture::AstmAbsentH12MeansProduction(_)
            | MachineDeparture::AstmRepeatEnqAfterLostAck(_)
            | MachineDeparture::AstmPackedRecordsInFrame(_)
            | MachineDeparture::AstmFrameLimit(_)
            | MachineDeparture::AstmReceiveTimeout(_)
            | MachineDeparture::AstmSendTimeout(_)
            | MachineDeparture::AstmHostContentionPriority(_) => (false, ""),
        };
        if exercised {
            push(
                entries,
                AppliedDeparture {
                    rule: Identifier::new(declaration.tag())?,
                    declaration: declaration.evidence_snapshot()?,
                    standard: Identifier::new(standard)?,
                    record: 0,
                    field: 0,
                    source: SourceText::new(WIRE_COMPATIBILITY_SOURCE)?,
                    meaning: DepartureMeaning::WireCompatibility,
                    coordinates: Identifier::new("receipt_bytes")?,
                    spans: whole_receipt(raw)?,
                },
            )?;
        }
    }
    Ok(())
}

/// Notes the always-on deliberate tolerances seen on the wire; none needs a declaration.
fn tolerances(
    machine: &Machine,
    raw: &[u8],
    hl7: Option<&analyte_hl7::WireCompatibility>,
    entries: &mut Vec<AppliedDeparture>,
) -> Result<(), Error> {
    if let Some(header) = hl7.and_then(|wire| wire.header_time_without_zone.as_deref()) {
        push(entries, site_zone_note(machine, header, raw)?)?;
    }
    if let Some(charset) = hl7.and_then(|wire| wire.charset_from_definition) {
        // The spelling of the machine definition's `syntax.encoding` setting.
        let encoding = match charset {
            analyte_hl7::Charset::Ascii => "ascii",
            analyte_hl7::Charset::Latin1 => "latin1",
            analyte_hl7::Charset::Utf8 => "utf8",
        };
        push(
            entries,
            AppliedDeparture {
                rule: Identifier::new("hl7_charset_from_definition")?,
                declaration: SourceText::new(&format!(
                    "machine definition syntax encoding = \"{encoding}\""
                ))?,
                standard: Identifier::new("HL7 2.5.1 §2.15.9.18 (2.3.1 §2.24.1.18) MSH-18")?,
                record: 1,
                field: 18,
                source: SourceText::new(&format!(
                    "MSH-18 empty; non-ASCII bytes decoded as {encoding} from the machine definition; bytes unchanged"
                ))?,
                meaning: DepartureMeaning::CharsetFromDefinition,
                coordinates: Identifier::new("receipt_bytes")?,
                spans: whole_receipt(raw)?,
            },
        )?;
    }
    Ok(())
}

/// Names the machine's site zone and, when the local time has exactly one, the offset
/// it gives. A zoneless header on a site without a time zone is [`Error::SiteZoneMissing`].
pub(crate) fn site_zone_note(
    machine: &Machine,
    header: &[u8],
    raw: &[u8],
) -> Result<AppliedDeparture, Error> {
    let zone = machine
        .snapshot
        .effective()
        .site()
        .time_zone
        .as_ref()
        .ok_or(Error::SiteZoneMissing)?;
    let original = std::str::from_utf8(header).map_err(|_| Error::HeaderTime)?;
    let local =
        jiff::civil::DateTime::strptime("%Y%m%d%H%M%S", original).map_err(|_| Error::HeaderTime)?;
    let reading = zone.offset_at(local).map_or_else(
        || "a daylight-saving change skips or repeats this local time, so no single offset is derived".to_owned(),
        |offset| format!("offset {offset}"),
    );
    Ok(AppliedDeparture {
        rule: Identifier::new(SITE_ZONE_RULE)?,
        declaration: SourceText::new(&format!("site time_zone = \"{}\"", zone.as_str()))?,
        standard: Identifier::new("IHE PaLM TF-2b §C.4 MSH-7")?,
        record: 1,
        field: 7,
        source: SourceText::new(&format!(
            "MSH-7 {original} has no UTC offset; read in the site time zone {}: {reading}; original text kept",
            zone.as_str()
        ))?,
        meaning: DepartureMeaning::ZoneFromSite,
        coordinates: Identifier::new("receipt_bytes")?,
        spans: whole_receipt(raw)?,
    })
}

/// Rule tag of the LAW header-zone tolerance, shared by evidence and audit notes.
const SITE_ZONE_RULE: &str = "law_header_zone_from_site";

/// One span covering the whole receipt, for evidence about the message as a whole.
fn whole_receipt(raw: &[u8]) -> Result<EvidenceList<DepartureSpan>, Error> {
    Ok(EvidenceList::new(vec![
        DepartureSpan::try_from(0..raw.len()).map_err(|_| Error::ReversedSpan)?,
    ])?)
}

fn push(entries: &mut Vec<AppliedDeparture>, entry: AppliedDeparture) -> Result<(), Error> {
    if entries.len() == EvidenceList::<AppliedDeparture>::MAX_ENTRIES {
        return Err(Error::AppliedDepartureEvidenceLimit);
    }
    entries.push(entry);
    Ok(())
}

fn lowercase_checksum(machine: &Machine, raw: &[u8]) -> Result<bool, Error> {
    use analyte_framing::astm::{Decoder, Event, Limit};
    let Some(settings) = machine.snapshot.effective().stack().astm_link() else {
        return Ok(false);
    };
    let mut decoder = Decoder::new(
        Limit::new(settings.settings().frame_limit())?,
        crate::machine::astm::settings::checksum_policy(settings),
    );
    for byte in raw {
        if let Some(Event::Frame(frame)) = decoder.push(*byte)
            && frame.has_lowercase_checksum()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Failures constructing complete departure evidence; original source bytes remain retained.
#[derive(Debug, thiserror::Error)]
pub enum EvidenceError {
    /// Source span coordinates are reversed.
    #[error("departure span end precedes start")]
    ReversedSpan,
    /// A bounded evidence list refused an entry.
    #[error(transparent)]
    List(#[from] analyte_model::ListError),
    /// Evidence cannot be represented within its declared bounds.
    #[error("ASTM evidence frame offset overflow")]
    AstmEvidenceFrameOffsetOverflow,
    /// Evidence cannot be represented within its declared bounds.
    #[error("ASTM evidence frame span underflow")]
    AstmEvidenceFrameSpanUnderflow,
    /// Evidence cannot be represented within its declared bounds.
    #[error("ASTM frame span overflow")]
    AstmFrameSpanOverflow,
    /// Evidence cannot be represented within its declared bounds.
    #[error("ASTM record count overflow")]
    AstmRecordCountOverflow,
    /// Evidence cannot be represented within its declared bounds.
    #[error("ASTM record span overflow")]
    AstmRecordSpanOverflow,
    /// Evidence cannot be represented within its declared bounds.
    #[error("applied departure evidence limit")]
    AppliedDepartureEvidenceLimit,
    /// A zoneless MSH-7 was accepted although the site names no time zone.
    #[error("MSH-7 without offset accepted but the site has no time_zone")]
    SiteZoneMissing,
    /// The accepted zoneless MSH-7 is not a seconds-precision local time.
    #[error("MSH-7 without offset is not a local date and time")]
    HeaderTime,
    /// Preserves the original evidence failure.
    #[error(transparent)]
    Text(#[from] analyte_model::TextError),
    /// Preserves the original evidence failure.
    #[error(transparent)]
    Config(#[from] analyte_config::Error),
    /// Preserves the original evidence failure.
    #[error(transparent)]
    Astm(#[from] analyte_framing::astm::Error),
}
