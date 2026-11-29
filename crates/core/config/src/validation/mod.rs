//! Validates configuration mappings and protocol stacks.
use crate::ParsedMachine;
use crate::schema::law::validate;
use crate::software_version::Check;
use crate::{
    ChoiceKind, Chosen, Encoding, Error, EvidenceLevel, Field, MachineDocument, Mappings, NoSubId,
    OrderNamespace, Site, SubId, Transport, TransportKind, UnitMapping, ValueExpectation,
    ValueKind, invalid,
};
mod departures;
mod mappings;
mod stack;
pub(crate) use departures::{firmware_applies, validate_recording};
use departures::{restrict_departures, validate_departures};
use mappings::{validate_mapping_family, validate_mappings};
pub(crate) use stack::{check_serial, check_serial_transport, validate_dialog_and_framing};
use stack::{validate_protocol, validate_stack, validate_syntax, validate_transport};

impl crate::Destination {
    /// Checks the bounds every destination keeps wherever it is written: in a
    /// site file, or kept in the program file after its machine was removed.
    /// `table` names where it is written (`site.destination`) for the error.
    /// # Errors
    /// Refuses a zero order freshness or a request deadline outside 1 through 120 seconds.
    pub fn check(&self, path: &str, table: &str) -> Result<(), Error> {
        if self.freshness_seconds == 0 {
            return Err(invalid(
                path,
                &format!("{table}.freshness_seconds"),
                "must be at least one second",
            ));
        }
        if !Self::REQUEST_TIMEOUT_SECONDS.contains(&self.request_timeout_seconds) {
            return Err(invalid(
                path,
                &format!("{table}.request_timeout_seconds"),
                "must be 1 through 120 seconds",
            ));
        }
        Ok(())
    }
}

pub(super) fn validate_site(site: &Site, transport: &Transport, path: &str) -> Result<(), Error> {
    match (&site.destination, &site.recording) {
        (Some(destination), None) => destination.check(path, "site.destination")?,
        (None, Some(_)) => {}
        (Some(_), Some(_)) => {
            return Err(invalid(
                path,
                "lab_app",
                "a record-only machine sends nothing to a lab app; remove the lab app",
            ));
        }
        (None, None) => {
            return Err(invalid(
                path,
                "lab_app",
                "choose the lab app this machine sends results to",
            ));
        }
    }
    if site.allowed_peers.is_some() && transport.kind != TransportKind::TcpServer {
        return Err(invalid(
            path,
            "allowed_peers",
            "only a machine that connects to Analyte (tcp_server) can limit which devices connect; for a machine Analyte connects to, use the machine's own allowed-host setting",
        ));
    }
    let endpoint = match &site.endpoint {
        crate::Endpoint::Fixed(endpoint) => endpoint,
        crate::Endpoint::UsbSerial(_) if transport.kind == TransportKind::Serial => return Ok(()),
        crate::Endpoint::UsbSerial(_) => {
            return Err(invalid(
                path,
                "usb_serial",
                "a USB serial number selects a serial port; TCP and folder links need endpoint",
            ));
        }
    };
    if endpoint.is_empty() || endpoint.len() > 1024 || endpoint.chars().any(char::is_control) {
        return Err(invalid(
            path,
            "site.endpoint",
            "supply a nonempty endpoint of at most 1024 bytes without control characters",
        ));
    }
    match transport.kind {
        TransportKind::TcpClient | TransportKind::TcpServer => {
            let address = endpoint.parse::<std::net::SocketAddr>().map_err(|_| {
                invalid(
                    path,
                    "site.endpoint",
                    "supply an explicit numeric IP address and nonzero port",
                )
            })?;
            if address.port() == 0
                || (transport.kind == TransportKind::TcpClient && address.ip().is_unspecified())
            {
                return Err(invalid(
                    path,
                    "site.endpoint",
                    "use a nonzero port and a concrete client destination",
                ));
            }
        }
        TransportKind::WatchedFolder => {
            if !std::path::Path::new(endpoint).is_absolute() {
                return Err(invalid(
                    path,
                    "site.endpoint",
                    "supply an absolute watched-folder path",
                ));
            }
        }
        TransportKind::Serial => {}
    }
    Ok(())
}

/// Checks the composed definition, then applies the installed departure scope.
pub(super) fn validate_effective_machine(
    document: &mut MachineDocument,
    chosen: &[Chosen],
    software: Option<&Check>,
    path: &str,
    reference_path: &str,
) -> Result<crate::Stack, Error> {
    // Validate all declarations, including overrides, before disabling any.
    let stack = validate_machine(document, path, reference_path)?;
    // With no Setup choice, the wire warning can still have expected versions.
    let selected = chosen.iter().find(|choice| {
        choice.kind == ChoiceKind::SoftwareVersion
            && choice.version_evidence != crate::VersionEvidence::Unchecked
    });
    let checked_band = software
        .and_then(Check::expected)
        .filter(|_| selected.is_some());
    let checked_value = selected.map(|choice| choice.value.as_str());
    if restrict_departures(document, checked_value, checked_band) {
        return validate_machine(document, path, reference_path);
    }
    Ok(stack)
}

pub(super) fn validate_machine(
    document: &MachineDocument,
    path: &str,
    reference_path: &str,
) -> Result<crate::Stack, Error> {
    let parsed = ParsedMachine::parse(document, path)?;
    let m = &parsed;
    validate(m, path)?;
    if let Some(orders) = &m.orders {
        orders.validate(m, path)?;
    }
    validate_transport(m, path)?;
    validate_stack(m, path)?;
    let astm_frame_limit = validate_dialog_and_framing(m, path)?;
    validate_syntax(m, path)?;
    validate_departures(m, path, reference_path)?;
    validate_protocol(m, path)?;
    validate_mappings(m, path)?;
    validate_evidence(m, path)?;
    crate::Stack::from_parsed(m, astm_frame_limit, path)
}

fn validate_evidence(m: &ParsedMachine<'_>, path: &str) -> Result<(), Error> {
    if m.deviations.len() > 128 || m.evidence.capabilities.len() > 128 {
        return Err(invalid(
            path,
            "evidence/deviations",
            "limit each list to 128 entries",
        ));
    }
    for capability in &m.evidence.capabilities {
        for list in [
            &capability.dialogs,
            &capability.failure_cases,
            &capability.evidence_files,
        ] {
            if list.len() > 128 {
                return Err(invalid(
                    path,
                    "evidence.capabilities",
                    "limit capability lists to 128 entries",
                ));
            }
        }
        if m.evidence.level != EvidenceLevel::Documented && capability.evidence_files.is_empty() {
            return Err(invalid(
                path,
                "evidence.capabilities.evidence_files",
                "simulated or proven claims require evidence file references",
            ));
        }
    }
    if m.evidence.capabilities.is_empty() {
        return Err(invalid(
            path,
            "evidence.capabilities",
            "declare at least one capability, including untested scope",
        ));
    }
    Ok(())
}
