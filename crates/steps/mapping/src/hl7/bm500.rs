//! Distinguishes BM500 counting results from report metadata and attachments.
use crate::inbound::source::Source;
use crate::{Error, Output, Position, Problem, finding};
use analyte_hl7::{Field, Message, Msh};

/// BM500 LIS protocol §§3.1–3.2 describes this exact sender and message.
pub(super) fn require_result_header(msh: Msh<'_>) -> Result<(), Error> {
    let segment = msh.segment();
    for (field, expected) in [(3, b"BM500".as_slice()), (4, b"Boule"), (18, b"UNICODE")] {
        if segment.field(field).map(Field::raw) != Some(expected) {
            return Err(Error::Structure {
                position: Position { record: 1, field },
                reason: "unexpected field in the BM500 result header",
            });
        }
    }
    if !msh
        .message_type()
        .eq([b"ORU".as_slice(), b"R01".as_slice()])
    {
        return Err(Error::Structure {
            position: Position {
                record: 1,
                field: 9,
            },
            reason: "only BM500 ORU^R01 results are enabled",
        });
    }
    if !matches!(msh.processing_id().map(Field::raw), Some(b"P" | b"Q")) {
        return Err(Error::Structure {
            position: Position {
                record: 1,
                field: 11,
            },
            reason: "BM500 results must identify patient or QC processing",
        });
    }
    Ok(())
}

// §3.2.6 and Appendix II: age, instrument modes and graph bounds can share
// OBX with measurements. Retain the original without publishing those fields
// as assays. Unmapped alarms, attachments, and other data keep the report held.
pub(crate) fn numeric_observation(
    source: &Source<'_>,
    index: usize,
    output: &mut Output,
) -> Result<bool, Error> {
    let kind = source.raw(index, 2)?;
    let code = source.component(index, 3, 1, 1)?;
    let system = source.component(index, 3, 1, 3)?;
    let value = source.raw(index, 5)?;
    let known_metadata = match (kind.as_deref(), system.as_deref(), code.as_deref()) {
        (Some("NM"), Some("LN"), Some("30525-0"))
        | (
            Some("NM"),
            Some("99MRC"),
            Some("12001" | "12002" | "12051" | "12052" | "12101" | "12102"),
        )
        | (
            Some("IS"),
            Some("99MRC"),
            Some("02001" | "02003" | "03001" | "08001" | "08003" | "01002" | "31001"),
        ) => true,
        (Some("IS"), Some("99MRC"), Some("02002" | "08002")) => value.as_deref() == Some("W"),
        _ => false,
    };
    if known_metadata {
        return Ok(false);
    }
    // An empty optional metadata field carries no alarm or measurement.
    if kind.as_deref() != Some("NM") {
        if value.is_some_and(|value| !value.is_empty()) {
            finding(output, source.position(index, 5), Problem::UnsupportedValue)?;
        }
        return Ok(false);
    }
    if !matches!(system.as_deref(), Some("LN" | "99MRC")) {
        finding(output, source.position(index, 3), Problem::UnsupportedValue)?;
        return Ok(false);
    }
    if !matches!(source.raw(index, 11)?.as_deref(), Some("F")) {
        finding(
            output,
            source.position(index, 11),
            Problem::UnqualifiedHl7Report,
        )?;
    }
    Ok(true)
}

// §3.3.1 and Appendix II distinguish the automated count from manual and QC
// reports. The automated count code differs between the example and table.
pub(super) fn qualify_reports(message: &Message, output: &mut Output) -> Result<(), Error> {
    if message
        .segments()
        .next()
        .and_then(|msh| msh.field(11))
        .map(Field::raw)
        != Some(b"P")
    {
        return Ok(());
    }
    for (index, segment) in message.segments().enumerate() {
        if segment.id() != b"OBR" {
            continue;
        }
        let automatic = segment.field(4).is_some_and(|field| {
            let mut repetitions = field.repetitions();
            repetitions.next().is_some_and(|repetition| {
                let mut parts = repetition.components();
                matches!(
                    parts.next().map(analyte_hl7::Component::raw),
                    Some(b"00001" | b"01001")
                ) && parts.nth(1).is_some_and(|system| system.raw() == b"99MRC")
            }) && repetitions.next().is_none()
        });
        let non_final = segment
            .field(25)
            .is_some_and(|field| !field.raw().is_empty() && field.raw() != b"F");
        if !automatic || non_final {
            finding(
                output,
                Position {
                    record: index.saturating_add(1),
                    field: if automatic { 25 } else { 4 },
                },
                Problem::UnqualifiedHl7Report,
            )?;
        }
    }
    Ok(())
}
