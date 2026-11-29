//! Shares an ASTM receive reply deadline between storage and the connection owner.
use super::Error;
use crate::installation::config::Machine;
use crate::machine::receive::custody::{self, WriteDeadline};
use analyte_framing::astm::{ACK, NAK};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) struct Reply {
    until: Instant,
    storage: Instant,
}

pub(super) fn storage_deadline(reply: Option<Reply>, worker: Instant) -> Instant {
    reply.map_or(worker, |reply| worker.min(reply.storage))
}

pub(super) async fn admit(
    store: &analyte_store::Handle,
    machine: &Machine,
    expected: usize,
    reply: Option<Reply>,
) -> Result<bool, Error> {
    let room = store
        .request(storage_deadline(reply, crate::deadline()?), move |s| {
            s.admission(expected)
        })
        .await;
    if let Err(error) = room {
        tracing::error!(machine = machine.id.as_str(), error_kind = %error, "storage admission refused");
        return Ok(false);
    }
    if reply.is_some_and(Reply::storage_expired) {
        tracing::error!(
            machine = machine.id.as_str(),
            "storage admission exceeded the ASTM custody deadline"
        );
        return Ok(false);
    }
    Ok(true)
}

impl Reply {
    pub(super) fn new(at: Instant, budget: Duration) -> Result<Self, Error> {
        // Leave up to two seconds for a serial owner to finish a read and write
        // the reply. The serial port bounds each operation at one second or less.
        let reserve = budget
            .checked_div(2)
            .ok_or(crate::DeadlineError)?
            .min(Duration::from_secs(2));
        Ok(Self {
            until: at
                .checked_add(budget)
                .ok_or(custody::WriteError::DeadlineOverflow)?,
            storage: crate::storage_deadline(at, budget.saturating_sub(reserve))?,
        })
    }

    pub(super) fn storage_expired(self) -> bool {
        tokio::time::Instant::now() >= self.storage.into()
    }
}

pub(super) async fn write(
    conn: &mut analyte_transport::Connection,
    bytes: &[u8],
    reply: Option<Reply>,
) -> Result<Option<Instant>, Error> {
    if let (Some(reply), &[byte @ (ACK | NAK)]) = (reply, bytes) {
        let at = conn
            .write_reply(byte, reply.until.into())
            .await
            .map_err(custody::classify_write)?;
        Ok((byte == ACK).then_some(at))
    } else {
        custody::write(conn, bytes, WriteDeadline::Transport).await?;
        Ok(None)
    }
}
