//! Keeps an ASTM analyzer talking on a record-only connection with only the LIS01-A2 link rules (ADR 0034).
//!
//! The runner journals every chunk before this host sees a byte, so each frame
//! is durably kept before its ACK (ADR 0010) and a frame that fails its
//! checksum is kept too. Records are never read: a complete transfer is counted,
//! and a transfer holding a query (a Q record) is answered with the standard's
//! own "error in last request for information" termination (LIS02-A2 12.3,
//! code Q), never with "no information" (rule 9). Nothing else is ever sent.
//!
//! Frames carry one record each (LIS01-A2 6.3.1.1), unless the model declares
//! packed records for the analyzer mode the lab chose (ADR 0015): then a frame
//! whose checksum, number and length pass may hold several. Outbound replies
//! stay one record per frame either way. A ready definition that declares a
//! repeated ENQ after a lost acknowledgment gets that one retry too.
use super::Error;
use super::reply::{self, Reply};
use crate::machine::driver::{Flow, HostInput, Protocol, Session};
use crate::machine::receive::custody::{self, ms};
use analyte_config::RecordStack;
use analyte_config::recording::AstmCapture;
use analyte_dialog::astm::{Action, Config, Dialog, End, Epoch, Event, Interrupt, Role, Timers};
use std::time::{Duration, Instant};

/// One record-only ASTM connection.
pub(in crate::machine) struct Host {
    dialog: Dialog,
    /// The transfer now arriving holds a Q record.
    query: bool,
    /// The query reply waiting for a neutral link, and when it goes stale.
    reply: Option<(Vec<Vec<u8>>, Instant)>,
    /// Bytes the store must have room for before an ENQ is accepted.
    admission: usize,
    link_reply: Option<Reply>,
    frame_wait: Duration,
    /// How long a query reply may wait for the link (the ENQ reply budget).
    reply_wait: Duration,
}

/// The LIS01-A2 dialog settings of the capture profile; Analyte is the computer.
fn config(link: &AstmCapture, stack: &RecordStack, commit: Duration) -> Result<Config, Error> {
    let timers = Timers {
        establish: ms(link.establish_ms()),
        contention: ms(link.contention_ms()),
        frame: ms(link.frame_ms()),
        receive: ms(link.receive_ms()),
        commit: commit.min(ms(link.commit_ms())),
    };
    Ok(Config::new(
        analyte_framing::astm::Limit::new(link.frame_limit())?,
        timers,
        // LIS01-A2 6.2.7.1: the computer yields to the instrument on contention.
        Role::Computer,
        link.message_bytes(),
        link.frames(),
        Interrupt::Honor,
    )?
    .with_repeat_enq(stack.repeat_enq())
    .with_record_boundaries(if stack.packed_records() {
        analyte_framing::astm::RecordBoundaries::Packed
    } else {
        analyte_framing::astm::RecordBoundaries::Separate
    }))
}

impl Host {
    pub(in crate::machine) fn open(
        machine: &crate::installation::config::Machine,
        link: &AstmCapture,
        stack: &RecordStack,
    ) -> Result<Self, Error> {
        let config = config(link, stack, custody::budget(machine))?;
        let admission = link
            .frame_limit()
            .checked_add(machine.snapshot.canonical().len())
            .ok_or(Error::AdmissionSizeOverflow)?;
        Ok(Self {
            dialog: Dialog::new(config, Epoch(uuid::Uuid::now_v7().as_u128())),
            query: false,
            reply: None,
            admission,
            link_reply: None,
            frame_wait: ms(link.frame_ms()),
            reply_wait: ms(link.establish_ms()),
        })
    }

    /// Steps one byte; an ENQ first asks the store for room, so a nearly full
    /// disk refuses the transfer with NAK instead of accepting it (rule 1).
    async fn byte(&mut self, s: &mut Session<'_, '_, Self>, byte: u8) -> Result<(), Error> {
        let budget = if byte == analyte_framing::astm::ENQ {
            self.reply_wait
        } else {
            self.frame_wait
        };
        let reply = Reply::new(s.chunk_at(), budget)?;
        self.link_reply = Some(reply);
        if byte == analyte_framing::astm::ENQ {
            let room =
                reply::admit(s.store, s.machine.machine(), self.admission, Some(reply)).await?;
            let actions = self.dialog.step(s.elapsed(), Event::Capacity(room))?;
            s.actions.extend(actions);
        }
        let actions = self.dialog.step(s.elapsed(), Event::Byte(byte))?;
        s.actions.extend(actions);
        Ok(())
    }
}

impl Protocol for Host {
    type Settings = RecordStack;
    type Action = Action;
    type Error = Error;

    fn journal_deadline(
        &self,
        s: &Session<'_, '_, Self>,
        worker: Instant,
    ) -> Result<Instant, Error> {
        let reply = Reply::new(s.chunk_at(), self.frame_wait.min(self.reply_wait))?;
        Ok(reply::storage_deadline(Some(reply), worker))
    }

