//! Sends synthetic measurements through the selected protocol and checks durable reconciliation.
use super::*;
use analyte_config::Stack;
use std::collections::BTreeMap;
use tokio::io::AsyncWriteExt as _;

fn astm_mappings(
    transport: &analyte_config::RecordTransport<
        Box<analyte_config::AstmStack>,
        Box<analyte_config::FileAstmStack>,
    >,
) -> &analyte_config::Mappings {
    use analyte_config::RecordTransport;
    match transport {
        RecordTransport::Stream(settings) => settings.settings().codes(),
        RecordTransport::Folder(settings) => settings.settings().codes(),
    }
}

pub(super) fn has_measurement_recipe(stack: &Stack) -> bool {
    match stack {
        Stack::Astm(transport) => {
            let mappings = astm_mappings(transport);
            // An evidenced layout with no run selector may still declare a
            // status override. It deliberately leaves measurement identity unresolved.
            mappings.identity.no_run_evidence
                || mappings.astm_results.is_none()
                || !mappings.identity.run.is_empty()
        }
        Stack::Hl7(_) => stack.hl7_record_settings().is_some_and(|(_, mappings)| {
            mappings.identity.no_run_evidence
                || (mappings.identity.evidence.is_some() && !mappings.identity.run.is_empty())
        }),
        Stack::Vidas(settings) => {
            settings.policy().upload_layout == analyte_config::VidasUploadLayout::SampleId
                && settings.settings().codes().vidas_identity.is_some()
        }
        Stack::Autolyser(_) => stack.requires_repeat_review(),
        Stack::Law(_) | Stack::Poct(_) | Stack::Record(_) => false,
    }
}

// Populate the positions the mapping selects using a synthetic message for
// the protocol. Keep the source measurement fixed while the reading changes.
type RecordFields = BTreeMap<(usize, usize, usize), String>;

fn synthetic_field<'a>(
    records: &mut BTreeMap<&'a str, RecordFields>,
    field: &'a analyte_config::Field,
    value: &str,
) {
    records
        .entry(field.record.as_str())
        .or_default()
        .entry((
            usize::from(field.field),
            usize::from(field.repetition),
            usize::from(field.component),
        ))
        .or_insert_with(|| value.into());
}

fn identity_fields<'a>(
    records: &mut BTreeMap<&'a str, RecordFields>,
    mappings: &'a analyte_config::Mappings,
    upload: Upload,
) {
    use analyte_config::{OrderNamespace, SubId};
    synthetic_field(records, &mappings.sample.field, upload.sample);
    synthetic_field(records, &mappings.identity.order_id, upload.sample);
    if let OrderNamespace::Field { field } = &mappings.identity.order_namespace {
        synthetic_field(records, field, "synthetic-orders");
    }
    if let SubId::Field(field) = &mappings.identity.sub_id {
        synthetic_field(records, field, "sub1");
    }
    for field in &mappings.identity.run {
        synthetic_field(records, field, "20261127120000");
    }
}

fn synthetic_record(
    record: &str,
    fields: Option<&RecordFields>,
    repeats: &str,
    first_field: usize,
) -> Result<String, Error> {
    let Some(fields) = fields else {
        return Ok(record.into());
    };
    let mut rendered = Vec::<Vec<Vec<&str>>>::new();
    for (&(field, repetition, component), value) in fields {
        let Some(index) = field.checked_sub(first_field) else {
            // The record name in ASTM field 1 is already supplied.
            continue;
        };
        let len = index.checked_add(1).ok_or("field position overflow")?;
        if rendered.len() < len {
            rendered.resize_with(len, Vec::new);
        }
        let field = rendered.get_mut(index).ok_or("field missing")?;
        if field.len() < repetition {
            field.resize_with(repetition, Vec::new);
        }
        let repetition = repetition
            .checked_sub(1)
            .and_then(|at| field.get_mut(at))
            .ok_or("repetitions start at 1")?;
        if repetition.len() < component {
            repetition.resize(component, "");
        }
        *component
            .checked_sub(1)
            .and_then(|at| repetition.get_mut(at))
            .ok_or("components start at 1")? = value;
    }
    let fields = rendered
        .iter()
        .map(|field| {
            field
                .iter()
                .map(|components| components.join("^"))
                .collect::<Vec<_>>()
                .join(repeats)
        })
        .collect::<Vec<_>>()
        .join("|");
    Ok(format!("{record}|{fields}"))
}

