//! Reads live page facts and requests graceful restart through the authenticated engine.
use super::super::engine::Engine;
use crate::admin::view::report::{Fact, Value};
use crate::admin::{Error, view::format::Moment};
use crate::installation::config::Program;
use analyte_model::{Identifier, Reason};
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// A terminal rendering of page facts, including details shown on hover.
#[derive(Default)]
pub(in crate::admin) struct Lines(Vec<String>);

impl Lines {
    pub(in crate::admin) fn push(&mut self, line: impl Into<String>) {
        self.0.push(line.into());
    }

    pub(in crate::admin) fn pair(&mut self, label: &str, value: impl std::fmt::Display) {
        self.push(format!("{label}: {value}"));
    }

    pub(in crate::admin) fn hover(&mut self, shown: &str, exact: &str) {
        self.push(with_exact(shown, exact));
    }

    pub(in crate::admin) fn time(&mut self, at: &Moment) {
        self.hover(&at.shown, &at.exact);
    }

    pub(in crate::admin) fn facts(&mut self, facts: &[Fact]) {
        for fact in facts {
            let plain = fact.value.plain();
            let exact = match &fact.value {
                Value::Code { exact, .. } => Some(exact.as_str()),
                Value::Status(status) => Some(status.exact.as_str()),
                Value::Time(Some(at)) => Some(at.exact.as_str()),
                Value::Link(link) => link.note,
                Value::Text(_) | Value::Time(None) | Value::Page { .. } => None,
            };
            let value = match exact {
                Some(exact) => with_exact(&plain, exact),
                None => plain,
            };
            self.pair(fact.term, value);
        }
    }

    pub(in crate::admin) fn extend(&mut self, lines: impl IntoIterator<Item = String>) {
        self.0.extend(lines);
    }

    pub(in crate::admin) fn response(self, status: StatusCode) -> Response {
        (status, Json(self.0)).into_response()
    }

    pub(in crate::admin) fn print(self) -> Result<(), Error> {
        Ok(self.write(&mut std::io::stdout().lock())?)
    }

    pub(in crate::admin) fn write(self, output: &mut impl std::io::Write) -> std::io::Result<()> {
        for line in self.0 {
            writeln!(output, "{}", safe_line(&line))?;
        }
        Ok(())
    }
}

fn with_exact(shown: &str, exact: &str) -> String {
    if exact.is_empty() || shown == exact {
        shown.to_owned()
    } else {
        format!("{shown} ({exact})")
    }
}

fn safe_line(line: &str) -> String {
    // A machine can supply text fields on these views. Keep control bytes
    // visible without letting them issue terminal commands or forge a line.
    let mut safe = String::with_capacity(line.len());
    for character in line.chars() {
        if character.is_control() {
            safe.extend(character.escape_debug());
        } else {
            safe.push(character);
        }
    }
    safe
}

pub(in crate::admin) async fn read(program: &Program, path: &str) -> Result<Lines, Error> {
    let (status, body) = Engine::proven(program).await?.get(path).await?;
    response_lines(status, &body)
}

pub(in crate::admin) async fn restart(
    program: &Program,
    actor: Identifier,
    reason: Reason,
) -> Result<Lines, Error> {
    let (status, body) = Engine::proven(program)
        .await?
        .post(
            "/command/restart",
            &crate::admin::setup::RestartRequest {
                actor: actor.into(),
                reason: reason.into(),
            },
            16_384,
        )
        .await?;
    response_lines(status, &body)
}

fn response_lines(status: u16, body: &[u8]) -> Result<Lines, Error> {
    let lines = serde_json::from_slice::<Vec<String>>(body);
    match (status, lines) {
        (200, Ok(lines)) => Ok(Lines(lines)),
        (_, Ok(lines)) => Err(Error::EngineReport(
            safe_line(&lines.join(" ")).into_boxed_str(),
        )),
        (200, Err(error)) => Err(super::super::engine::EngineError::Unreadable(error).into()),
        (_, Err(_)) => Err(super::super::engine::EngineError::Status(status).into()),
    }
}
