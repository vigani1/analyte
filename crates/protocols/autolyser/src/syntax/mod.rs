//! Parses Autolyser fixed-width records without normalizing identities or numbers (Rev18 pp.175–179).
use thiserror::Error;
#[cfg(test)]
mod tests;

/// Specific record defect; display never contains patient data.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Error {
    /// Wrong field or record width.
    #[error("incorrect width")]
    Length,
    /// Invalid field repertoire or discriminator.
    #[error("invalid field: {0}")]
    Field(&'static str),
    /// Count exceeds the wire representation.
    #[error("count outside wire bound")]
    Count,
}

/// Exact printable ASCII field, without trimming or truncation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field<const N: usize>([u8; N]);

impl<const N: usize> Field<N> {
    /// Checks exact width and printable ASCII.
    /// # Errors
    /// Rejects wrong widths and nonprintable bytes.
    pub fn new(bytes: &[u8]) -> Result<Self, Error> {
        if !bytes.iter().all(|b| (32..=126).contains(b)) {
            return Err(Error::Field("ASCII"));
        }
        Ok(Self(bytes.try_into().map_err(|_| Error::Length)?))
    }

    /// Returns the original bytes, including spaces.
    #[must_use]
    pub fn bytes(&self) -> &[u8; N] {
        &self.0
    }
}

/// Fifteen-byte patient identity; never automatically trimmed.
pub type PatientCode = Field<15>;

impl PatientCode {
    /// Builds the documented eight-character identity followed by seven spaces.
    /// # Errors
    /// Rejects anything other than eight printable ASCII bytes.
    pub fn from_eight(bytes: &[u8]) -> Result<Self, Error> {
        let first = Field::<8>::new(bytes)?;
        let mut value = first.bytes().to_vec();
        value.extend_from_slice(b"       ");
        Self::new(&value)
    }
}

/// Internal protocol list codes, distinct from variable-protocol codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum List {
    /// Routine list, T on the wire.
    Routine,
    /// STAT list, R on the wire.
    Stat,
}

impl List {
    fn parse(b: u8) -> Result<Self, Error> {
        match b {
            b'T' => Ok(Self::Routine),
            b'R' => Ok(Self::Stat),
            _ => Err(Error::Field("list")),
        }
    }
}

/// Sample medium exactly as documented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sample {
    /// Serum.
    Serum,
    /// Urine.
    Urine,
}

impl Sample {
    fn parse(b: u8) -> Result<Self, Error> {
        match b {
            b'S' => Ok(Self::Serum),
            b'U' => Ok(Self::Urine),
            _ => Err(Error::Field("sample")),
        }
    }
}

fn number(bytes: &[u8]) -> Result<usize, Error> {
    bytes.iter().try_fold(0usize, |n, b| {
        if !b.is_ascii_digit() {
            return Err(Error::Field("decimal"));
        }
        n.checked_mul(10)
            .and_then(|v| v.checked_add(usize::from(b.saturating_sub(b'0'))))
            .ok_or(Error::Count)
    })
}

struct Cursor<'a>(&'a [u8]);
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let head = self.0.get(..n).ok_or(Error::Length)?;
        self.0 = self.0.get(n..).ok_or(Error::Length)?;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8, Error> {
        self.take(1)?.first().copied().ok_or(Error::Length)
    }
}

/// One worklist insertion, bounded by the two-digit count and cup position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worklist {
    patient: PatientCode,
    list: List,
    sample: Sample,
    clone: bool,
    position: u8,
    tests: Vec<Field<4>>,
}

impl Worklist {
    /// Returns the exact patient field without trimming its padding.
    #[must_use]
    pub fn patient(&self) -> &PatientCode {
        &self.patient
    }

    /// Returns the internal routine/STAT list discriminator.
    #[must_use]
    pub fn list(&self) -> List {
        self.list
    }

    /// Returns the sample medium.
    #[must_use]
    pub fn sample(&self) -> Sample {
        self.sample
    }

    /// Returns whether cloning was explicitly requested.
    #[must_use]
    pub fn is_clone(&self) -> bool {
        self.clone
    }

    /// Returns the requested cup position; zero means analyzer-assigned.
    #[must_use]
    pub fn position(&self) -> u8 {
        self.position
    }

    /// Returns analysis codes in their original order, including duplicates.
    #[must_use]
    pub fn tests(&self) -> &[Field<4>] {
        &self.tests
    }