#[derive(Clone, Copy)]
struct Upload {
    sample: &'static str,
    test: &'static str,
    value: &'static str,
}

// cobas HIM v2.3 §6 Table 18 and Biolyte v4.2A Appendix VI.
fn astm_identity_upload(
    mappings: &analyte_config::Mappings,
    upload: Upload,
) -> Result<String, Error> {
    use analyte_config::AstmResultLayout;
    let mut records = BTreeMap::new();
    let test_component = mappings
        .test_component
        .ok_or("ASTM test component missing")?;
    let layout = mappings.astm_results.as_ref().map(|profile| profile.layout);
    let (sample_type, test) = match layout {
        Some(
            AstmResultLayout::SlashDilutionAndAlarmCode
            | AstmResultLayout::SlashDilutionAndAlarmCodeWithQcLot,
        ) => ("S1", format!("{}/1/0", upload.test)),
        Some(AstmResultLayout::CaretDilutionAndAlarm) => ("SAMPLE", upload.test.into()),
        Some(AstmResultLayout::MeasurementMarker) | None => ("", upload.test.into()),
    };
    records.insert(
        "O",
        BTreeMap::from([((2, 1, 1), "1".into()), ((4, 1, 5), sample_type.into())]),
    );
    let mut result = BTreeMap::from([
        ((2, 1, 1), "1".into()),
        ((3, 1, usize::from(test_component.number())), test),
        ((4, 1, 1), upload.value.into()),
        ((5, 1, 1), "mg/L".into()),
        ((9, 1, 1), "F".into()),
    ]);
    if layout == Some(AstmResultLayout::MeasurementMarker) {
        result.insert((3, 1, 5), "M".into());
        // Biolyte Service Manual v4.2A Appendix VI: O.26 marks preliminary.
        records
            .entry("O")
            .or_default()
            .insert((26, 1, 1), "P".into());
    }
    records.insert("R", result);
    records.insert("P", BTreeMap::from([((2, 1, 1), "1".into())]));
    identity_fields(&mut records, mappings, upload);
    let mut upload = String::from("H|\\^&||||||||||P|LIS2-A2|20261127120000\r");
    for record in ["P", "O", "R"] {
        upload.push_str(&synthetic_record(record, records.get(record), "\\", 2)?);
        upload.push('\r');
    }
    // HIM v2.3 §6 Tables 12–13 and §7 pp. 51–53: successful Elecsys uploads omit L.3.
    let terminator = if layout == Some(AstmResultLayout::CaretDilutionAndAlarm) {
        "L|1|\r"
    } else {
        "L|1|N\r"
    };
    upload.push_str(terminator);
    Ok(upload)
}