    async fn journal_refused(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        s.machine.machine().status.record_failed();
        if self.dialog.uncommitted_reply_needed(bytes) {
            let reply = Reply::new(s.chunk_at(), self.frame_wait.min(self.reply_wait))?;
            reply::write(s.conn, &[analyte_framing::astm::NAK], Some(reply)).await?;
        }
        Ok(())
    }

    fn deadline(&self, s: &Session<'_, '_, Self>) -> Result<Option<Duration>, Error> {
        let reply = self.reply.as_ref().map(|(_, until)| {
            s.elapsed()
                .saturating_add(until.saturating_duration_since(Instant::now()))
        });
        Ok(match (self.dialog.next_deadline(), reply) {
            (Some(dialog), Some(reply)) => Some(dialog.min(reply)),
            (dialog, reply) => dialog.or(reply),
        })
    }

    /// A waiting query reply goes out once the link is neutral, and only
    /// while it is fresh; a stale one is dropped, never sent late.
    async fn idle(&mut self, s: &mut Session<'_, '_, Self>) -> Result<Flow, Error> {
        if self.dialog.next_deadline().is_none()
            && let Some((records, until)) = self.reply.take()
            && Instant::now() < until
        {
            let actions = self.dialog.step(s.elapsed(), Event::Send(records))?;
            s.actions.extend(actions);
        }
        if self
            .reply
            .as_ref()
            .is_some_and(|(_, until)| Instant::now() >= *until)
        {
            self.reply = None;
        }
        Ok(Flow::Continue)
    }

    async fn input(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        input: HostInput,
    ) -> Result<Flow, Error> {
        self.link_reply = None;
        let event = match input {
            HostInput::Opened | HostInput::Chunk => return Ok(Flow::Continue),
            HostInput::Byte(byte) => {
                self.byte(s, byte).await?;
                return Ok(Flow::Continue);
            }
            HostInput::Tick => Event::Tick,
            HostInput::Disconnected => Event::Disconnected,
        };
        let actions = self.dialog.step(s.elapsed(), event)?;
        s.actions.extend(actions);
        Ok(Flow::Continue)
    }

    async fn effect(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        action: Action,
    ) -> Result<Flow, Error> {
        let status = &s.machine.machine().status;
        match action {
            Action::Write(bytes) => {
                if bytes == [analyte_framing::astm::ACK]
                    && self.link_reply.is_some_and(Reply::storage_expired)
                {
                    // A duplicate can produce an ACK without a Store action.
                    // Its record-only chunk still had to enter custody in time.
                    status.record_failed();
                    s.failures.keep(Error::CommitDeadline);
                    reply::write(s.conn, &[analyte_framing::astm::NAK], self.link_reply).await?;
                    return Ok(Flow::Stop);
                }
                if let Some(at) = reply::write(s.conn, &bytes, self.link_reply).await? {
                    self.dialog
                        .receive_ack_written(at.saturating_duration_since(s.started()))?;
                }
            }
            // The runner already committed the chunk holding this frame.
            Action::Store(id, _, _) => {
                let event = if self.link_reply.is_some_and(Reply::storage_expired) {
                    Event::StoreFailed(id)
                } else {
                    Event::Stored(id)
                };
                let actions = self.dialog.step(s.elapsed(), event)?;
                s.actions.extend(actions);
            }
            Action::Record(record) => {
                self.query |= analyte_astm::starts_query(&record);
            }
            Action::Ended(End::Normal) => {
                status.recorded();
                if std::mem::take(&mut self.query) {
                    let until = Instant::now()
                        .checked_add(self.reply_wait)
                        .ok_or(Error::QueryDeadlineOverflow)?;
                    self.reply = Some((query_error(), until));
                }
            }
            Action::Ended(End::Abort | End::Timeout | End::Interrupt | End::Incomplete)
            | Action::Conflict(_)
            | Action::Rejected(_, _)
            | Action::UnexpectedFrame(_) => {
                self.query = false;
                status.record_failed();
            }
            // A reply attempt is never repeated, whatever its outcome.
            Action::Sent(_) | Action::Deadline(_) => {}
            Action::StoreFailed(_) => return Err(Error::CommitDeadline),
            Action::LimitReached => {
                status.record_failed();
                return Err(Error::ResourceLimitRefusedTransfer);
            }
            Action::Refused(error) => return Err(error.into()),
        }
        Ok(Flow::Continue)
    }

    async fn close(
        &mut self,
        _s: &mut Session<'_, '_, Self>,
        _result: &mut Result<(), Error>,
    ) -> Result<(), Error> {
        Ok(())
    }
}

/// The standard's answer to a query the host cannot answer now: a header and
/// a terminator with code Q, "error in last request for information"
/// (LIS02-A2 12.3); it ends the request without claiming there is nothing.
fn query_error() -> Vec<Vec<u8>> {
    let timestamp = jiff::Timestamp::now()
        .strftime("%Y%m%d%H%M%S%z")
        .to_string();
    analyte_astm::encode_order_envelope(
        "",
        &timestamp,
        Vec::new(),
        analyte_astm::OrderTermination::QueryError,
    )
}
