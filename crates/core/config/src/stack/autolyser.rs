//! Constructs validated AUTOLYSER protocol settings.
use super::{
    Autolyser, CodeTables, DialogTimeouts, Error, OrderTables, StreamTransport, SyntaxLimits,
    code_tables, invalid, limits, order_tables, stream,
};
use crate::{Parity, ParsedMachine, StreamKind};
use analyte_model::Identifier;

/// Autolyser work lists carry installed clone behavior and patient namespace.
#[derive(Debug, Clone)]
pub struct AutolyserOrders {
    /// Outbound translations.
    pub(super) tables: OrderTables,
    /// Required patient assigning namespace.
    pub(super) patient_namespace: Identifier,
    /// Explicit clone behavior, including false.
    pub(super) clone: bool,
    /// Explicit download permission.
    pub(super) send_ahead: bool,
}

/// Autolyser stack with its required installed policy.
#[derive(Debug, Clone)]
pub struct AutolyserStack {
    /// Shared link, resource and interpretation settings.
    pub(super) settings: super::StackSettings<StreamTransport, SyntaxLimits, CodeTables>,
    /// Required installed protocol policy.
    pub(super) policy: Autolyser,
    patient_work: crate::PatientWork,
    poll_ms: u32,
    response_ms: u32,
    /// Explicit outbound capability; omission disables it.
    pub(super) orders: Option<AutolyserOrders>,
}

impl AutolyserOrders {
    /// Configured code tables used without guessing unknown values.
    #[must_use]
    pub fn tables(&self) -> &OrderTables {
        &self.tables
    }
    /// Assigning system for patient identities from this connection.
    #[must_use]
    pub fn patient_namespace(&self) -> &Identifier {
        &self.patient_namespace
    }
    /// Whether work lists request sample cloning (explicit, including false).
    #[must_use]
    pub fn clone_enabled(&self) -> bool {
        self.clone
    }
    /// Work-list settings; absence does not authorize unsolicited orders.
    #[must_use]
    pub fn send_ahead(&self) -> bool {
        self.send_ahead
    }
}

impl AutolyserStack {
    /// The lab's explicit confirmation of exclusive patient use, if supplied.
    #[must_use]
    pub fn patient_work(&self) -> crate::PatientWork {
        self.patient_work
    }

    /// The resolved, bounded interval between report polls.
    #[must_use]
    pub fn poll_ms(&self) -> u32 {
        self.poll_ms
    }

    /// Whole response budget for the installed link, within the configured cap.
    #[must_use]
    pub fn response_ms(&self) -> u32 {
        self.response_ms
    }

    /// Protocol behavior selected by configuration and checked at load time.
    #[must_use]
    pub fn policy(&self) -> &Autolyser {
        &self.policy
    }
    /// Validated order policy used before encoding commands.
    #[must_use]
    pub fn orders(&self) -> Option<&AutolyserOrders> {
        self.orders.as_ref()
    }
}

pub(super) fn build(
    machine: &ParsedMachine<'_>,
    timeouts: DialogTimeouts,
    path: &str,
) -> Result<AutolyserStack, Error> {
    let policy = machine
        .autolyser
        .clone()
        .ok_or_else(|| invalid(path, "autolyser", "Autolyser stack requires policy"))?;
    let crate::schema::PollInterval::Milliseconds(poll_ms) = policy.poll_ms else {
        return Err(invalid(
            path,
            "autolyser.poll_ms",
            "the site poll interval must be resolved",
        ));
    };
    let transport = stream(&machine.transport, path)?;
    let response_ms = response_budget(
        &transport,
        policy.response_ms,
        path,
        "autolyser.response_ms",
    )?;
    Ok(AutolyserStack {
        patient_work: machine.patient_work,
        settings: super::StackSettings {
            transport,
            frame_limit: machine.framing.limit,
            timeouts,
            syntax: limits(&machine.syntax),
            codes: code_tables(machine, path)?,
        },
        poll_ms,
        response_ms,
        orders: machine
            .orders
            .as_ref()
            .map(|orders| {
                Ok::<_, Error>(AutolyserOrders {
                    tables: order_tables(orders, machine, path)?,
                    patient_namespace: orders.patient_namespace.clone().ok_or_else(|| {
                        invalid(
                            path,
                            "orders.patient_namespace",
                            "Autolyser orders require patient namespace",
                        )
                    })?,
                    clone: orders.clone.ok_or_else(|| {
                        invalid(
                            path,
                            "orders.clone",
                            "Autolyser orders require clone behavior",
                        )
                    })?,
                    send_ahead: orders.send_ahead,
                })
            })
            .transpose()?,
        policy,
    })
}

/// Sizes the total serial response window from the Rev18 §§23.2–23.3
/// controls envelope, with five seconds for turnaround and pauses. TCP
/// has no local serial character format, so it keeps the configured bound.
pub(crate) fn response_budget(
    transport: &StreamTransport,
    cap_ms: u32,
    path: &str,
    key: &'static str,
) -> Result<u32, Error> {
    let StreamKind::Serial(serial) = transport.kind() else {
        return Ok(cap_ms);
    };
    let bits = 1_u32
        .saturating_add(u32::from(serial.data_bits))
        .saturating_add(u32::from(serial.parity != Parity::None))
        .saturating_add(u32::from(serial.stop_bits));
    let bytes = u32::try_from(analyte_framing::autolyser::MAX_ENVELOPE).unwrap_or(u32::MAX);
    let budget = bytes
        .saturating_mul(bits)
        .saturating_mul(1000)
        .div_ceil(serial.baud)
        .saturating_add(5000);
    if budget > cap_ms {
        return Err(Error::AutolyserSerialResponse {
            path: path.into(),
            key,
            required_ms: budget,
            baud: serial.baud,
            cap_ms,
        });
    }
    Ok(budget)
}

impl AutolyserStack {
    /// Borrows the shared validated settings without changing protocol-specific types.
    #[must_use]
    pub fn settings(&self) -> &super::StackSettings<StreamTransport, SyntaxLimits, CodeTables> {
        &self.settings
    }
}
