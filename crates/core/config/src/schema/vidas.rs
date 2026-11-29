//! Holds installed VIDAS acknowledgment and checksum choices.
use super::{Identifier, IdentityReference, VidasSampleLimit};
use serde::{Deserialize, Serialize};

/// Installed point at which VIDAS expects acknowledgment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum AckPoint {
    /// Acknowledge after the checksum.
    Checksum,
    /// Acknowledge after ETX.
    Etx,
}

impl From<bool> for AckPoint {
    fn from(selected: bool) -> Self {
        if selected { Self::Etx } else { Self::Checksum }
    }
}

impl From<AckPoint> for bool {
    fn from(value: AckPoint) -> Self {
        match value {
            AckPoint::Checksum => false,
            AckPoint::Etx => true,
        }
    }
}

/// Whether a boundary byte participates in the checksum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum ChecksumInclusion {
    /// Exclude the configured boundary bytes.
    Excluded,
    /// Include the configured boundary bytes.
    Included,
}

impl From<bool> for ChecksumInclusion {
    fn from(selected: bool) -> Self {
        if selected {
            Self::Included
        } else {
            Self::Excluded
        }
    }
}

impl From<ChecksumInclusion> for bool {
    fn from(value: ChecksumInclusion) -> Self {
        match value {
            ChecksumInclusion::Excluded => false,
            ChecksumInclusion::Included => true,
        }
    }
}

/// Case used when emitting checksum hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum HexCase {
    /// Emit lowercase hex.
    Lower,
    /// Emit uppercase hex.
    Upper,
}

impl From<bool> for HexCase {
    fn from(selected: bool) -> Self {
        if selected { Self::Upper } else { Self::Lower }
    }
}

impl From<HexCase> for bool {
    fn from(value: HexCase) -> Self {
        match value {
            HexCase::Lower => false,
            HexCase::Upper => true,
        }
    }
}

/// Cases accepted for incoming checksum hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum ChecksumAcceptance {
    /// Accept only the configured emitted case.
    EmittedCaseOnly,
    /// Accept either hex case.
    EitherCase,
}

impl From<bool> for ChecksumAcceptance {
    fn from(selected: bool) -> Self {
        if selected {
            Self::EitherCase
        } else {
            Self::EmittedCaseOnly
        }
    }
}

impl From<ChecksumAcceptance> for bool {
    fn from(value: ChecksumAcceptance) -> Self {
        match value {
            ChecksumAcceptance::EmittedCaseOnly => false,
            ChecksumAcceptance::EitherCase => true,
        }
    }
}

/// Sources a VIDAS definition may use to identify control labels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultControlLabels {
    /// Use only the reserved VIDAS PC control identifiers.
    #[default]
    PcSlots,
    /// Also accept named controls identified by the exact Appendix B flags.
    AppendixB,
}

impl ResultControlLabels {
    fn is_pc_slots(&self) -> bool {
        *self == Self::PcSlots
    }
}

/// Installed VIDAS PC result layout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UploadLayout {
    /// The tagged ASCII upload carries the sample ID in ci.
    #[default]
    SampleId,
    /// The PC is configured to send a name in ci (Manual F p. 10-25).
    NameInCi,
    /// The source field layout has not been established.
    Unconfirmed,
}

impl UploadLayout {
    fn is_sample_id(&self) -> bool {
        *self == Self::SampleId
    }
}

/// Date order configured on the VIDAS PC's BCI link.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateOrder {
    /// Four-digit year, month, day.
    YearMonthDay,
    /// Day, month, four-digit year.
    DayMonthYear,
    /// Month, day, four-digit year.
    MonthDayYear,
    /// No confirmed four-digit wire date format.
    #[default]
    Unconfirmed,
}

impl DateOrder {
    fn is_unconfirmed(&self) -> bool {
        *self == Self::Unconfirmed
    }
}

/// Explicit installed VIDAS Literal settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// ACK after ETX rather than checksum.
    #[serde(rename = "alternate")]
    pub ack_point: AckPoint,
    /// Maximum RS chunk bytes.
    pub chunk: usize,
    /// Control endings must be empty for the supported VIDAS link layout.
    pub suffix: Vec<u8>,
    /// Include STX in checksum.
    pub include_stx: ChecksumInclusion,
    /// Include suffix in checksum.
    pub include_suffix: ChecksumInclusion,
    /// Emit uppercase hex.
    #[serde(rename = "uppercase")]
    pub hex_case: HexCase,
    /// Accept either checksum case.
    #[serde(rename = "accept_either_case")]
    pub checksum_acceptance: ChecksumAcceptance,
    /// Installed sample ID ceiling, twelve or seventeen.
    pub sample_limit: VidasSampleLimit,
    /// Source evidence accepted for result control labels.
    #[serde(default, skip_serializing_if = "ResultControlLabels::is_pc_slots")]
    pub result_control_labels: ResultControlLabels,
    /// Whether the installed upload layout supplies a trusted sample field.
    #[serde(default, skip_serializing_if = "UploadLayout::is_sample_id")]
    pub upload_layout: UploadLayout,
    /// The installed wire date order, when established without guessing a century.
    #[serde(default, skip_serializing_if = "DateOrder::is_unconfirmed")]
    pub completion_date_order: DateOrder,
    /// Peer ACK deadline.
    pub acknowledgment_ms: u32,
    /// Interbyte deadline.
    pub interbyte_ms: u32,
    /// Entire conversation deadline.
    pub session_ms: u32,
    /// Durable storage deadline.
    pub commit_ms: u32,
    /// Permit explicit worklist downloads.
    pub download: bool,
    /// Installed assay codes for which VIDAS PC expects a dilution (Guide C p. 4-6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dilution_required_assays: Vec<Identifier>,
}

/// VIDAS result identity from the sample ID and assay, with optional run evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VidasIdentity {
    /// Use the sample and assay only, with staff review of every repeat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_run_evidence: bool,
    /// Assigning namespace for the VIDAS sample ID used as order context.
    pub sample_namespace: Identifier,
    /// Manual evidence for this installed mapping.
    pub evidence: IdentityReference,
}
