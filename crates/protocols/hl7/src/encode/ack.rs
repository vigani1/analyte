//! Parses and validates HL7 acknowledgment messages without custody decisions.
use crate::{AckCode, AckMode, Error, Message, Msh, Options, Version};

// YHLO LIS V1.1 §2.3.2, code 0.
pub(super) const MESSAGE_ACCEPTED: &[u8] = b"Message accepted";

/// Caller-reported processing state, with no implicit positive default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Responsibility {
    /// No durable responsibility accepted.
    NotStored,
    /// Bytes durably stored, interpretation unsuccessful or pending.
    Stored,
    /// Stored and successfully interpreted under the agreed profile.
    StoredAndInterpreted,
    /// Stored, and its interpretation durably held for an operator; the receiver
    /// has still accepted responsibility for the message (ADR 0010, 2026-11-26).
    StoredAndHeld,
}
/// Caller-supplied response identity; validated before use on the wire.
#[derive(Debug, Clone, Copy)]
pub struct Response<'a> {
    /// Host-generated MSH-10, used for replies with a separate identity.
    pub control_id: crate::ControlId<'a>,
    /// Response creation time, supplied by host.
    pub timestamp: &'a [u8],
}
/// Structured error rendering inputs; values are bounded and delimiter-safe.
#[derive(Debug, Clone, Copy)]
pub struct AckError<'a> {
    /// Segment with the error, e.g. MSH; empty only for [`Self::unlocated`].
    pub segment: &'a [u8],
    /// Segment occurrence, starting at one; zero only for an unlocated error.
    pub occurrence: u16,
    /// Field position, starting at one; zero only for an unlocated error.
    pub field: u16,
    /// HL7 table 0357 code.
    pub code: &'a [u8],
    /// Optional local application error identifier.
    pub application_code: &'a [u8],
}

impl<'a> AckError<'a> {
    /// Creates an error without an invented location (HL7 2.5.1 section 2.15.5.2).
    #[must_use]
    pub fn unlocated(code: &'a [u8], application_code: &'a [u8]) -> Self {
        Self {
            segment: b"",
            occurrence: 0,
            field: 0,
            code,
            application_code,
        }
    }
}
/// Builds a generic ACK only when requested; caller must choose the outcome explicitly.
/// Functional order/query responses belong to the later transaction layer.
/// # Errors
/// Rejects invalid control fields, unsafe positive codes, wrong modes and injected delimiters.
pub fn acknowledgment(
    message: &Message,
    response: Response<'_>,
    code: AckCode,
    responsibility: Responsibility,
    error: Option<AckError<'_>>,
    options: Options,
) -> Result<Option<Message>, Error> {
    acknowledgment_with_msh(
        Msh::new(message)?,
        response,
        code,
        responsibility,
        error,
        options,
        AckProfile::Base,
    )
}

/// Builds a categorized HL7 2.3.1 result ACK using YHLO LIS V1.1 §2.3.2.
///
/// # Errors
/// Rejects unsafe fields, unrecognized categories and unsafe positive codes.
pub fn categorized_result_acknowledgment(
    message: &Message,
    response: Response<'_>,
    code: AckCode,
    responsibility: Responsibility,
    error: Option<AckError<'_>>,
    options: Options,
) -> Result<Option<Message>, Error> {
    let msh = Msh::new(message)?;
    let profile = if msh.message_category().is_some() {
        AckProfile::CategorizedResult
    } else {
        AckProfile::Base
    };
    acknowledgment_with_msh(msh, response, code, responsibility, error, options, profile)
}

/// Builds a negative ACK from an already-read header, such as
/// [`Msh::unsupported_version`]; it never builds AA or CA.
/// # Errors
/// Refuses positive codes with [`Error::AckMode`], and otherwise fails as
/// [`acknowledgment`] does.
pub fn rejection(
    msh: Msh<'_>,
    response: Response<'_>,
    code: AckCode,
    responsibility: Responsibility,
    error: Option<AckError<'_>>,
    options: Options,
) -> Result<Option<Message>, Error> {
    if code.success() {
        return Err(Error::AckMode);
    }
    acknowledgment_with_msh(
        msh,
        response,
        code,
        responsibility,
        error,
        options,
        AckProfile::Base,
    )
}

/// Selects the identity length and wire-version policy owned by the ACK caller.
#[derive(Clone, Copy)]
pub(crate) enum AckProfile {
    /// General HL7 control constraints.
    Base,
    /// LAW's extended identities and compatible 2.5 version declarations.
    Law,
    /// HL7 2.3.1 result reply with echoed control ID and category.
    CategorizedResult,
}

