//! Receives VIDAS uploads using configured checksum, suffix and timer rules.
use super::driver::{Flow, HostInput, Protocol, Session};
use crate::intake;
use crate::machine::receive::custody::{self, ms};
mod error;
pub(crate) mod orders;
mod outcome;
pub(in crate::machine) mod recording;
pub(crate) mod settings;
use analyte_config::VidasStack;
use analyte_dialog::vidas::{Action, Config as DialogConfig, Dialog, Event};
use analyte_framing::vidas::Config;
use analyte_model::ReceiptId;
use analyte_store::Handle;
pub(crate) use error::Error;
use std::time::{Duration, Instant};

// Parking reasons are stored text; `receive::bytes` pins their spellings.
pub(crate) const SUFFIX_REASON: &str = "VIDAS control suffix mismatch";
pub(crate) const INCOMPLETE_REASON: &str =
    "VIDAS transfer incomplete or refused; retained transport journal requires reconciliation";
pub(crate) fn framing_reason(error: &analyte_framing::vidas::Error) -> String {
    format!("VIDAS framing: {error}")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Opening,
    Idle,
    Transferring,
}

/// Dialog, decoder and order work for one connection.
pub(super) struct Host<'a> {
    work: crate::orders::sending::Work<
        'a,
        analyte_config::VidasOrders,
        Vec<analyte_vidas::syntax::Message>,
    >,
    dialog: Dialog,
    phase: Phase,
    config: Config,
    policy: DialogConfig,
}

impl<'a> Host<'a> {
    pub(super) fn open(settings: &'a VidasStack) -> Result<Self, Error> {
        let config = settings::framing(settings)?;
        let policy = settings::dialog(settings);
        let dialog = Dialog::upload(config.clone(), policy.clone())?;
        Ok(Self {
            work: crate::orders::sending::Work::new(settings.orders().filter(|o| o.send_ahead()))
                .map_err(crate::orders::OrderError::from)?,
            dialog,
            phase: Phase::Opening,
            config,
            policy,
        })
    }
    /// Replaces the dialog with a download and returns its opening actions.
    fn start_download(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        requests: &[analyte_vidas::syntax::Message],
    ) -> Result<Vec<Action>, Error> {
        self.dialog = Dialog::download_batch(self.config.clone(), self.policy.clone(), requests)?;
        s.restart_clock();
        self.phase = Phase::Transferring;
        Ok(self.dialog.start())
    }
    /// Steps one byte; a framing failure parks the byte and ends the session.
    async fn byte(&mut self, s: &Session<'_, '_, Self>, byte: u8) -> Result<Vec<Action>, Error> {
        match self.dialog.step(s.elapsed(), Event::Byte(byte)) {
            Ok(actions) => Ok(actions),
            Err(analyte_dialog::vidas::Error::Framing(error)) => {
                let suffix = error == analyte_framing::vidas::Error::ControlSuffix;
                let reason = if suffix {
                    SUFFIX_REASON.to_owned()
                } else {
                    framing_reason(&error)
                };
                let parked = intake::park_bytes(s.store, s.machine, vec![byte], &reason).await;
                let cause = if suffix {
                    Error::ControlSuffixMismatch
                } else {
                    error.into()
                };
                // A failed park keeps the framing failure as the session's cause.
                Err(match parked {
                    Ok(()) => cause,
                    Err(effect) => custody::effect_failure(Some(cause), effect.into()),
                })
            }
            Err(error) => Err(error.into()),
        }
    }
    /// Stores an upload before the dialog may acknowledge it. A failed store
    /// is kept until the dialog's own park has run.
    async fn store_packet(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        raw: &[u8],
    ) -> Result<(), Error> {
        let id = ReceiptId::new();
        let operation = store_upload(s.store, s.machine, id, raw);
        let result = custody::store_before_ack(s.machine.machine(), operation).await;
        self.complete_commit(s, result)
    }

    fn complete_commit(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        result: Result<(), custody::StoreWaitError<intake::Error>>,
    ) -> Result<(), Error> {
        match result {
            Ok(()) => {
                // The dialog expired its own commit deadline before accepting completion.
                s.actions
                    .extend(self.dialog.step(s.elapsed(), Event::Stored)?);
            }
            Err(error) => {
                s.actions
                    .extend(self.dialog.step(s.elapsed(), Event::StoreFailed)?);
                s.failures.keep(error.into());
            }
        }
        Ok(())
    }
}

