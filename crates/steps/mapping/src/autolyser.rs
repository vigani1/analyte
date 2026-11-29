//! Maps Autolyser results and outgoing work lists.
use crate::inbound::evidence::{
    Error, absent_vendor_processing, map_part, map_result, map_test, map_units, push_result,
    sample_test_identity,
};
use crate::orders::codes::{self, map_priority};
use crate::orders::{AppOrder, map_patient, map_specimen};
use crate::{Output, Position};
use analyte_autolyser::syntax::{List, Report, Sample};

use analyte_model::{
    EvidenceList, IdentityStatus, ProcessingMode, QcClass, Reason, ResultDetails, ResultValue,
    SampleId, SampleIdentity, SampleSource, SourceText, ValueInterpretation,
};
/// Maps Autolyser results without inferring a specimen or immutable run.
/// # Errors
/// Preserves source encoding, model and mapping failures.
pub fn map(
    machine: &analyte_config::AutolyserStack,
    report: &Report,
    input: crate::Input<'_>,
) -> Result<Output, Error> {
    let receipt = input.receipt;
    let time = input.received_at;
    let is_control = report.control.as_ref().is_some_and(|c| c.is_control);
    let patient_code = std::str::from_utf8(report.patient.bytes())?;
    // Rev18 pp. 175, 177: preserve the fixed-width code used for matching.
    // The analyzer's empty-code marker is not evidence of a specimen.
    let sample = if is_control || matches!(patient_code.trim_end_matches(' '), "" | "{0}") {
        None
    } else {
        Some(SampleIdentity {
            id: SampleId::new(patient_code)?,
            source: SampleSource::Unknown,
            position: None,
        })
    };
    let details = report_details(report)?;
    let mut output = Output::default();
    let recipe = machine.settings().codes().autolyser_identity.as_ref();
    // Rev18 §23.2: the report distinguishes routine/STAT and can name controls,
    // but supplies no processing mode.
    let processing = absent_vendor_processing(machine.patient_work(), is_control);
    if recipe.is_some() && processing == ProcessingMode::Unknown {
        crate::finding(
            &mut output,
            Position {
                record: 1,
                field: 0,
            },
            crate::Problem::UnknownProcessing,
        )?;
    }
    for (index, value) in report.values.iter().enumerate() {
        let code = std::str::from_utf8(value.code.bytes())?;
        let value = ResultValue::new(
            SourceText::new(std::str::from_utf8(value.text.bytes())?)?,
            ValueInterpretation::Text,
        );
        let Some(test) = map_test(machine.settings().codes(), code, None)? else {
            output.missing_test(
                Position {
                    record: index.saturating_add(1),
                    field: 0,
                },
                EvidenceList::new(vec![value])?,
            )?;
            continue;
        };
        // Rev18 §22.4: the analyzer can apply external dilution. The internal
        // report (§23.2) supplies neither the factor nor whether it was applied.
        let mut source = map_part(test, value, time)?;
        source.details = Some(details.clone());
        if is_control {
            source.qc_class = QcClass::Control;
        }
        map_units(machine.settings().codes(), &mut source)?;
        let identity = match (recipe, &sample) {
            (Some(recipe), Some(sample)) => sample_test_identity(
                &sample.id,
                &source.test,
                &recipe.sample_namespace,
                input.revision,
            )?,
            (Some(_), None) => IdentityStatus::Unresolved(Reason::new(if is_control {
                "Autolyser control lacks trusted run identity"
            } else {
                "Autolyser report has no sample ID"
            })?),
            (None, _) => IdentityStatus::Unresolved(Reason::new(
                &crate::Unidentified::AutolyserRun.to_string(),
            )?),
        };
        push_result(
            &mut output,
            map_result(receipt, sample.clone(), source, identity, processing)?,
        )?;
    }
    if report.values.is_empty() {
        return Err(Error::Context("Autolyser report contains no results"));
    }
    Ok(output)
}

fn report_details(report: &Report) -> Result<ResultDetails, Error> {
    let list = match report.list {
        List::Routine => "T",
        List::Stat => "R",
    };
    let medium = match report.sample {
        Sample::Serum => "S",
        Sample::Urine => "U",
    };
    let mut details = ResultDetails {
        report_list: Some(SourceText::new(list)?),
        specimen_descriptor: Some(SourceText::new(medium)?),
        ..ResultDetails::default()
    };
    if let Some(control) = report.control.as_ref().filter(|control| control.is_control) {
        let known = if control.known { "K" } else { "U" };
        details.control_knowledge = Some(SourceText::new(known)?);
        details.control_level = Some(SourceText::new(std::str::from_utf8(
            control.level.bytes(),
        )?)?);
        details.control_lot = Some(SourceText::new(std::str::from_utf8(control.lot.bytes())?)?);
    }
    Ok(details)
}

