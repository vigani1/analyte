//! Classifies VIDAS session refusals and order failures with their shared causes.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    /// VIDAS active dialog has no deadline.
    #[error("VIDAS active dialog has no deadline")]
    ActiveDialogHasNoDeadline,
    /// VIDAS control suffix mismatch.
    #[error("VIDAS control suffix mismatch")]
    ControlSuffixMismatch,
    /// The configured packet and snapshot lengths cannot be added.
    #[error("VIDAS storage admission size overflow")]
    AdmissionSizeOverflow,
    /// VIDAS transfer parked; reconcile before reconnect.
    #[error("VIDAS transfer parked; reconcile before reconnect")]
    TransferUnreconciled {
        /// The dialog deadline that ended the transfer; none for a refused or unexpected event.
        expired: Option<analyte_dialog::vidas::Timer>,
    },
    /// VIDAS order mapping failed.
    #[error(transparent)]
    Mapping(#[from] analyte_mapping::vidas::OrderError),
    /// Shared order lookup, storage or settlement failed.
    #[error(transparent)]
    Orders(#[from] crate::orders::OrderError),
    /// The VIDAS transfer could not advance its phase.
    #[error(transparent)]
    Dialog(#[from] analyte_dialog::vidas::Error),
    /// VIDAS record fields failed grammar validation.
    #[error(transparent)]
    Syntax(#[from] analyte_vidas::syntax::Error),
    /// The VIDAS packet failed framing or checksum validation.
    #[error(transparent)]
    Frame(#[from] analyte_framing::vidas::Error),
    /// Retains link, store and evidence causes from [`crate::machine::receive::error::Error`],
    /// uncertain custody and independent cleanup failures in their original order.
    #[error(transparent)]
    Refusal(#[from] crate::machine::receive::custody::Refusal<Self>),
}

crate::machine::receive::custody::refusal_conversions!(Error);
