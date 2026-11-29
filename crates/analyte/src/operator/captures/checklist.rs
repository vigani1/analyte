//! Builds the localized recording checklist shared by the machine page and the CLI.

use analyte_config::recording::ChecklistItem;
use analyte_i18n::text as tr;

pub(crate) fn title() -> &'static str {
    tr("admin-recording-checklist-title")
}

pub(crate) fn items(extra: &[ChecklistItem]) -> impl Iterator<Item = &'static str> + '_ {
    extra
        .iter()
        .map(|item| match item {
            ChecklistItem::Dilution => tr("admin-recording-checklist-dilution"),
            ChecklistItem::BarcodeOrderRequest => {
                tr("admin-recording-checklist-barcode-order-request")
            }
            ChecklistItem::BiolyteUrineAndCsf => {
                tr("admin-recording-checklist-biolyte-urine-and-csf")
            }
            ChecklistItem::BiolyteTransfer => tr("admin-recording-checklist-biolyte-transfer"),
            ChecklistItem::CobasE411HostSettings => {
                tr("admin-recording-checklist-cobas-e411-host-settings")
            }
            ChecklistItem::IflashCommunicationMode => {
                tr("admin-recording-checklist-iflash-communication-mode")
            }
            ChecklistItem::VidasUploadSettings => {
                tr("admin-recording-checklist-vidas-upload-settings")
            }
            ChecklistItem::AutolyserSerialSettings => {
                tr("admin-recording-checklist-autolyser-serial-settings")
            }
            ChecklistItem::AutolyserControlsBothWays => {
                tr("admin-recording-checklist-autolyser-controls-both-ways")
            }
            ChecklistItem::SwelabCommunicationSettings => {
                tr("admin-recording-checklist-swelab-communication-settings")
            }
        })
        .chain([
            tr("admin-recording-checklist-patient-samples"),
            tr("admin-recording-checklist-control"),
            tr("admin-recording-checklist-resend"),
            tr("admin-recording-checklist-rerun"),
            tr("admin-recording-checklist-software-version"),
        ])
}