// YHLO LIS Protocol Manual V1.1 §2.3.4.1: OBR-2 is the patient sample barcode.
fn hl7_identity_upload(
    syntax: &analyte_config::Hl7Syntax,
    mappings: &analyte_config::Mappings,
    id: usize,
    upload: Upload,
) -> Result<String, Error> {
    use analyte_config::Terminator;
    // HL7 2.5.1 §2.15.9.12: MSH-12 carries the edition's wire spelling.
    let version = analyte_hl7::Version::from(syntax.edition()).as_str();
    let mut records = BTreeMap::from([
        ("PID", BTreeMap::from([((1, 1, 1), "1".into())])),
        (
            "OBR",
            BTreeMap::from([
                ((1, 1, 1), "1".into()),
                ((4, 1, 1), "SYN".into()),
                ((25, 1, 1), "F".into()),
            ]),
        ),
        (
            "OBX",
            BTreeMap::from([
                ((1, 1, 1), "1".into()),
                ((2, 1, 1), "NM".into()),
                ((3, 1, 1), upload.test.into()),
                ((3, 1, 3), "synthetic".into()),
                ((5, 1, 1), upload.value.into()),
                ((6, 1, 1), "mg/L".into()),
                ((11, 1, 1), "F".into()),
            ]),
        ),
    ]);
    identity_fields(&mut records, mappings, upload);
    if syntax.msh16_message_category() && mappings.identity.no_run_evidence {
        // LIS V1.1 §2.3.4.1: the serial and end time are not run identifiers.
        let order = records.entry("OBR").or_default();
        order.insert((3, 1, 1), format!("serial{id}"));
        order.insert((8, 1, 1), format!("2026112712000{id}"));
    }
    // A declared MSH-16 category departure (YHLO LIS Protocol Manual V1.1
    // §2.3.1) replaces the acknowledgment fields: MSH-9 is the two-component
    // ORU^R01 and MSH-16 = 0 marks a patient result.
    let (sender, message_type, header_tail) = if syntax.msh16_message_category() {
        ("SYN|LAB", "ORU^R01", "||||0")
    } else if syntax.bm500_results() {
        // BM500 LIS §§3.2.1, 3.2.5–3.2.6 and Appendix II.
        let order = records.get_mut("OBR").ok_or("missing synthetic order")?;
        order.insert((4, 1, 1), "01001".into());
        order.insert((4, 1, 3), "99MRC".into());
        let obs = records
            .get_mut("OBX")
            .ok_or("missing synthetic observation")?;
        obs.insert((3, 1, 3), "LN".into());
        ("BM500|Boule", "ORU^R01", "||||||UNICODE")
    } else {
        ("SYN|LAB", "ORU^R01^ORU_R01", "")
    };
    let mut segments = vec![format!(
        "MSH|^~\\&|{sender}|HOST|LAB|20261127120000||{message_type}|message{id}|P|{version}{header_tail}"
    )];
    for record in ["PID", "OBR", "OBX"] {
        segments.push(synthetic_record(record, records.get(record), "~", 1)?);
    }
    let end = match syntax.terminator() {
        Terminator::Cr => "\r",
        Terminator::CrLf => "\r\n",
        Terminator::Lf => "\n",
    };
    Ok(segments.join(end) + end)
}

pub(super) async fn replay_identity(
    path: &Path,
    incoming: Option<&Path>,
    stack: &Stack,
) -> Result<(), Error> {
    let ask = stack.requires_repeat_review();
    // VIDAS and Autolyser have no processing-mode evidence. The Biolyte
    // fixture carries its documented preliminary report mark.
    let delivery_allowed = match stack {
        Stack::Vidas(_) | Stack::Autolyser(_) => false,
        Stack::Astm(transport) => {
            !astm_mappings(transport)
                .astm_results
                .as_ref()
                .is_some_and(|profile| {
                    profile.layout == analyte_config::AstmResultLayout::MeasurementMarker
                })
        }
        Stack::Hl7(_) => true,
        Stack::Law(_) | Stack::Poct(_) | Stack::Record(_) => {
            return Err("no ordinary result key".into());
        }
    };
    let mut peer = if incoming.is_none() && !matches!(stack, Stack::Vidas(_)) {
        Some(connect(path, "fixture").await?)
    } else {
        None
    };
    let first = Upload {
        sample: "00Case",
        test: "123",
        value: "12.30",
    };
    let uploads = [
        first,
        first,
        Upload {
            value: "23.40",
            ..first
        },
        Upload {
            test: "456",
            ..first
        },
        Upload {
            sample: " ",
            ..first
        },
    ];
    let limit = if ask { uploads.len() } else { 3 };
    for (index, upload) in uploads.into_iter().take(limit).enumerate() {
        let count = i64::try_from(index)?
            .checked_add(1)
            .ok_or("upload count overflow")?;
        send_identity_upload(path, incoming, peer.as_mut(), stack, index, upload).await?;
        wait_database_count(path, "SELECT count(*) FROM interpretations", [], count).await?;
        check_identity_replay(path, count, index, ask, delivery_allowed)?;
    }
    wait_database_count(
        path,
        "SELECT count(*) FROM outbox WHERE kind = 'result' AND state = 'done'",
        [],
        if delivery_allowed {
            if ask { 2 } else { 1 }
        } else {
            0
        },
    )
    .await?;
    Ok(())
}