impl Protocol for Host<'_> {
    type Settings = VidasStack;
    type Action = Action;
    type Error = Error;
    fn deadline(&self, s: &Session<'_, '_, Self>) -> Result<Option<Duration>, Error> {
        match self.phase {
            Phase::Idle
                if s.settings
                    .orders()
                    .is_some_and(analyte_config::VidasOrders::send_ahead) =>
            {
                Ok(Some(
                    s.elapsed().saturating_add(
                        self.work
                            .next_poll()
                            .saturating_duration_since(Instant::now()),
                    ),
                ))
            }
            Phase::Opening | Phase::Idle => Ok(None),
            Phase::Transferring => self
                .dialog
                .next_deadline()
                .map(Some)
                .ok_or(Error::ActiveDialogHasNoDeadline),
        }
    }
    async fn idle(&mut self, s: &mut Session<'_, '_, Self>) -> Result<Flow, Error> {
        if self.phase == Phase::Idle
            && s.settings
                .orders()
                .is_some_and(analyte_config::VidasOrders::send_ahead)
            && let Some(request) = self.work.poll(s.machine, s.store, s.settings).await?
        {
            let started = self.start_download(s, &request)?;
            s.actions.extend(started);
        }
        Ok(Flow::Continue)
    }
    async fn input(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        input: HostInput,
    ) -> Result<Flow, Error> {
        match input {
            HostInput::Opened => self.phase = Phase::Idle,
            HostInput::Tick => {
                let actions = self.dialog.step(s.elapsed(), Event::Tick)?;
                s.actions.extend(actions);
            }
            HostInput::Disconnected => {
                let actions = self.dialog.step(s.elapsed(), Event::Disconnected)?;
                s.actions.extend(actions);
            }
            HostInput::Chunk => {}
            // Store runs before a merged ETX/EOT following it is fed.
            HostInput::Byte(byte) => s.actions.extend(self.byte(s, byte).await?),
        }
        Ok(Flow::Continue)
    }
    async fn effect(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        action: Action,
    ) -> Result<Flow, Error> {
        match action {
            Action::Write(bytes) => {
                let budget = ms(s.settings.policy().acknowledgment_ms);
                custody::write(s.conn, &bytes, custody::WriteDeadline::Within(budget)).await?;
            }
            Action::CheckReadiness { packet_bytes } => {
                self.phase = Phase::Transferring;
                let budget = ms(s.settings.policy().acknowledgment_ms);
                check_readiness(&mut self.dialog, s, packet_bytes, budget).await?;
            }
            Action::Store(packet) => self.store_packet(s, &packet.raw).await?,
            Action::RejectChecksum(raw) => {
                let reason = framing_reason(&analyte_framing::vidas::Error::Checksum);
                let operation = intake::park_bytes(s.store, s.machine, raw, &reason);
                let result = custody::store_before_ack(s.machine.machine(), operation).await;
                self.complete_commit(s, result)?;
            }
            Action::TimerArmed(_, _) | Action::TimerCancelled(_) => {}
            Action::Park => {
                // Kept before parking, so the park and its deadline stay
                // in the session's cause even when parking itself fails.
                s.failures.keep(Error::TransferUnreconciled {
                    expired: self.dialog.expired_timer(),
                });
                intake::park_bytes(s.store, s.machine, Vec::new(), INCOMPLETE_REASON).await?;
            }
            Action::UploadComplete => {
                self.dialog.restart_upload();
                s.restart_clock();
                self.phase = Phase::Idle;
            }
            Action::Close => match self.work.confirmed(s.store).await? {
                orders::Progress::DownloadFinished => {
                    self.dialog.restart_upload();
                    s.restart_clock();
                    self.phase = Phase::Idle;
                }
                orders::Progress::UploadRefused => s.stop_when_drained(),
            },
        }
        Ok(Flow::Continue)
    }
    async fn journal_refused(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        let budget = ms(s.settings.policy().acknowledgment_ms);
        refuse_unjournaled_enq(&self.dialog, s, bytes, budget).await
    }
    async fn close(
        &mut self,
        s: &mut Session<'_, '_, Self>,
        result: &mut Result<(), Error>,
    ) -> Result<(), Error> {
        self.work
            .close(s.store, outcome::session_end(s.trigger(), result).as_str())
            .await
            .map_err(Into::into)
    }
}

async fn check_readiness<P: Protocol<Action = Action, Error = Error>>(
    dialog: &mut Dialog,
    s: &mut Session<'_, '_, P>,
    packet_bytes: usize,
    budget: Duration,
) -> Result<(), Error> {
    // Admission is a snapshot. Every later custody write checks again.
    let result = async {
        let expected = packet_bytes
            .checked_add(s.machine.machine().snapshot.canonical().len())
            .ok_or(Error::AdmissionSizeOverflow)?;
        let deadline = crate::storage_deadline(Instant::now(), budget)?;
        s.store
            .read(deadline, move |store| store.admission(expected))
            .await?;
        Ok::<(), Error>(())
    }
    .await;
    let event = match result {
        Ok(()) => Event::Ready,
        Err(error) => {
            s.failures.keep(error);
            Event::NotReady
        }
    };
    s.actions.extend(dialog.step(s.elapsed(), event)?);
    Ok(())
}

async fn refuse_unjournaled_enq<P: Protocol<Error = Error>>(
    dialog: &Dialog,
    s: &mut Session<'_, '_, P>,
    bytes: &[u8],
    budget: Duration,
) -> Result<(), Error> {
    if let Some(reply) = dialog.unjournaled_enq_refusal(bytes) {
        custody::write(s.conn, &reply, custody::WriteDeadline::Within(budget)).await?;
    }
    Ok(())
}

async fn store_upload(
    store: &Handle,
    machine: &intake::ConnectionEvidence<'_>,
    id: ReceiptId,
    raw: &[u8],
) -> Result<(), intake::Error> {
    intake::receive(store, machine, id, raw.to_vec()).await?;
    intake::interpret(store, machine.machine(), id).await?;
    Ok(())
}
