//! Reserves Autolyser work and reconciles insertion replies without automatic replay.
use crate::{intake, machine::autolyser::Error, orders::sending::Work};
use analyte_dialog::autolyser::{Reception, outcome};
use analyte_model::OrderState;
use analyte_store::Handle;
impl Work<'_, analyte_config::AutolyserOrders, analyte_autolyser::syntax::Worklist> {
    pub(crate) async fn poll(
        &mut self,
        store: &Handle,
        machine: &intake::ConnectionEvidence<'_>,
        settings: &analyte_config::AutolyserStack,
    ) -> Result<Option<analyte_autolyser::syntax::Worklist>, Error> {
        if !self
            .reserve(store, machine.machine(), |order, orders| {
                let requests = analyte_mapping::autolyser::map_order(order, settings, orders)?;
                Ok::<_, Error>(std::collections::VecDeque::from([requests]))
            })
            .await?
        {
            return Ok(None);
        }
        // Keep the exact request until its reply has been reconciled.
        Ok(self.requests.front().cloned())
    }
    pub(crate) async fn insertion(
        &mut self,
        reception: Reception,
        store: &Handle,
    ) -> Result<bool, Error> {
        let order = self
            .active
            .as_ref()
            .ok_or(Error::UnexpectedInsertionOutcome)?;
        let requested = self
            .requests
            .front()
            .ok_or(Error::UnexpectedInsertionOutcome)?
            .position();
        // Rev18 §23.1: Y confirms insertion at the returned position. A
        // different cup needs operator reconciliation before staff load it.
        let (state, code) = match reception {
            Reception::Accepted(position) if position != requested => (
                OrderState::Uncertain,
                format!(
                    "Autolyser-insertion-position-mismatch-requested-{requested:02X}-returned-{position:02X}"
                ),
            ),
            Reception::Accepted(_) => (OrderState::Accepted, outcome::insertion(reception)),
            Reception::Rejected(_) => (OrderState::Rejected, outcome::insertion(reception)),
            Reception::Other(_, _) => (OrderState::Uncertain, outcome::insertion(reception)),
        };
        crate::orders::sending::complete(store, order, state, &code).await?;
        self.requests.clear();
        self.clear_active();
        Ok(state == OrderState::Accepted)
    }
}