fn check_identity_replay(
    path: &Path,
    count: i64,
    index: usize,
    ask: bool,
    delivery_allowed: bool,
) -> Result<(), Error> {
    let db = database(path)?;
    let held: i64 = db.query_row(
        "SELECT count(*) FROM parked WHERE json_extract(evidence, '$.reason') = 'result reconciliation: Conflict'",
        [],
        |row| row.get(0),
    )?;
    let revisions: i64 = db.query_row("SELECT count(*) FROM observation_revisions", [], |row| {
        row.get(0)
    })?;
    let deliveries: i64 = db.query_row(
        "SELECT count(*) FROM outbox WHERE kind = 'result'",
        [],
        |row| row.get(0),
    )?;
    let expected_held = if ask {
        i64::try_from(index.min(2))?
    } else {
        i64::from(index == 2)
    };
    let expected_revisions = if index >= 3 { 2 } else { 1 };
    let expected_deliveries = if delivery_allowed {
        expected_revisions
    } else {
        0
    };
    if (revisions, held, deliveries) != (expected_revisions, expected_held, expected_deliveries) {
        return Err(format!(
            "upload {count}: expected {expected_revisions} revisions, {expected_held} conflicts and {expected_deliveries} deliveries; found {revisions}, {held} and {deliveries}"
        )
        .into());
    }
    if index == 4 {
        let unresolved: i64 = db.query_row(
            "SELECT count(*) FROM interpretations WHERE json_extract(evidence, '$.outcome.Results[0].identity.Unresolved') IS NOT NULL",
            [], |row| row.get(0),
        )?;
        assert_eq!(
            unresolved, 3,
            "both repeats and the blank sample stayed unresolved"
        );
    }
    Ok(())
}

async fn send_identity_upload(
    path: &Path,
    incoming: Option<&Path>,
    peer: Option<&mut tokio::net::TcpStream>,
    stack: &Stack,
    index: usize,
    upload: Upload,
) -> Result<(), Error> {
    match stack {
        Stack::Astm(transport) => {
            let upload = astm_identity_upload(astm_mappings(transport), upload)?;
            if let Some(incoming) = incoming {
                std::fs::write(incoming.join(format!("upload-{index}")), upload)?;
            } else {
                astm(peer.ok_or("ASTM peer missing")?, upload.as_bytes()).await?;
            }
        }
        Stack::Hl7(_) => {
            let (syntax, mappings) = stack.hl7_record_settings().ok_or("HL7 mapping missing")?;
            let upload = hl7_identity_upload(syntax, mappings, index, upload)?;
            if let Some(incoming) = incoming {
                std::fs::write(incoming.join(format!("upload-{index}")), upload)?;
            } else {
                let ack = hl7(peer.ok_or("HL7 peer missing")?, upload.as_bytes()).await?;
                assert!(ack.contains(&format!("MSA|AA|message{index}")), "{ack}");
            }
        }
        Stack::Vidas(settings) => {
            let mut peer = connect(path, "fixture").await?;
            vidas_identity_upload(&mut peer, settings, index, upload).await?;
            recording_eof(&mut peer).await?;
        }
        Stack::Autolyser(settings) => {
            autolyser_identity_upload(peer.ok_or("Autolyser peer missing")?, settings, upload)
                .await?;
        }
        Stack::Law(_) | Stack::Poct(_) | Stack::Record(_) => {
            return Err("stack does not have a configurable measurement recipe".into());
        }
    }
    Ok(())
}

