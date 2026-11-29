//! Drives LAW connections using dialog actions and durable store calls.
use crate::machine::hl7::orders::response::{Profile, response_metadata};
pub(crate) mod policy;
use super::connection_input::Input;
use super::driver::{self, Context, Effects, Flow};
use crate::machine::hooks::Pause;
pub(crate) mod custody;
mod error;
pub(crate) mod orders;
pub(crate) mod settings;
use analyte_dialog::law::outcome::Code as LawEnd;
pub(crate) use error::Error;
// A stored parking reason; `receive::bytes` pins its spelling.
pub(crate) const INTERRUPTED_REASON: &str =
    "LAW receipt processing interrupted before commit confirmation";
pub(super) mod independent;
use crate::intake;
use analyte_dialog::law::{self as protocol, Action, Dialog, Event, Interpretation, Link};
use analyte_model::ReceiptId;
use analyte_store::Handle;
use orders::{LawOrderLink, Reply};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};
use tokio::sync::{oneshot, watch};

/// A LAW host effect; unconsumed bytes return to the input queue instead.
enum Effect {
    Store(protocol::ExchangeId, Vec<u8>),
    Query(protocol::ExchangeId, analyte_hl7::Message, Duration),
    WorkResponse(protocol::ExchangeId, analyte_hl7::Message),
    Interpret(protocol::ExchangeId),
    Parked(protocol::ExchangeId, protocol::Failure),
    ResponseNeeded(protocol::ExchangeId),
    Write(analyte_dialog::Write),
    WorkIssued,
    Done,
    Rejected(analyte_framing::hl7::Error, Vec<u8>),
    Uncommitted(Vec<u8>),
    Refused(protocol::Error),
    Deadline,
}
impl TryFrom<Action> for Effect {
    type Error = u8;
    fn try_from(action: Action) -> Result<Self, u8> {
        Ok(match action {
            Action::Unconsumed(byte) => return Err(byte),
            Action::Store(a, b) => Self::Store(a, b),
            Action::Query(a, b, c) => Self::Query(a, b, c),
            Action::WorkResponse(a, b) => Self::WorkResponse(a, b),
            Action::Interpret(a) => Self::Interpret(a),
            Action::Parked(a, b) => Self::Parked(a, b),
            Action::ResponseNeeded(a) => Self::ResponseNeeded(a),
            Action::Write(a) => Self::Write(a),
            Action::WorkIssued => Self::WorkIssued,
            Action::Done => Self::Done,
            Action::Rejected(a, b) => Self::Rejected(a, b),
            Action::Uncommitted(_, raw) => Self::Uncommitted(raw),
            Action::Refused(a) => Self::Refused(a),
            Action::Deadline(_) => Self::Deadline,
        })
    }
}

pub(super) async fn session(
    machine: &intake::ConnectionEvidence<'_>,
    settings: &analyte_config::LawStack,
    store: &Handle,
    conn: &mut analyte_transport::Connection,
    stop: watch::Receiver<bool>,
) -> Result<(), Error> {
    session_with_outbound(machine, settings, store, conn, stop, None).await
}
async fn session_with_outbound(
    machine: &intake::ConnectionEvidence<'_>,
    settings: &analyte_config::LawStack,
    store: &Handle,
    conn: &mut analyte_transport::Connection,
    stop: watch::Receiver<bool>,
    outbound: Option<&tokio::sync::mpsc::Sender<independent::Work>>,
) -> Result<(), Error> {
    let mut orders = LawOrderLink::new()?;
    driver::run(
        || {
            let mut host = Host::open(machine, settings, store, &mut orders, Mode::inbound())?;
            host.outbound = outbound;
            Ok(host)
        },
        Context { conn, stop },
    )
    .await
}