/// Renders an ACK with an already-validated control view and explicit profile.
pub(crate) fn acknowledgment_with_msh(
    msh: Msh<'_>,
    response: Response<'_>,
    code: AckCode,
    responsibility: Responsibility,
    error: Option<AckError<'_>>,
    options: Options,
    profile: AckProfile,
) -> Result<Option<Message>, Error> {
    let control_limit = match profile {
        AckProfile::Base | AckProfile::CategorizedResult => {
            msh.version().require_rules()?.control_bytes
        }
        AckProfile::Law => 50,
    };
    if !ack_requested(msh, code, responsibility)? {
        return Ok(None);
    }
    let delimiters = msh.segment().delimiters;
    let safe = |raw: &[u8], field, maximum| -> Result<(), Error> {
        if matches!(profile, AckProfile::Law) && field == 10 {
            return crate::law::control_id(raw).map(|_| ());
        }
        if raw.len() > maximum
            || raw.iter().any(|b| {
                !b.is_ascii_graphic()
                    || delimiters.bytes().contains(b)
                    || delimiters.truncation == Some(*b)
            })
        {
            return Err(Error::Control {
                segment: "MSH",
                field,
            });
        }
        Ok(())
    };
    let correlated = matches!(profile, AckProfile::CategorizedResult);
    let control_id = if correlated {
        msh.control_id()
    } else {
        response.control_id.raw()
    };
    validate_response(msh, response, control_id, correlated, control_limit, safe)?;
    let field = delimiters.field;
    let component = delimiters.component;
    let mut raw = encode_ack_header(msh, response.timestamp, code, control_id, correlated);
    raw.extend_from_slice(b"\rMSA");
    raw.push(field);
    raw.extend_from_slice(code.wire());
    raw.push(field);
    raw.extend_from_slice(msh.control_id());
    if correlated {
        let outcome = if code == AckCode::Aa {
            b"0".as_slice()
        } else {
            error.map_or(crate::APPLICATION_INTERNAL_ERROR, |error| error.code)
        };
        raw.push(field);
        if code == AckCode::Aa {
            raw.extend_from_slice(MESSAGE_ACCEPTED);
        }
        raw.extend_from_slice(&[field; 3]);
        raw.extend_from_slice(outcome);
        raw.push(field);
    }
    raw.push(b'\r');
    if let Some(error) = error {
        encode_error(&mut raw, error, field, component, msh.version(), safe)?;
    }
    if raw.len() > options.limits.message_bytes {
        return Err(Error::Limit {
            kind: "ack bytes",
            segment: 0,
            field: 0,
        });
    }
    // Output always uses standard CR, regardless of a negotiated inbound tolerance.
    let parse = match profile {
        AckProfile::Base | AckProfile::CategorizedResult => Message::parse,
        AckProfile::Law => Message::parse_law,
    };
    parse(
        &raw,
        Options {
            terminator: crate::Terminator::Cr,
            ..options
        },
    )
    .map(Some)
}

fn encode_ack_header(
    msh: Msh<'_>,
    timestamp: &[u8],
    code: AckCode,
    control_id: &[u8],
    correlated: bool,
) -> Vec<u8> {
    let segment = msh.segment();
    let field = segment.delimiters.field;
    let get = |number| segment.field(number).map_or(&[][..], |f| f.raw());
    let message_type = encode_message_type(msh, segment.delimiters.component);
    let version = match msh.edition() {
        crate::views::Edition::Declared => get(12),
        crate::views::Edition::Fallback => msh.version().as_str().as_bytes(),
    };
    let application_request: &[u8] = if msh.version().paired_application_ack()
        && matches!(msh.mode(), AckMode::Enhanced { .. })
        && !code.accept()
    {
        b"NE"
    } else {
        b""
    };
    let mut raw = b"MSH".to_vec();
    for value in [
        get(2),
        get(5),
        get(6),
        get(3),
        get(4),
        timestamp,
        b"",
        &message_type,
        control_id,
        get(11),
        version,
        b"",
        b"",
        application_request,
        if correlated {
            get(16)
        } else {
            application_request
        },
        b"",
        get(18),
    ] {
        raw.push(field);
        raw.extend_from_slice(value);
    }
    if correlated {
        raw.extend_from_slice(&[field; 3]);
    }
    raw
}

fn validate_response(
    msh: Msh<'_>,
    response: Response<'_>,
    control_id: &[u8],
    correlated: bool,
    control_limit: usize,
    safe: impl Fn(&[u8], usize, usize) -> Result<(), Error>,
) -> Result<(), Error> {
    safe(control_id, 10, control_limit)?;
    safe(
        response.timestamp,
        7,
        if msh.version().uses_dtm() { 24 } else { 26 },
    )?;
    if !crate::datatypes::ts(&[response.timestamp]) {
        return Err(Error::Control {
            segment: "MSH",
            field: 7,
        });
    }
    if control_id.is_empty() || (!correlated && control_id == msh.control_id()) {
        return Err(Error::Control {
            segment: "MSH",
            field: 10,
        });
    }
    if response.timestamp.is_empty()
        || !response
            .timestamp
            .iter()
            .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-'))
    {
        return Err(Error::Control {
            segment: "MSH",
            field: 7,
        });
    }
    Ok(())
}

