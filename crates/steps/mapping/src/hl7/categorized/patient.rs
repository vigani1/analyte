//! Maps patient values, interference panels and physical specimen evidence.
use super::{array, components, numeric, present, scalar, structure};
use crate::inbound::{
    source::{Record, Source},
    value,
};
use crate::{Error, Output, Problem, finding, identifier, list, text};
use analyte_hl7::{Field, Segment};
use analyte_model::{
    CarrierKind, Decimal, Dilution, DilutionApplied, EvidenceList, QcClass, ResultPart,
    ResultStatus, ResultValue, SampleIdentity, SamplePosition,
};

pub(crate) fn patient_values(
    source: &Source<'_>,
    index: usize,
    output: &mut Output,
) -> Result<Option<EvidenceList<ResultValue>>, Error> {
    let Some(Record::Hl7(segment)) = source.nodes.get(index).map(|node| node.record) else {
        return Ok(None);
    };
    let datatype = segment.field(2).map_or(&[][..], Field::raw);
    let primary = segment.field(5);
    let raw = segment.field(13);
    let composite = |field: Option<Field<'_>>| {
        field.is_some_and(|field| field.repetitions().any(|r| r.components().nth(1).is_some()))
    };
    // LIS V1.1 §2.3.5 assigns the component meanings only to SI.
    // The configured PC channel establishes the assay (service §6.4.2.2).
    if composite(raw) || (matches!(datatype, b"NM" | b"BOTH" | b"ST") && composite(primary)) {
        return Err(structure(
            source,
            index,
            5,
            "composite OBX-5 or OBX-13 requires a confirmed SI channel",
        ));
    }

    if datatype != b"BOTH" && !(datatype == b"ST" && present(segment.field(9))) {
        if present(segment.field(9)) || present(segment.field(10)) {
            return Err(structure(
                source,
                index,
                9,
                "qualitative fields conflict with the declared value type",
            ));
        }
        return Ok(None);
    }

    let position = source.position(index, 5);
    // LIS V1.1 §2.3.5 gives BOTH two required source values.
    let mut values = if datatype == b"BOTH" {
        vec![numeric(scalar(source, index, segment, 5)?, position)?]
    } else if present(primary) {
        value::values(source, index, 5, output)?.as_slice().to_vec()
    } else {
        Vec::new()
    };
    let original = scalar(source, index, segment, 9)?;
    let decoded = source
        .decoded_repetition(index, 9, 0)?
        .map(|value| text(&value, source.position(index, 9)))
        .transpose()?;
    let mut qualitative = ResultValue::text(original, decoded);
    if present(segment.field(10)) {
        qualitative.reference = Some(scalar(source, index, segment, 10)?);
    }
    values.push(qualitative);
    Ok(Some(list(values, position)?))
}

pub(crate) fn patient_part(
    source: &Source<'_>,
    index: usize,
    part: &mut ResultPart,
    sample: Option<&mut SampleIdentity>,
    output: &mut Output,
) -> Result<(), Error> {
    if !matches!(part.qc_class, QcClass::Patient | QcClass::Unknown) {
        finding(
            output,
            source.position(0, 16),
            Problem::ConflictingClassification,
        )?;
    }
    part.qc_class = QcClass::Patient;
    // The upload setting can trigger incomplete reports. Only F is documented.
    if part.source_status.as_str() != "F" {
        part.status = ResultStatus::Unknown;
        finding(
            output,
            source.position(index, 11),
            Problem::UnqualifiedHl7Report,
        )?;
    }
    for order in source.ancestors(index)?.into_iter().rev() {
        let Some(node) = source.nodes.get(order).filter(|node| node.name == "OBR") else {
            continue;
        };
        if let Record::Hl7(segment) = node.record {
            patient_order(source, order, segment, part, sample, output)?;
        }
        break;
    }
    part.raw_measurement = source
        .present(source.raw(index, 13)?)
        .map(|value| text(&value, source.position(index, 13)))
        .transpose()?;
    Ok(())
}

fn patient_order(
    source: &Source<'_>,
    order: usize,
    segment: Segment<'_>,
    part: &mut ResultPart,
    sample: Option<&mut SampleIdentity>,
    output: &mut Output,
) -> Result<(), Error> {
    if segment
        .field(25)
        .is_some_and(|status| !status.raw().is_empty() && status.raw() != b"F")
    {
        finding(
            output,
            source.position(order, 25),
            Problem::UnqualifiedHl7Report,
        )?;
    }
    // LIS V1.1 section 2.3.4.1 names a dilution factor and a rack/slot pair.
    // It does not say whether the factor has already been applied to the result.
    if present(segment.field(9)) {
        let original = scalar(source, order, segment, 9)?;
        part.dilution = Some(Dilution {
            factor: Decimal::new(original.as_str()).ok(),
            original: Some(original),
            applied: DilutionApplied::Unknown,
        });
    }
    // LIS V1.1 §2.3.4.1: OBR-15 is the original specimen description.
    if let Some(specimen) = source.present(source.raw(order, 15)?) {
        part.details
            .get_or_insert_with(Default::default)
            .specimen_descriptor = Some(text(&specimen, source.position(order, 15))?);
    }
    if let Some(sample) = sample.filter(|_| present(segment.field(10))) {
        let position = source.position(order, 10);
        let [rack, slot] = array(components(source, order, segment, 10, 2)?, position)?;
        sample.position = Some(SamplePosition {
            kind: CarrierKind::Rack,
            carrier: Some(identifier(rack.as_str(), position)?),
            slot: identifier(slot.as_str(), position)?,
        });
    }
    Ok(())
}
