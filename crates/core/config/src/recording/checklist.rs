//! Defines the optional checklist items that a machine can select for Record only.

use serde::Deserialize;

/// An operator action supported by the model's documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecklistItem {
    /// Record a diluted sample.
    Dilution,
    /// Record a barcode order request if the lab uses them.
    BarcodeOrderRequest,
    /// Record a urine sample and a CSF sample on the Biolyte.
    BiolyteUrineAndCsf,
    /// Find Biolyte's repeat transfer command.
    BiolyteTransfer,
    /// Check the cobas e 411's host communication settings.
    CobasE411HostSettings,
    /// Check the iFlash's communication mode.
    IflashCommunicationMode,
    /// Check VIDAS upload and acknowledgment settings.
    VidasUploadSettings,
    /// Check the Autolyser's serial settings and release mode.
    AutolyserSerialSettings,
    /// Record Autolyser reports with controls enabled and disabled.
    AutolyserControlsBothWays,
    /// Check where the Swelab host and LIS settings are shown.
    SwelabCommunicationSettings,
}