fn ack_requested(
    msh: Msh<'_>,
    code: AckCode,
    responsibility: Responsibility,
) -> Result<bool, Error> {
    match (code, responsibility) {
        (AckCode::Aa, Responsibility::StoredAndInterpreted | Responsibility::StoredAndHeld)
        | (
            AckCode::Ca,
            Responsibility::Stored
            | Responsibility::StoredAndInterpreted
            | Responsibility::StoredAndHeld,
        )
        | (
            AckCode::Ae | AckCode::Ar | AckCode::Ce | AckCode::Cr,
            Responsibility::NotStored
            | Responsibility::Stored
            | Responsibility::StoredAndInterpreted
            | Responsibility::StoredAndHeld,
        ) => {}
        (AckCode::Aa, Responsibility::NotStored | Responsibility::Stored)
        | (AckCode::Ca, Responsibility::NotStored) => return Err(Error::NotStored),
    }
    let requested = match msh.mode() {
        AckMode::Original => {
            if code.accept() {
                return Err(Error::AckMode);
            }
            true
        }
        AckMode::Enhanced {
            accept,
            application,
        } => {
            let condition = if code.accept() { accept } else { application };
            condition.is_some_and(|condition| condition.requests(code.success()))
        }
    };
    Ok(requested)
}

fn encode_error(
    raw: &mut Vec<u8>,
    error: AckError<'_>,
    field: u8,
    component: u8,
    version: Version,
    safe: impl Fn(&[u8], usize, usize) -> Result<(), Error>,
) -> Result<(), Error> {
    safe(error.segment, 0, 3)?;
    safe(error.code, 0, 3)?;
    safe(error.application_code, 0, 64)?;
    let unlocated = error.segment.is_empty() && error.occurrence == 0 && error.field == 0;
    if (!unlocated && (error.segment.len() != 3 || error.occurrence == 0 || error.field == 0))
        || error.code.is_empty()
    {
        return Err(Error::Control {
            segment: "ERR",
            field: 1,
        });
    }
    if error.code == b"0" || !crate::views::error_code(error.code, version) {
        return Err(Error::Control {
            segment: "ERR",
            field: 3,
        });
    }
    let mut location = Vec::new();
    if !unlocated {
        location.extend_from_slice(error.segment);
        location.push(component);
        location.extend_from_slice(error.occurrence.to_string().as_bytes());
        location.push(component);
        location.extend_from_slice(error.field.to_string().as_bytes());
    }
    raw.extend_from_slice(b"ERR");
    raw.push(field);
    match version.modern_error_layout() {
        false => {
            if unlocated {
                location.extend_from_slice(&[component, component]);
            }
            raw.extend_from_slice(&location);
            raw.push(component);
            raw.extend_from_slice(error.code);
        }
        true => {
            raw.push(field);
            raw.extend_from_slice(&location);
            raw.push(field);
            raw.extend_from_slice(error.code);
            raw.push(field);
            raw.push(b'E');
            raw.push(field);
            raw.extend_from_slice(error.application_code);
        }
    }
    raw.push(b'\r');
    Ok(())
}

fn encode_message_type(msh: Msh<'_>, component: u8) -> Vec<u8> {
    let mut message_type = b"ACK".to_vec();
    let trigger = msh.message_type().nth(1).unwrap_or_default();
    if !trigger.is_empty() {
        message_type.push(component);
        message_type.extend_from_slice(trigger);
    }
    if msh.version().ack_structure() {
        message_type.push(component);
        message_type.extend_from_slice(b"ACK");
    }
    message_type
}

/// Owns acknowledgment error details across asynchronous host completions.
#[derive(Debug)]
pub struct OwnedAckError {
    segment: Vec<u8>,
    occurrence: u16,
    field: u16,
    code: Vec<u8>,
    application: Vec<u8>,
}
impl From<AckError<'_>> for OwnedAckError {
    fn from(e: AckError<'_>) -> Self {
        Self {
            segment: e.segment.to_vec(),
            occurrence: e.occurrence,
            field: e.field,
            code: e.code.to_vec(),
            application: e.application_code.to_vec(),
        }
    }
}
impl OwnedAckError {
    /// Borrows the original error fields without changing their values.
    #[must_use]
    pub fn view(&self) -> AckError<'_> {
        AckError {
            segment: &self.segment,
            occurrence: self.occurrence,
            field: self.field,
            code: &self.code,
            application_code: &self.application,
        }
    }
}

#[cfg(test)]
mod owned_tests {
    use super::*;

    // HL7 2.5.1 §2.15.5
    #[test]
    fn owned_error_preserves_every_field() {
        let original = AckError {
            segment: b"OBX",
            occurrence: 2,
            field: 5,
            code: b"102",
            application_code: b"synthetic",
        };
        let owned = OwnedAckError::from(original);
        let view = owned.view();
        assert_eq!(view.segment, original.segment);
        assert_eq!(view.occurrence, original.occurrence);
        assert_eq!(view.field, original.field);
        assert_eq!(view.code, original.code);
        assert_eq!(view.application_code, original.application_code);
    }
}