/// Maps explicit app work to Autolyser codes, without inferred medium or cup.
/// # Errors
/// Preserves missing context, code mapping and fixed-width refusals.
pub fn map_order(
    order: &AppOrder,
    machine: &analyte_config::AutolyserStack,
    settings: &analyte_config::AutolyserOrders,
) -> Result<analyte_autolyser::syntax::Worklist, OrderError> {
    use analyte_autolyser::syntax::{Field, List, PatientCode, Sample, Worklist};
    if !machine.policy().download {
        return Err(crate::OrderMappingError::Disabled.into());
    }
    order.require_no_dilution()?;
    let patient = map_patient(order, settings.patient_namespace())?;
    let clone = settings.clone_enabled();
    let settings = &settings.tables();
    if patient.len() > 15 {
        return Err(crate::OrderMappingError::PatientIdTooLong.into());
    }
    let mut padded = [b' '; 15];
    padded
        .get_mut(..patient.len())
        .ok_or(crate::OrderMappingError::PatientIdTooLong)?
        .copy_from_slice(patient.as_bytes());
    let patient = PatientCode::new(&padded)?;
    // Rev18 chapter 23: the work list's sample medium is S (serum) or U (urine).
    let sample = match map_specimen(order, settings)? {
        "S" => Sample::Serum,
        "U" => Sample::Urine,
        _ => return Err(crate::OrderMappingError::SpecimenTypeUnrepresentable.into()),
    };
    // Rev18 section 23.1 pp. 175 to 176: the internal format has only routine and STAT.
    if matches!(order.priority, crate::AppOrderPriority::Urgent) {
        return Err(OrderError::UrgentListUnsupported);
    }
    let priority = map_priority(settings.priorities(), order.priority)?;
    let list = match &priority.machine {
        analyte_config::MachinePriority::Code(analyte_config::PriorityCode::T) => List::Routine,
        analyte_config::MachinePriority::Code(analyte_config::PriorityCode::R) => List::Stat,
        analyte_config::MachinePriority::Code(
            analyte_config::PriorityCode::S
            | analyte_config::PriorityCode::A
            | analyte_config::PriorityCode::P
            | analyte_config::PriorityCode::C
            | analyte_config::PriorityCode::Prn,
        )
        | analyte_config::MachinePriority::Custom(_) => {
            return Err(crate::OrderMappingError::UnmappedPriority.into());
        }
    };
    let position = order
        .position
        .as_ref()
        .ok_or(OrderError::MissingCupPosition)?;
    let slot = position.slot.as_str();
    if slot.is_empty() || slot.len() > 2 || !slot.bytes().all(|b| b.is_ascii_digit()) {
        return Err(OrderError::InvalidCupPosition);
    }
    let position = slot
        .parse::<u8>()
        .map_err(|_| OrderError::InvalidCupPosition)?;
    // Rev18 p.120: Routine and STAT share physical positions 1–62.
    if !(1..=62).contains(&position) {
        return Err(OrderError::InvalidCupPosition);
    }
    if order.tests.is_empty()
        || order.tests.len() > 99
        || order.tests.len() > machine.settings().limits().repetitions()
    {
        return Err(OrderError::TestCount);
    }
    let mut tests = Vec::new();
    for test in &order.tests {
        let code = codes::map_test(settings.test_system(), &test.code)?;
        // The work list's analysis code is exactly four printable bytes; the
        // order supplies any padding, Analyte never pads or trims it.
        if code.len() != 4 || !code.bytes().all(|b| (32..=126).contains(&b)) {
            return Err(OrderError::AnalysisCode);
        }
        tests.push(Field::<4>::new(code.as_bytes())?);
    }
    let worklist = Worklist::new(patient, list, sample, clone, position, tests)?;
    if worklist.encode().len() > machine.settings().limits().bytes() {
        return Err(OrderError::MessageLimit);
    }
    Ok(worklist)
}

/// Specific outgoing AUTOLYSER mapping refusals.
#[derive(Debug, thiserror::Error)]
pub enum OrderError {
    /// The internal format cannot insert a separate urgent list.
    #[error("unsupported-urgent-list")]
    UrgentListUnsupported,
    /// No explicitly addressed cup can be encoded; zero is never invented.
    #[error("invalid-cup-position")]
    InvalidCupPosition,
    /// Autolyser requires an explicit addressed cup.
    #[error("missing-cup-position")]
    MissingCupPosition,
    /// An Autolyser field fails the documented fixed-width rules.
    #[error("Autolyser request is not representable: {0}")]
    Syntax(#[from] analyte_autolyser::syntax::Error),
    /// Autolyser test count is empty or exceeds protocol or configured bounds.
    #[error("Autolyser test count is empty or exceeds protocol or configured bounds")]
    TestCount,
    /// An Autolyser analysis code is exactly four printable bytes.
    #[error("Autolyser analysis code must be exactly 4 printable bytes")]
    AnalysisCode,
    /// Autolyser worklist exceeds the message byte limit.
    #[error("Autolyser worklist exceeds the message byte limit")]
    MessageLimit,
    /// Shared order evidence is unavailable or unmapped.
    #[error(transparent)]
    Shared(#[from] crate::OrderMappingError),
}
