//! Constructs validated VIDAS protocol settings.
use super::{
    CodeTables, DialogTimeouts, Error, OrderTables, StreamTransport, SyntaxLimits, Vidas,
    code_tables, invalid, limits, order_tables, stream,
};
use crate::ParsedMachine;
use analyte_model::Identifier;

/// VIDAS work lists carry only supported outbound settings.
#[derive(Debug, Clone)]
pub struct VidasOrders {
    /// Exact assay and priority translations; VIDAS has no specimen table.
    pub(super) tables: OrderTables,
    /// Required patient assigning namespace.
    pub(super) patient_namespace: Identifier,
    /// Explicit download permission.
    pub(super) send_ahead: bool,
}

/// Vidas stack with its required installed policy.
#[derive(Debug, Clone)]
pub struct VidasStack {
    /// Shared link, resource and interpretation settings.
    pub(super) settings: super::StackSettings<StreamTransport, SyntaxLimits, CodeTables>,
    /// Required installed protocol policy.
    pub(super) policy: Vidas,
    patient_work: crate::PatientWork,
    /// Explicit outbound capability; omission disables it.
    pub(super) orders: Option<VidasOrders>,
}

impl VidasOrders {
    /// Explicit assay and priority mappings; the specimen table is always absent.
    #[must_use]
    pub fn tables(&self) -> &OrderTables {
        &self.tables
    }
    /// Assigning system for patient identities from this connection.
    #[must_use]
    pub fn patient_namespace(&self) -> &Identifier {
        &self.patient_namespace
    }
    /// Work-list settings; absence does not authorize unsolicited orders.
    #[must_use]
    pub fn send_ahead(&self) -> bool {
        self.send_ahead
    }
}

impl VidasStack {
    /// The lab's explicit confirmation of exclusive patient use, if supplied.
    #[must_use]
    pub fn patient_work(&self) -> crate::PatientWork {
        self.patient_work
    }

    /// Protocol behavior selected by configuration and checked at load time.
    #[must_use]
    pub fn policy(&self) -> &Vidas {
        &self.policy
    }
    /// Validated order policy used before encoding commands.
    #[must_use]
    pub fn orders(&self) -> Option<&VidasOrders> {
        self.orders.as_ref()
    }
}

pub(super) fn build(
    machine: &ParsedMachine<'_>,
    timeouts: DialogTimeouts,
    path: &str,
) -> Result<VidasStack, Error> {
    Ok(VidasStack {
        patient_work: machine.patient_work,
        settings: super::StackSettings {
            transport: stream(&machine.transport, path)?,
            frame_limit: machine.framing.limit,
            timeouts,
            syntax: limits(&machine.syntax),
            codes: code_tables(machine, path)?,
        },
        policy: machine
            .vidas
            .clone()
            .ok_or_else(|| invalid(path, "vidas", "VIDAS stack requires policy"))?,
        orders: machine
            .orders
            .as_ref()
            // Offered choices can be checked before a site selects and binds its namespace.
            .filter(|orders| !orders.vidas_patient_namespace_from_site)
            .map(|orders| {
                Ok::<_, Error>(VidasOrders {
                    tables: order_tables(orders, machine, path)?,
                    patient_namespace: orders.patient_namespace.clone().ok_or_else(|| {
                        invalid(
                            path,
                            "orders.patient_namespace",
                            "VIDAS orders require patient namespace",
                        )
                    })?,
                    send_ahead: orders.send_ahead,
                })
            })
            .transpose()?,
    })
}

impl VidasStack {
    /// Borrows the shared validated settings without changing protocol-specific types.
    #[must_use]
    pub fn settings(&self) -> &super::StackSettings<StreamTransport, SyntaxLimits, CodeTables> {
        &self.settings
    }
}