#[derive(Clone, Copy)]
enum Custody {
    Idle,
    Storing(protocol::ExchangeId, ReceiptId),
    Stored(protocol::ExchangeId, ReceiptId),
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Active,
    Stopped,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Completion {
    Pending,
    Complete,
}

/// Owns side effects and reservation cleanup. A cancelled store request may still commit;
/// the dialog cannot accept it or issue an ACK until its completion is driven explicitly.
struct Host<'a, 'm> {
    machine: &'a intake::ConnectionEvidence<'m>,
    settings: &'a analyte_config::LawStack,
    link: Link,
    store: &'a Handle,
    orders: &'a mut LawOrderLink,
    dialog: Dialog,
    mode: Mode<'a>,
    start: Instant,
    custody: Custody,
    ready: Option<oneshot::Sender<()>>,
    outbound: Option<&'a tokio::sync::mpsc::Sender<independent::Work>>,
    run: Run,
    completion: Completion,
    input_evidence: super::connection_input::Custody,
}
impl<'a, 'm> Host<'a, 'm> {
    fn open(
        machine: &'a intake::ConnectionEvidence<'m>,
        settings: &'a analyte_config::LawStack,
        store: &'a Handle,
        orders: &'a mut LawOrderLink,
        mode: Mode<'a>,
    ) -> Result<Self, Error> {
        let link = match mode {
            Mode::Inbound { .. } => Link::Inbound,
            Mode::Outbound(_) => Link::WorkResponse,
        };
        Ok(Self {
            machine,
            settings,
            link,
            store,
            orders,
            mode,
            dialog: settings::dialog(
                settings,
                machine.machine().snapshot.effective().site(),
                link,
            )?,
            start: Instant::now(),
            custody: Custody::Idle,
            ready: None,
            outbound: None,
            run: Run::Active,
            completion: Completion::Pending,
            input_evidence: super::connection_input::Custody::default(),
        })
    }
    fn absolute(&self, until: Duration) -> Result<Instant, Error> {
        self.start
            .checked_add(until)
            .ok_or_else(|| Error::ConnectionDeadlineOverflow)
    }
    fn receipt(&self, token: protocol::ExchangeId) -> Result<ReceiptId, Error> {
        match self.custody {
            Custody::Storing(expected, id) | Custody::Stored(expected, id) if expected == token => {
                Ok(id)
            }
            Custody::Idle | Custody::Storing(..) | Custody::Stored(..) => {
                Err(Error::ReceiptCorrelationMissing)
            }
        }
    }
    async fn transition(
        &mut self,
        event: Event<'_>,
        host: &mut Context<'_>,
    ) -> Result<Flow, Error> {
        let actions = self.dialog.step(self.start.elapsed(), event)?;
        self.apply(actions, host).await
    }
    /// LAW keeps no deferred failure: custody effects return their error at once.
    async fn apply(&mut self, actions: Vec<Action>, host: &mut Context<'_>) -> Result<Flow, Error> {
        let mut actions: VecDeque<_> = actions.into();
        while let Some(action) = actions.pop_front() {
            let end = self
                .dialog
                .next_deadline()
                .map(|until| self.absolute(until))
                .transpose()?;
            let mut stop = host.stop.clone();
            let action = match Effect::try_from(action) {
                Ok(effect) => effect,
                Err(_byte) => {
                    self.input_evidence.replay_last();
                    continue;
                }
            };
            let protects_raw = matches!(
                &action,
                Effect::Store(..) | Effect::Rejected(..) | Effect::Uncommitted(..)
            );
            let timeout_reason = if matches!(&action, Effect::Write(..)) {
                error::DeadlineReason::Write
            } else {
                error::DeadlineReason::Effect
            };
            let operation = async {
                match end {
                    Some(end) if !protects_raw => {
                        tokio::time::timeout_at(end.into(), self.effect(action, host))
                            .await
                            .map_err(|source| Error::Deadline {
                                reason: timeout_reason,
                                source,
                            })?
                    }
                    // Custody uses bounded store deadlines, even after the wire budget expires.
                    Some(_) | None => self.effect(action, host).await,
                }
            };
            let effects = if protects_raw {
                operation.await?
            } else {
                tokio::select! {
                biased;
                    _ = async { let _ = stop.wait_for(|&stopped| stopped).await; } => {
                        self.run = Run::Stopped;
                        return Ok(Flow::Stop);
                    },
                    result = operation => result?,
                }
            };
            actions.extend(effects);
        }
        // A committed-pause stop inside an effect still lets the queue finish.
        Ok(if self.run == Run::Stopped {
            Flow::Stop
        } else {
            Flow::Continue
        })
    }
    async fn effect(
        &mut self,
        action: Effect,
        host: &mut Context<'_>,
    ) -> Result<Vec<Action>, Error> {
        let machine = self.machine.machine();
        let event = match action {
            Effect::Store(token, raw) => {
                let id = ReceiptId::new();
                self.custody = Custody::Storing(token, id);

                machine
                    .hooks
                    .pause(Pause::LawPrecommit, &mut host.stop)
                    .await
                    .map_err(Error::from)?;

                crate::machine::receive::custody::store_before_ack(
                    machine,
                    intake::receive(self.store, self.machine, id, raw),
                )
                .await?;
                self.custody = Custody::Stored(token, id);

                if machine.hooks.enabled(Pause::LawCommitted) {
                    let mut stop = host.stop.clone();
                    tokio::select! {
                    biased;
                            _ = async { let _ = stop.wait_for(|&stopped| stopped).await; } => {
                                self.run = Run::Stopped;
                                return Ok(Vec::new());
                            },
                            result = machine.hooks.pause(Pause::LawCommitted, &mut host.stop) => result.map_err(Error::from)?,
                        }
                }
                Event::Stored(token)
            }
            Effect::Query(token, message, started) => {
                return self.answer_query(token, message, started, host).await;
            }
            Effect::WorkResponse(token, message) => {
                let receipt = self.receipt(token)?;
                note_site_zone(self.store, machine, &message, receipt).await?;
                self.orders
                    .orl(self.store, machine, &message, receipt)
                    .await?;
                Event::Complete(token)
            }
            Effect::Interpret(token) => {
                return self.interpret_receipt(token).await;
            }
            Effect::Parked(token, reason) => return self.park_failure(token, reason).await,
            Effect::ResponseNeeded(token) => {
                let metadata = response_metadata(Profile::Law);
                return Ok(self.dialog.step(
                    self.start.elapsed(),
                    Event::Respond(token, metadata.response()?),
                )?);
            }
            Effect::Write(write) => self.write_response(write, host).await?,
            Effect::WorkIssued => {
                self.orders.issued(Duration::from_millis(u64::from(
                    self.settings.policy().response_ms(),
                )))?;
                if self.link == Link::WorkResponse {
                    let until = self
                        .orders
                        .due()
                        .ok_or(Error::MissingResponseDeadline)?
                        .saturating_duration_since(self.start);
                    return Ok(self
                        .dialog
                        .step(self.start.elapsed(), Event::WorkDeadline(until))?);
                }
                return Ok(Vec::new());
            }
            Effect::Done => {
                self.complete_response(host).await?;
                return Ok(Vec::new());
            }
            Effect::Uncommitted(raw) => {
                if !matches!(self.custody, Custody::Stored(..)) {
                    intake::park_bytes(self.store, self.machine, raw, INTERRUPTED_REASON).await?;
                }
                return Ok(Vec::new());
            }
            Effect::Rejected(error, raw) => {
                intake::park_bytes(self.store, self.machine, raw, &error.to_string()).await?;
                return Ok(Vec::new());
            }
            Effect::Refused(error) => return Err(error.into()),
            Effect::Deadline => return Ok(Vec::new()),
        };
        Ok(self.dialog.step(self.start.elapsed(), event)?)
    }
    async fn complete_response(&mut self, host: &mut Context<'_>) -> Result<(), Error> {
        self.completion = Completion::Complete;
        self.custody = Custody::Idle;
        if self.ready.is_some() {
            self.machine
                .machine()
                .hooks
                .pause(Pause::LawRsp, &mut host.stop)
                .await
                .map_err(Error::from)?;
        }
        if let Some(ready) = self.ready.take() {
            let _ = ready.send(());
        }
        Ok(())
    }
    async fn answer_query(
        &mut self,
        token: protocol::ExchangeId,
        message: analyte_hl7::Message,
        started: Duration,
        host: &mut Context<'_>,
    ) -> Result<Vec<Action>, Error> {
        note_site_zone(
            self.store,
            self.machine.machine(),
            &message,
            self.receipt(token)?,
        )
        .await?;
        let mut reply = self
            .orders
            .answer(
                self.store,
                self.machine.machine(),
                self.settings,
                &message,
                self.receipt(token)?,
                self.absolute(started)?,
            )
            .await?;
        let due = self
            .orders
            .due()
            .map(|until| until.saturating_duration_since(self.start));
        if let (Reply::Followup { response, work }, Some(sender)) = (&reply, self.outbound) {
            let (notify, wait) = oneshot::channel();
            let pending = independent::Work {
                orders: std::mem::replace(self.orders, LawOrderLink::new()?),
                message: work.clone(),
                ready: wait,
            };
            if let Err(error) = sender.try_send(pending) {
                *self.orders = error.into_inner().orders;
                return Err(Error::OutboundQueueUnavailable);
            }
            self.ready = Some(notify);

            self.machine
                .machine()
                .hooks
                .pause(Pause::LawHandover, &mut host.stop)
                .await
                .map_err(Error::from)?;

            reply = Reply::Response(response.clone());
        }
        Ok(self
            .dialog
            .step(self.start.elapsed(), Event::Reply(token, &reply, due))?)
    }
    async fn interpret_receipt(
        &mut self,
        token: protocol::ExchangeId,
    ) -> Result<Vec<Action>, Error> {
        let (outcome, diagnosis) = intake::interpret_with_location(
            self.store,
            self.machine.machine(),
            self.receipt(token)?,
        )
        .await?;
        // LAW keeps its own acknowledgment rules (IHE LAW LAB-29); only the
        // location is used here, never the HL7 held-upload rule.
        let location = diagnosis.location;
        let detail = analyte_hl7::location_error(location.as_ref(), b"", b"");
        let location = location.as_ref().map(|_| protocol::Location {
            segment: detail.segment,
            occurrence: detail.occurrence,
            field: detail.field,
        });
        let interpreted = match outcome {
            intake::InterpretationOutcome::Accepted => Interpretation::Accepted,
            intake::InterpretationOutcome::WorkConflict(location) => {
                Interpretation::WorkConflict(protocol::Location {
                    segment: location.segment,
                    occurrence: location.occurrence,
                    field: location.field,
                })
            }
            intake::InterpretationOutcome::Conflict => Interpretation::Conflict,
            intake::InterpretationOutcome::Failed => Interpretation::Failed(location),
        };
        Ok(self
            .dialog
            .step(self.start.elapsed(), Event::Interpreted(token, interpreted))?)
    }
    async fn park_failure(
        &self,
        token: protocol::ExchangeId,
        reason: protocol::Failure,
    ) -> Result<Vec<Action>, Error> {
        intake::failed_reading(
            self.store,
            self.machine.machine(),
            self.receipt(token)?,
            &reason.to_string(),
        )
        .await?;
        Ok(Vec::new())
    }
    async fn write_response(
        &mut self,
        write: analyte_dialog::Write,
        host: &mut Context<'_>,
    ) -> Result<Event<'static>, Error> {
        let until = write.until.ok_or(protocol::Error::Stale)?;
        crate::machine::receive::custody::write(
            host.conn,
            &write.bytes,
            crate::machine::receive::custody::WriteDeadline::At(self.absolute(until)?),
        )
        .await?;
        Ok(Event::Written)
    }
    async fn feed(&mut self, bytes: Vec<u8>, host: &mut Context<'_>) -> Result<(), Error> {
        self.input_evidence.begin(&bytes);
        while let Some(byte) = self.input_evidence.next() {
            if self.transition(Event::Byte(byte), host).await? == Flow::Stop {
                return Ok(());
            }
        }

        self.machine
            .machine()
            .hooks
            .pause(Pause::InputProcessed, &mut host.stop)
            .await
            .map_err(Error::from)?;

        self.input_evidence.complete();
        Ok(())
    }
    async fn finish(&mut self) -> Result<(), Error> {
        for action in self
            .dialog
            .step(self.start.elapsed(), Event::Disconnected)?
        {
            match action {
                Action::Rejected(error, raw) => {
                    intake::park_bytes(self.store, self.machine, raw, &error.to_string()).await?;
                }
                Action::Uncommitted(_, raw) if !matches!(self.custody, Custody::Stored(..)) => {
                    intake::park_bytes(self.store, self.machine, raw, INTERRUPTED_REASON).await?;
                }
                Action::Store(..)
                | Action::Query(..)
                | Action::WorkResponse(..)
                | Action::Interpret(..)
                | Action::Parked(..)
                | Action::ResponseNeeded(..)
                | Action::Write(..)
                | Action::WorkIssued
                | Action::Done
                | Action::Uncommitted(..)
                | Action::Unconsumed(_)
                | Action::Refused(_)
                | Action::Deadline(_) => {}
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) enum Mode<'a> {
    Inbound { opened: bool, next_idle: Instant },
    Outbound(&'a analyte_hl7::Message),
}
impl Mode<'_> {
    pub(super) fn inbound() -> Self {
        Self::Inbound {
            opened: false,
            next_idle: Instant::now(),
        }
    }
}
impl Effects for Host<'_, '_> {
    type Error = Error;
    fn wait(&self) -> Result<Option<Duration>, Error> {
        let until = match self.mode {
            Mode::Outbound(_) => self.orders.due().ok_or(Error::OutboundDeadlineAbsent)?,
            Mode::Inbound { next_idle, .. } => {
                let dialog = self
                    .dialog
                    .next_deadline()
                    .map(|until| self.absolute(until))
                    .transpose()?;
                [Some(next_idle), self.orders.due(), dialog]
                    .into_iter()
                    .flatten()
                    .min()
                    .ok_or(Error::ConnectionDeadlineOverflow)?
            }
        };
        Ok(Some(until.saturating_duration_since(Instant::now())))
    }
    fn receive_error(&self, error: analyte_transport::Error) -> Result<Input, Error> {
        match (self.mode, error) {
            (Mode::Inbound { .. }, analyte_transport::Error::Deadline(_)) => Ok(Input::Tick),
            (Mode::Inbound { .. } | Mode::Outbound(_), error) => Err(error.into()),
        }
    }
    async fn input(&mut self, host: &mut Context<'_>, input: Input) -> Result<Flow, Error> {
        match input {
            Input::Tick => self.tick(host).await?,
            Input::Opened { .. } => match &mut self.mode {
                Mode::Inbound { opened, .. } => *opened = true,
                Mode::Outbound(message) => {
                    let message = *message;
                    let until = self
                        .orders
                        .due()
                        .ok_or(Error::OutboundDeadlineAbsent)?
                        .saturating_duration_since(self.start);
                    self.transition(Event::Send(message, until), host).await?;
                }
            },
            Input::Bytes { bytes, .. } => self.feed(bytes, host).await?,
            Input::Closed(reason) => match (self.mode, reason) {
                (Mode::Inbound { .. }, _) => return Ok(Flow::Stop),
                (Mode::Outbound(_), None) => return Err(Error::PeerClosedBeforeOrl),
                (Mode::Outbound(_), Some(_)) => return Err(Error::IndependentPeerDisconnected),
            },
            Input::Failed(reason) => match self.mode {
                Mode::Inbound { .. } => {
                    tracing::warn!(machine=self.machine.machine().id.as_str(),error_kind=?reason,"LAW transport attempt failed");
                }
                Mode::Outbound(_) => return Err(Error::TransportFailed(reason)),
            },
        }
        Ok(
            if self.run == Run::Stopped
                || matches!(self.mode, Mode::Outbound(_)) && self.completion == Completion::Complete
            {
                Flow::Stop
            } else {
                Flow::Continue
            },
        )
    }
    async fn close(
        &mut self,
        _host: &mut Context<'_>,
        result: &mut Result<(), Error>,
    ) -> Result<(), Error> {
        let retained = self.input_evidence.retain(self.store, self.machine).await;
        crate::machine::receive::custody::retain_cleanup(result, retained.map_err(Into::into));
        let finished = self.finish().await;
        let cleanup = match self.mode {
            Mode::Inbound { .. } => self
                .orders
                .close(
                    self.store,
                    if result.is_err() {
                        LawEnd::SessionError.as_str()
                    } else {
                        LawEnd::Disconnect.as_str()
                    },
                )
                .await
                .map_err(Into::into),
            Mode::Outbound(_) => Ok(()),
        };
        crate::machine::receive::custody::retain_cleanup(result, finished);
        cleanup
    }
}
impl Host<'_, '_> {
    async fn tick(&mut self, host: &mut Context<'_>) -> Result<(), Error> {
        let now = Instant::now();
        match self.mode {
            Mode::Outbound(_) => {
                let until = self.orders.due().ok_or(Error::OutboundDeadlineAbsent)?;
                tokio::time::timeout_at(until.into(), std::future::pending::<()>())
                    .await
                    .map_err(Error::IndependentTransactionDeadline)?;
            }
            Mode::Inbound { opened, next_idle } => {
                if self.orders.due().is_some_and(|due| now >= due) {
                    self.orders.tick(self.store).await?;
                } else if self
                    .dialog
                    .next_deadline()
                    .is_some_and(|due| self.start.elapsed() >= due)
                {
                    self.transition(Event::Tick, host).await?;
                } else if now >= next_idle {
                    let next_idle = now
                        .checked_add(Duration::from_millis(100))
                        .ok_or(Error::ConnectionDeadlineOverflow)?;
                    self.mode = Mode::Inbound { opened, next_idle };
                    if self.outbound.is_none() && opened && !self.dialog.receiving() {
                        let mut stop = host.stop.clone();
                        let outgoing = tokio::select! {
                            biased;
                            _ = async { let _ = stop.wait_for(|&stopped| stopped).await; } => { self.run = Run::Stopped; return Ok(()); },
                            result = self.orders.idle(self.store,
                                self.machine.machine(),
                                self.settings) => match result {
                                Ok(message) => message,
                                Err(error) => {
                                    self.orders.close(self.store, LawEnd::IdleAdmissionFailed.as_str()).await?;
                                    tracing::error!(machine=self.machine.machine().id.as_str(),
                                        error_kind=%error,
                                        "LAW idle admission stopped; no command retried");
                                    None
                                }
                            },
                        };
                        if let Some(message) = outgoing {
                            let until = self
                                .orders
                                .due()
                                .ok_or(Error::OutgoingDeadlineAbsent)?
                                .saturating_duration_since(self.start);
                            self.transition(Event::Send(&message, until), host).await?;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Writes an operator-visible audit note when a LAW query or order reply carried
/// an MSH-7 without an offset and it was read in the site's time zone. These
/// exchanges have no interpretation record, so the audit names their receipt.
pub(crate) async fn note_site_zone(
    store: &Handle,
    machine: &crate::installation::config::Machine,
    message: &analyte_hl7::Message,
    receipt: ReceiptId,
) -> Result<(), error::OrderError> {
    use crate::machine::interpretation::departure_evidence::{EvidenceError, site_zone_note};
    let Some(header) = analyte_hl7::law::site_zone_header_time(message) else {
        return Ok(());
    };
    let note = site_zone_note(machine, header, message.raw())?;
    let audit = analyte_store::Audit {
        actor: machine.id.clone(),
        action: note.rule,
        targets: vec![
            analyte_model::Identifier::new(&uuid::Uuid::from(receipt).to_string())
                .map_err(EvidenceError::from)?,
        ],
        time: jiff::Timestamp::now().as_second(),
        reason: analyte_model::Reason::new(note.source.as_str()).map_err(EvidenceError::from)?,
    };
    store
        .request::<_, analyte_store::OrderError>(crate::deadline()?, move |store| {
            store
                .audit(&audit)
                .map_err(analyte_store::OrderError::Storage)
        })
        .await?;
    Ok(())
}