// BCI Link 161150-486 rev C p. 4-6: retain the completion time as source evidence.
async fn vidas_identity_upload(
    peer: &mut tokio::net::TcpStream,
    settings: &analyte_config::VidasStack,
    index: usize,
    upload: Upload,
) -> Result<(), Error> {
    use analyte_framing::vidas::{Checksum, Config, HexOptions, Mode};
    let policy = settings.policy();
    let mode = if policy.ack_point == analyte_config::AckPoint::Etx {
        Mode::Alternate
    } else {
        Mode::Literal
    };
    let framing = Config::new(
        mode,
        policy.chunk,
        settings.settings().frame_limit(),
        &policy.suffix,
        Checksum {
            include_stx: policy.include_stx.into(),
            include_suffix: policy.include_suffix.into(),
            hex: HexOptions {
                uppercase: policy.hex_case.into(),
                accept_either_case: policy.checksum_acceptance.into(),
            },
        },
    )?;
    let body = format!(
        "mtrsl|piLab07|si|ci{}|rt{}|rnSynthetic|tt12:{minute:02}|td2026/11/27|ql|qn{} U/mL|y3U/mL|qd2|ncvalid|idSynthPC|",
        upload.sample,
        upload.test,
        upload.value,
        minute = if settings
            .settings()
            .codes()
            .vidas_identity
            .as_ref()
            .is_some_and(|recipe| recipe.no_run_evidence)
        {
            index
        } else {
            0
        },
    );
    let ack = framing.control(6);
    let mut reply = vec![0; ack.len()];
    tokio::time::timeout(HANG_GUARD, async {
        peer.write_all(&framing.control(5)).await?;
        peer.read_exact(&mut reply).await?;
        assert_eq!(reply, ack, "VIDAS establishment ACK");
        peer.write_all(&framing.encode(body.as_bytes())?).await?;
        peer.read_exact(&mut reply).await?;
        assert_eq!(reply, ack, "VIDAS packet ACK");
        if mode == Mode::Literal {
            peer.write_all(&framing.control(3)).await?;
        }
        peer.write_all(&framing.control(4)).await?;
        Ok::<_, Error>(())
    })
    .await?
}

// Autolyser Rev18 §23.2: the fixed report returns a sample code and analysis codes.
async fn autolyser_identity_upload(
    peer: &mut tokio::net::TcpStream,
    settings: &analyte_config::AutolyserStack,
    upload: Upload,
) -> Result<(), Error> {
    use analyte_autolyser::syntax::{Control, Field, List, PatientCode, Report, Sample, Value};
    use tokio::io::AsyncReadExt as _;

    let control = settings
        .policy()
        .controls
        .then(|| {
            Ok::<_, Error>(Control {
                is_control: false,
                known: true,
                level: Field::new(b"001")?,
                lot: Field::new(b"                    ")?,
            })
        })
        .transpose()?;
    let report = Report::new(
        &PatientCode::new(format!("{:<15}", upload.sample).as_bytes())?,
        List::Routine,
        Sample::Serum,
        control.as_ref(),
        &[Value {
            code: Field::new(format!("{:<4}", upload.test).as_bytes())?,
            text: Field::new(format!("{:<7}", upload.value).as_bytes())?,
        }],
    )?;
    tokio::time::timeout(HANG_GUARD, async {
        assert_eq!(peer.read_u8().await?, 2);
        peer.write_all(&[6]).await?;
        assert_eq!(peer.read_u8().await?, b'R');
        assert_eq!(peer.read_u8().await?, 4);
        peer.write_all(&analyte_framing::autolyser::encode(report.raw))
            .await?;
        Ok::<_, Error>(())
    })
    .await?
}