    /// Creates an insertion; position zero asks the analyzer to assign one.
    /// # Errors
    /// Rejects positions above 99 and test counts outside 1–99.
    pub fn new(
        patient: PatientCode,
        list: List,
        sample: Sample,
        clone: bool,
        position: u8,
        tests: Vec<Field<4>>,
    ) -> Result<Self, Error> {
        if position > 99 {
            return Err(Error::Field("position"));
        }
        if tests.is_empty() || tests.len() > 99 {
            return Err(Error::Count);
        }
        Ok(Self {
            patient,
            list,
            sample,
            clone,
            position,
            tests,
        })
    }

    /// Parses a verified record body, retaining every fixed-width field.
    /// # Errors
    /// Reports count, length or field defects.
    pub fn parse(raw: &[u8]) -> Result<Self, Error> {
        if raw.len() > 11034 {
            return Err(Error::Length);
        }
        let mut c = Cursor(raw);
        let patient = PatientCode::new(c.take(15)?)?;
        let list = List::parse(c.byte()?)?;
        let sample = Sample::parse(c.byte()?)?;
        let clone = match c.byte()? {
            b'Y' => true,
            b'N' => false,
            _ => return Err(Error::Field("clone")),
        };
        let position = u8::try_from(number(c.take(2)?)?).map_err(|_| Error::Count)?;
        let count = number(c.take(2)?)?;
        let mut tests = Vec::new();
        for _ in 0..count {
            tests.push(Field::new(c.take(4)?)?);
        }
        if !c.0.is_empty() {
            return Err(Error::Length);
        }
        Self::new(patient, list, sample, clone, position, tests)
    }
}

/// Controls-enabled header; ordinary samples retain their documented control fields too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Control {
    /// True only for Y; never infer QC from level or patient identity.
    pub is_control: bool,
    /// True for K, false for U.
    pub known: bool,
    /// Exact three decimal digits: 001–003 for controls, 001 for ordinary samples.
    pub level: Field<3>,
    /// Exact twenty-byte lot field.
    pub lot: Field<20>,
}

/// One analysis code and its uninterpreted seven-byte value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value {
    /// Exact four-byte analysis code.
    pub code: Field<4>,
    /// Exact value; no numeric assumptions, units or flags added.
    pub text: Field<7>,
}

/// Parsed report with the exact record body retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Original record body, excluding checksum and EOT.
    pub raw: Vec<u8>,
    /// Exact patient field.
    pub patient: PatientCode,
    /// Internal list discriminator.
    pub list: List,
    /// Sample medium.
    pub sample: Sample,
    /// Present only when controls mode was explicitly selected.
    pub control: Option<Control>,
    /// Ordered results, including repeated codes.
    pub values: Vec<Value>,
}

impl Report {
    /// Parses the configured layout from a checksum-verified record body.
    /// # Errors
    /// Rejects length, count and field defects; callers must store raw wire bytes first.
    pub fn parse(raw: &[u8], controls: bool) -> Result<Self, Error> {
        if raw.len() > 11034 {
            return Err(Error::Length);
        }
        let mut c = Cursor(raw);
        let patient = PatientCode::new(c.take(15)?)?;
        let list = List::parse(c.byte()?)?;
        let sample = Sample::parse(c.byte()?)?;
        let control = if controls {
            let is_control = match c.byte()? {
                b'Y' => true,
                b'N' => false,
                _ => return Err(Error::Field("control")),
            };
            let known = match c.byte()? {
                b'K' => true,
                b'U' => false,
                _ => return Err(Error::Field("known")),
            };
            let level = Field::new(c.take(3)?)?;
            // Rev18 §§22.3–22.4 and §23.2: QC levels are 1–3 in a three-byte field.
            if is_control && !matches!(level.bytes(), b"001" | b"002" | b"003") {
                return Err(Error::Field("control level"));
            }
            let lot = Field::new(c.take(20)?)?;
            if !is_control
                && (!known || level.bytes() != b"001" || lot.bytes() != b"                    ")
            {
                return Err(Error::Field("ordinary control fields"));
            }
            Some(Control {
                is_control,
                known,
                level,
                lot,
            })
        } else {
            None
        };
        let count = number(c.take(3)?)?;
        let mut values = Vec::new();
        for _ in 0..count {
            values.push(Value {
                code: Field::new(c.take(4)?)?,
                text: Field::new(c.take(7)?)?,
            });
        }
        if !c.0.is_empty() {
            return Err(Error::Length);
        }
        Ok(Self {
            raw: raw.to_vec(),
            patient,
            list,
            sample,
            control,
            values,
        })
    }
}
