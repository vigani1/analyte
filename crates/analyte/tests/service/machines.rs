//! Tests shipped machine definitions and recorded conversations.
use super::machine_identity::{has_measurement_recipe, replay_identity};
use super::*;
use analyte_config::{ChoiceKind, DefinitionDetails, Draft, EvidenceLevel, VersionEvidence};
use analyte_fixtures::ConfigEdit as _;
use analyte_transport::recording::{self, Direction, Event, Header, Link};
use serde::Deserialize;
use std::{collections::BTreeMap, path::PathBuf};
use tokio::io::AsyncWriteExt as _;

const SECTIONS: [&str; 8] = [
    "Machine",
    "Connection",
    "Settings on the machine",
    "Supported workflows",
    "Departures",
    "Evidence",
    "Open questions",
    "Sources",
];

fn definitions(root: &Path) -> Result<Vec<PathBuf>, Error> {
    for vendor in std::fs::read_dir(root)? {
        let vendor = vendor?;
        if !vendor.file_type()?.is_dir() {
            continue;
        }
        for model in std::fs::read_dir(vendor.path())? {
            let model = model?;
            if !model.file_type()?.is_dir() {
                continue;
            }
            let folder = model.path();
            let readme = folder.join("README.md");
            let ready = folder.join("machine.toml").is_file();
            let blocked = folder.join("record.toml").is_file();
            assert!(
                !(ready && blocked),
                "{}: both definitions exist",
                folder.display()
            );
            assert!(
                ready || blocked || !folder.join("recordings").exists(),
                "{}: recordings require a definition",
                folder.display()
            );
            if readme.is_file() && !ready {
                let text = std::fs::read_to_string(&readme)?;
                assert!(
                    text.split_whitespace()
                        .collect::<Vec<_>>()
                        .windows(4)
                        .any(|words| words == ["a", "blocked", "machine", "definition,"]),
                    "{}: missing machine.toml without a blocked machine definition declaration",
                    folder.display()
                );
            }
        }
    }
    let mut pending = vec![root.to_owned()];
    let mut found = Vec::new();
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                pending.push(entry.path());
            } else if matches!(
                entry.file_name().to_str(),
                Some("machine.toml" | "record.toml")
            ) {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn readme(path: &Path, level: EvidenceLevel) -> Result<(), Error> {
    let text = std::fs::read_to_string(path)?.replace("\r\n", "\n");
    let headings: Vec<_> = text
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .collect();
    assert_eq!(
        headings,
        SECTIONS,
        "{}: fixed README sections",
        path.display()
    );
    let evidence = text
        .split("## Evidence\n")
        .nth(1)
        .ok_or("Evidence section missing")?
        .split("## Open questions")
        .next()
        .ok_or("Evidence section empty")?;
    let levels: Vec<_> = evidence
        .lines()
        .filter_map(|line| line.strip_prefix("Level: "))
        .collect();
    let expected = match level {
        EvidenceLevel::Documented => "documented",
        EvidenceLevel::Simulated => "simulated",
        EvidenceLevel::Proven => "proven",
    };
    assert_eq!(
        levels,
        [expected],
        "{}: evidence must agree with TOML",
        path.display()
    );
    Ok(())
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplaySettings {
    choices: Option<toml::Table>,
    #[serde(default)]
    all_software_versions: bool,
    unchecked_interpretation: Option<ReplayInterpretation>,
    autolyser_poll_seconds: Option<u32>,
    repeated_results: Option<analyte_config::RepeatedResults>,
    vidas_patient_namespace: Option<String>,
    order_profile: Option<analyte_config::AstmOrderProfile>,
    vendor_worklist: Option<VendorWorklist>,
    recording: Option<toml::Table>,
    expected_gap: Option<ExpectedGap>,
    initial_idle_ms: Option<u32>,
    order_cache: Option<record_display::Cache>,
    interpretation: Option<ReplayInterpretation>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayInterpretation {
    receipts: i64,
    results: i64,
    deliveries: i64,
    enabled_departures: Option<i64>,
    failure_reason: Option<String>,
    #[serde(default)]
    held: bool,
    #[serde(default)]
    fields: BTreeMap<String, String>,
    #[serde(default)]
    null_fields: Vec<String>,
    raw_response_event: Option<usize>,
    journal_event: Option<usize>,
    review_reason: Option<String>,
    absent_review_reason: Option<String>,
    part: Option<ReplayPart>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayPart {
    assay: String,
    value: String,
    #[serde(default)]
    value_is_text: bool,
    dilution: Option<String>,
    unrecognized_completion: Option<String>,
    control_name: Option<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum VendorWorklist {
    Vidas,
    Autolyser,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectedGap {
    reason: String,
    reply_event: usize,
    failure: MissingReply,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum MissingReply {
    Deadline,
    Disconnect,
}

struct ShippedDefinition {
    path: PathBuf,
    model: PathBuf,
    text: String,
    details: DefinitionDetails,
}

fn shipped_definitions() -> Result<Vec<ShippedDefinition>, Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../machines");
    let shipped = definitions(&root)?
        .into_iter()
        .filter(|path| path.ends_with("machine.toml"))
        .map(|path| {
            let model = path.parent().ok_or("machine directory missing")?;
            let model = model.strip_prefix(&root)?.to_owned();
            let text = std::fs::read_to_string(&path)?;
            let details = DefinitionDetails::parse(&path.to_string_lossy(), &text)?;
            Ok(ShippedDefinition {
                path,
                model,
                text,
                details,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    assert!(!shipped.is_empty(), "no machine.toml definitions found");
    Ok(shipped)
}

impl ShippedDefinition {
    fn combinations(&self) -> Vec<ReplaySettings> {
        let mut combinations = vec![toml::Table::new()];
        for choice in &self.details.choices {
            combinations = combinations
                .into_iter()
                .flat_map(|selected| {
                    choice.values.iter().map(move |value| {
                        let mut selected = selected.clone();
                        selected.insert(choice.name.as_str().into(), value.value.as_str().into());
                        selected
                    })
                })
                .collect();
        }
        combinations
            .into_iter()
            .map(|choices| ReplaySettings {
                choices: Some(choices),
                autolyser_poll_seconds: self.details.asks_autolyser_poll.then_some(2),
                vidas_patient_namespace: self
                    .details
                    .asks_vidas_patient_namespace
                    .then(|| "synthetic-patients".into()),
                ..ReplaySettings::default()
            })
            .collect()
    }

    fn validate(&self, answers: &ReplaySettings) -> Result<analyte_config::Validated, Error> {
        ready_definition(&self.text, answers).map_err(|error| {
            format!("{} {:?}: {error}", self.path.display(), answers.choices).into()
        })
    }
}

// ADR 0032 and ADR 0034: every shipped choice combination can be activated.
// ADR 0005 and ADR 0012: the README states the definition's evidence level.
#[test]
fn shipped_definitions_validate_with_every_site_choice() -> Result<(), Error> {
    for definition in shipped_definitions()? {
        for answers in definition.combinations() {
            let checked = definition.validate(&answers)?;
            let selected = answers.choices.as_ref().ok_or("choices missing")?;
            let effective = checked.effective().choices();
            assert_eq!(
                effective.len(),
                selected.len(),
                "{}",
                definition.path.display()
            );
            for choice in effective {
                assert_eq!(
                    selected
                        .get(choice.name.as_str())
                        .and_then(toml::Value::as_str),
                    Some(choice.value.as_str()),
                    "{}: effective choice",
                    definition.path.display()
                );
            }
            readme(
                &definition.path.with_file_name("README.md"),
                checked.effective().machine().evidence.level,
            )?;
        }
    }
    Ok(())
}

// Guide C pp. 3-2, 3-8: RS chunks may be short and the serial line can be slow.
#[test]
fn vidas_session_allows_a_full_upload_at_the_slowest_setup_rate() -> Result<(), Error> {
    use analyte_framing::vidas::{Checksum, Config, HexOptions, Mode};
    let definition = shipped_definitions()?
        .into_iter()
        .find(|definition| definition.model == Path::new("biomerieux/vidas"))
        .ok_or("VIDAS definition")?;
    let checked = definition.validate(definition.combinations().first().ok_or("VIDAS choices")?)?;
    let analyte_config::Stack::Vidas(stack) = checked.effective().stack() else {
        return Err("expected a VIDAS stack".into());
    };
    let policy = stack.policy();
    let config = Config::new(
        Mode::Alternate,
        policy.chunk,
        stack.settings().frame_limit(),
        &policy.suffix,
        Checksum {
            include_stx: false,
            include_suffix: false,
            hex: HexOptions {
                uppercase: false,
                accept_either_case: true,
            },
        },
    )?;
    let baud = analyte_transport::serial::BAUD_RATES
        .into_iter()
        .min()
        .ok_or("serial rates")?;
    let wire_bytes = u64::try_from(config.max_packet_bytes())?.saturating_add(2); // ENQ and EOT
    let wire_ms = wire_bytes.saturating_mul(12_000).div_ceil(u64::from(baud));
    let overhead_ms = u64::from(policy.acknowledgment_ms)
        .saturating_mul(2)
        .saturating_add(u64::from(policy.commit_ms));
    assert!(u64::from(policy.session_ms) > wire_ms.saturating_add(overhead_ms));
    Ok(())
}

// ADR 0032 and ADR 0036: the selected version controls the CLI warning.
#[tokio::test]
async fn shipped_software_choices_show_warning_only_when_unchecked() -> Result<(), Error> {
    let mut unchecked_choices = 0;
    for definition in shipped_definitions()? {
        let Some(choice) = definition
            .details
            .choices
            .iter()
            .find(|choice| choice.kind == ChoiceKind::SoftwareVersion)
        else {
            continue;
        };
        let temp = tempfile::tempdir()?;
        let model = definition.model.join("machine.toml");
        std::fs::create_dir_all(temp.path().join(&definition.model))?;
        std::fs::write(temp.path().join(&model), &definition.text)?;
        let program = temp.path().join("program.toml");
        let model = model.to_string_lossy().replace('\\', "/");
        std::fs::write(
            &program,
            analyte_fixtures::program(&format!(
                "[[machines]]\nid='fixture'\ndefinition='{model}'\nsite='site.toml'\n"
            )),
        )?;
        let kind = definition.details.kind;
        let serial = kind == analyte_config::TransportKind::Serial;
        let endpoint = match kind {
            analyte_config::TransportKind::Serial => "COM3".into(),
            analyte_config::TransportKind::WatchedFolder => temp.path().display().to_string(),
            analyte_config::TransportKind::TcpServer | analyte_config::TransportKind::TcpClient => {
                "127.0.0.1:5600".into()
            }
        };
        for answers in definition.combinations() {
            let selected = answers
                .choices
                .as_ref()
                .and_then(|values| values.get(choice.name.as_str()))
                .and_then(toml::Value::as_str)
                .ok_or("software version choice missing")?;
            let value = choice
                .values
                .iter()
                .find(|value| value.value.as_str() == selected)
                .ok_or("selected software version value missing")?;
            std::fs::write(
                temp.path().join("site.toml"),
                site(&endpoint, &answers, serial)?,
            )?;
            let listed = tokio::time::timeout(
                HANG_GUARD,
                tokio::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
                    .arg("--config")
                    .arg(&program)
                    .args(["machines", "list"])
                    .kill_on_drop(true)
                    .output(),
            )
            .await??;
            assert!(
                listed.status.success(),
                "{}: {listed:?}",
                definition.path.display()
            );
            let output = String::from_utf8(listed.stdout)?;
            let unchecked = value.version_evidence == VersionEvidence::Unchecked;
            unchecked_choices += usize::from(unchecked);
            assert_eq!(
                output.contains("Software version not checked against a manual"),
                unchecked,
                "{} {selected}: {output}",
                definition.path.display()
            );
        }
    }
    assert!(
        unchecked_choices > 0,
        "no shipped unchecked versions exercised"
    );
    Ok(())
}

// ADR 0036: a shipped wire selector respects unchecked choices and compares
// only the evidenced tokens of an active checked band.
#[test]
fn shipped_wire_version_selectors_respect_software_coverage() -> Result<(), Error> {
    use analyte_config::software_version::Check;
    let mut exercised = 0;
    for definition in shipped_definitions()? {
        let raw: toml::Table = definition.text.parse()?;
        let Some(selector) = raw.get("software_version") else {
            continue;
        };
        let bands = selector.get("bands").and_then(toml::Value::as_table);
        for answers in definition.combinations() {
            let checked = definition.validate(&answers)?;
            let machine = checked.effective().machine();
            let check = machine
                .software_version()
                .ok_or("wire declaration ignored")?;
            exercised += 1;
            let evidence = &machine.evidence.capabilities;
            let version = checked
                .effective()
                .choices()
                .iter()
                .find(|choice| choice.kind == ChoiceKind::SoftwareVersion);
            if version.is_some_and(|choice| choice.version_evidence == VersionEvidence::Unchecked) {
                assert!(
                    matches!(check, Check::Unchecked),
                    "unchecked wire comparison"
                );
                continue;
            }
            let expected: std::collections::BTreeSet<_> = if let Some(version) = version {
                bands
                    .and_then(|bands| bands.get(version.value.as_str()))
                    .and_then(toml::Value::as_array)
                    .ok_or("checked wire band missing")?
                    .iter()
                    .map(|token| token.as_str().ok_or("wire token must be a string"))
                    .collect::<Result<_, _>>()?
            } else {
                evidence
                    .iter()
                    .map(|capability| capability.firmware.as_str())
                    .filter(|token| {
                        analyte_config::software_version::reported(token.as_bytes()).is_some()
                    })
                    .collect()
            };
            assert!(
                !expected.is_empty(),
                "{}: empty expected versions",
                definition.path.display()
            );
            for token in &expected {
                assert!(
                    evidence
                        .iter()
                        .any(|capability| capability.firmware.as_str() == *token),
                    "{}: wire token {token} has no evidence",
                    definition.path.display()
                );
            }
            let actual = check.expected().ok_or("checked comparison is inactive")?;
            assert_eq!(
                actual
                    .checked
                    .iter()
                    .map(analyte_model::Identifier::as_str)
                    .collect::<std::collections::BTreeSet<_>>(),
                expected,
                "{}: active wire tokens",
                definition.path.display()
            );
        }
    }
    assert!(exercised > 0, "no shipped wire selectors exercised");
    Ok(())
}

// ADR 0035 and the cited machine manuals: a key without run evidence
// accepts its first eligible result and holds every later receipt.
#[tokio::test]
async fn shipped_identity_recipes_reconcile_first_results_and_repeats() -> Result<(), Error> {
    let mut exercised = 0;
    let mut sample_and_test = std::collections::BTreeSet::from([
        PathBuf::from("biocare/biolyte-2000"),
        PathBuf::from("biomerieux/vidas"),
        PathBuf::from("boule/swelab-lumi"),
        PathBuf::from("dialab/autolyser"),
        PathBuf::from("roche/cobas-e411"),
        PathBuf::from("yhlo/iflash-1200"),
    ]);
    for definition in shipped_definitions()? {
        let expected_review = sample_and_test.remove(&definition.model);
        let mut checked_review = false;
        for mut answers in definition.combinations() {
            let checked = definition.validate(&answers)?;
            let stack = checked.effective().stack();
            if expected_review {
                assert!(
                    stack.requires_repeat_review(),
                    "{} {:?}",
                    definition.path.display(),
                    answers.choices
                );
            }
            if stack.requires_repeat_review() {
                use analyte_config::RepeatedResults;
                assert_eq!(
                    checked.effective().repeated_results(),
                    Some(RepeatedResults::AlwaysAsk)
                );
                answers.repeated_results = Some(RepeatedResults::Automatic);
                let refused = definition
                    .validate(&answers)
                    .expect_err("automatic requires a documented run");
                assert!(
                    refused
                        .to_string()
                        .contains(RepeatedResults::NO_RUN_EVIDENCE),
                    "{refused}"
                );
                answers.repeated_results = None;
                // The wire identity is independent of Autolyser release, recovery and firmware choices.
                if checked_review && matches!(stack, analyte_config::Stack::Autolyser(_)) {
                    continue;
                }
                checked_review = true;
            }
            // The prior identity replays use the unconfirmed setting. Confirmed
            // patient delivery and repeat review are covered by patient-work-repeat.
            if !has_measurement_recipe(stack)
                || answers
                    .choices
                    .as_ref()
                    .and_then(|choices| choices.get("patient_work"))
                    .and_then(toml::Value::as_str)
                    == Some("yes")
            {
                continue;
            }
            replay_machine(
                &definition.model,
                &definition.text,
                ReplaySource::Identity,
                stack,
                &answers,
            )
            .await
            .map_err(|error| {
                format!(
                    "{} {:?}: {error}",
                    definition.path.display(),
                    answers.choices
                )
            })?;
            exercised += 1;
        }
    }
    assert!(exercised > 0, "no shipped measurement recipes exercised");
    assert!(
        sample_and_test.is_empty(),
        "missing reviewed definitions: {sample_and_test:?}"
    );
    Ok(())
}

// ADR 0040; BCI Link rev C pp. 4-5 to 4-7; Autolyser Operator's Manual Rev18 section 23.2.
#[test]
fn only_vidas_and_autolyser_require_a_patient_work_answer() -> Result<(), Error> {
    for definition in shipped_definitions()? {
        let choice = definition
            .details
            .choices
            .iter()
            .find(|c| c.kind == ChoiceKind::PatientWork);
        let expected = matches!(
            definition
                .model
                .to_str()
                .map(|p| p.replace('\\', "/"))
                .as_deref(),
            Some("biomerieux/vidas" | "dialab/autolyser")
        );
        assert_eq!(choice.is_some(), expected, "{}", definition.model.display());
        if let Some(choice) = choice {
            assert!(choice.suggested.is_none());
            let mut answers = definition
                .combinations()
                .into_iter()
                .next()
                .ok_or("missing answers")?;
            answers
                .choices
                .as_mut()
                .ok_or("missing choices")?
                .remove("patient_work");
            let error = definition
                .validate(&answers)
                .expect_err("the answer must be explicit");
            assert!(
                error.to_string().contains("choices.patient_work: no value"),
                "{error}"
            );
        }
    }
    Ok(())
}

// ADR 0012; ADR 0009; ADR 0034 decisions 5 to 7.
#[tokio::test]
async fn every_machine_validates_and_replays() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../machines");
    for definition in definitions(&root)? {
        let folder = definition.parent().ok_or("machine directory missing")?;
        let model = folder.strip_prefix(&root)?;
        assert_eq!(
            model.components().count(),
            2,
            "machines/<vendor>/<model> required"
        );
        replay_model(folder, model, &definition)
            .await
            .map_err(|error| format!("{}: {error}", definition.display()))?;
    }
    Ok(())
}

fn scoped_astm_replay() -> Result<(String, Header, Vec<Event>), Error> {
    let departure = include_str!("../../../core/config/tests/fixtures/departure.toml")
        .rewrite("astm_frame_limit", "astm_absent_h12_means_production")
        .rewrite("firmware=\"unknown\"", "firmware=\"test-1\"")
        .rewrite(
            "covers_unknown_firmware=true",
            "covers_unknown_firmware=false",
        )
        .rewrite(
            "guarantee=\"compatibility\"",
            "guarantee=\"absent_processing_id_production\"",
        );
    let text = include_str!("../../../core/config/examples/astm.toml")
        .rewrite("firmware = \"unknown\"", "firmware = \"test-1\"")
        .rewrite("deviations = []", &departure);
    let text = format!(
        "{text}{}",
        r#"
[software_version]
selector = "astm_sender_third_component"
source = "Synthetic version policy"
[software_version.bands]
checked = ["test-1"]
[[choices]]
kind = "software_version"
name = "software_version"
label = "Software version"
[[choices.values]]
value = "checked"
label = "Test version 1"
[[choices.values]]
value = "other"
label = "Other"
checked = false
"#
    );
    let header = Header {
        version: 1,
        stack: ["serial", "astm_lis01", "astm_link", "astm_lis02"].map(str::to_owned),
        machine: Some("synthetic".into()),
        software: None,
        evidence: recording::Evidence::Synthetic,
        de_identification: "Synthetic".into(),
        source: "ADR 0036 departure test".into(),
        exceptions: Vec::new(),
    };
    let event = |direction, bytes| Event {
        direction,
        bytes,
        time_ms: 0,
        link: None,
    };
    let ack = || event(Direction::HostToMachine, vec![6]);
    let mut events = vec![event(Direction::MachineToHost, vec![5]), ack()];
    let message = b"H|\\^&|||||||||||LIS2-A2|20261115120000\rP|1\rO|1|00012\rR|1|^^^SYN|12.30|mg/L||N||F\rL|1|N\r";
    let mut number = analyte_framing::astm::FrameNumber::FIRST;
    for record in message.split_inclusive(|byte| *byte == b'\r') {
        for frame in analyte_framing::astm::encode(record, number, Default::default())? {
            events.push(event(Direction::MachineToHost, frame));
            events.push(ack());
            number = number.next();
        }
    }
    events.push(event(Direction::MachineToHost, vec![4]));
    Ok((text, header, events))
}

// ADR 0036 (2026-11-28); CLSI LIS02-A2 §6.12.
#[tokio::test]
async fn replay_holds_empty_astm_processing_id_when_software_is_unchecked() -> Result<(), Error> {
    let (text, header, events) = scoped_astm_replay()?;
    for (version, enabled) in [("checked", true), ("other", false)] {
        let answers = ReplaySettings {
            choices: Some(toml::Table::from_iter([(
                "software_version".into(),
                version.into(),
            )])),
            interpretation: Some(ReplayInterpretation {
                receipts: 1,
                results: i64::from(enabled),
                deliveries: i64::from(enabled),
                enabled_departures: Some(i64::from(enabled)),
                failure_reason: (!enabled).then(|| "unknown processing mode".into()),
                ..ReplayInterpretation::default()
            }),
            ..ReplaySettings::default()
        };
        let checked = ready_definition(&text, &answers)?;
        let stack = checked.effective().stack();
        let astm = stack.astm_link().ok_or("ASTM link missing")?;
        assert_eq!(
            astm.settings().syntax().absent_processing().is_some(),
            enabled
        );
        replay_machine(
            Path::new("synthetic/astm"),
            &text,
            ReplaySource::Recording {
                events: &events,
                header: &header,
            },
            stack,
            &answers,
        )
        .await?;
    }
    Ok(())
}

// Autolyser manual Rev18 §§23.2–23.3 and §23.6. 8N1 is a test assumption.
#[test]
fn autolyser_response_bound_allows_the_maximum_report() -> Result<(), Error> {
    let definition = shipped_definitions()?
        .into_iter()
        .find(|definition| definition.model == Path::new("dialab/autolyser"))
        .ok_or("Autolyser definition missing")?;
    let answers = definition
        .combinations()
        .into_iter()
        .next()
        .ok_or("Autolyser setup choices missing")?;
    let config = definition.validate(&answers)?;
    let stack = config.effective().stack();
    let analyte_config::Stack::Autolyser(autolyser) = stack else {
        return Err("Autolyser stack missing".into());
    };
    let maximum_bytes: u32 = 49 + 11 * 999;
    let wire_ms = (maximum_bytes * 10 * 1_000).div_ceil(9_600);
    assert_eq!(
        autolyser.settings().frame_limit(),
        usize::try_from(maximum_bytes)?
    );
    assert!(autolyser.policy().response_ms > wire_ms);
    assert!(stack.timeouts().receive_timeout_ms() > wire_ms);
    assert!(stack.operation_timeout_ms() > wire_ms);
    Ok(())
}

async fn replay_model(folder: &Path, model: &Path, definition: &Path) -> Result<(), Error> {
    let record_only = definition.ends_with(analyte_config::RECORD_FILE);
    let directory = folder.join("recordings");
    let sidecar = folder.join("replay.toml");
    let mut settings: BTreeMap<String, ReplaySettings> = if sidecar.try_exists()? {
        toml::from_str(&std::fs::read_to_string(sidecar)?)?
    } else {
        BTreeMap::new()
    };
    if record_only && !directory.try_exists()? && settings.is_empty() {
        return Ok(());
    }
    let text = std::fs::read_to_string(definition)?;
    let mut paths = std::fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    assert!(!paths.is_empty(), "recordings directory is empty");
    for path in paths {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("recording name")?;
        let mut answers = settings.remove(name).unwrap_or_default();
        let result = async {
            if !path.is_file() || !name.ends_with(".rec.jsonl") {
                return Err("unexpected recordings entry".into());
            }
            let (header, events) =
                recording::read(std::fs::File::open(&path)?, recording::Limits::default())?;
            validate_gap(&events, answers.expected_gap.as_ref())?;
            if answers.all_software_versions {
                replay_versions(folder, model, &text, &header, &events, &mut answers).await
            } else if let Some(vendor) = answers.vendor_worklist.filter(|_| record_only) {
                // The fixture uses an order-enabled test peer. Check the shipped stack too.
                let name = model
                    .join("record.toml")
                    .to_string_lossy()
                    .replace('\\', "/");
                let site = recording_site("COM3", &answers, true)?;
                let layers = analyte_config::recording::load((&name, &text), ("site", &site))?
                    .effective()
                    .stack()
                    .layer_names();
                assert_eq!(header.stack, layers);
                replay_vendor_worklist(vendor, &header, &events).await
            } else if let Some(cache) = answers.order_cache {
                // The query exchange replays the synthetic HL7 definition with the
                // model's replay-orders.toml, for a ready or a blocked model alike.
                if answers.choices.is_some()
                    || answers.recording.is_some()
                    || answers.expected_gap.is_some()
                {
                    return Err("synthetic order replay takes no other replay settings".into());
                }
                record_display::replay(folder, &header, &events, cache).await
            } else if record_only {
                if answers.order_profile.is_some() || answers.interpretation.is_some() {
                    return Err("order and interpretation checks require a ready definition".into());
                }
                replay_record_only(model, "record.toml", &text, &header, &events, &answers).await
            } else {
                replay_ready(folder, model, &text, &header, &events, &answers).await
            }
        }
        .await;
        result.map_err(|error| format!("{name}: {error}"))?;
        tracing::info!(recording = %path.display(), "replayed machine recording");
    }
    assert!(
        settings.is_empty(),
        "replay.toml names unknown recordings: {:?}",
        settings.keys()
    );
    Ok(())
}

async fn replay_versions(
    folder: &Path,
    model: &Path,
    text: &str,
    header: &Header,
    events: &[Event],
    answers: &mut ReplaySettings,
) -> Result<(), Error> {
    let details = DefinitionDetails::parse(&model.to_string_lossy(), text)?;
    let version = details
        .choices
        .into_iter()
        .find(|choice| choice.kind == ChoiceKind::SoftwareVersion)
        .ok_or("the replay requires a software-version choice")?;
    let name = version.name.as_str();
    assert!(
        !answers.choices.get_or_insert_default().contains_key(name),
        "choose either one software version or all of them"
    );
    for value in version.values {
        let band = value.value.as_str();
        let unchecked = value.version_evidence == VersionEvidence::Unchecked
            && answers.unchecked_interpretation.is_some();
        if unchecked {
            std::mem::swap(
                &mut answers.interpretation,
                &mut answers.unchecked_interpretation,
            );
        }
        answers
            .choices
            .get_or_insert_default()
            .insert(name.into(), band.into());
        replay_ready(folder, model, text, header, events, answers)
            .await
            .map_err(|error| format!("software version {band}: {error}"))?;
        if unchecked {
            std::mem::swap(
                &mut answers.interpretation,
                &mut answers.unchecked_interpretation,
            );
        }
    }
    Ok(())
}

fn structured_config(root: &Path, mode: &str, send_ahead: bool) -> Result<Fixture, Error> {
    let path = config(root, true)?;
    let definition = analyte_fixtures::definition_path(root, "astm");
    let text = std::fs::read_to_string(&definition)?;
    let orders = structured_orders(mode, send_ahead, "synthetic")?;
    std::fs::write(definition, format!("{text}\n{orders}"))?;
    Ok(path)
}

fn structured_orders(mode: &str, send_ahead: bool, specimen_system: &str) -> Result<String, Error> {
    let mut order_settings: toml::Table =
        include_str!("../../../core/config/examples/orders.toml").parse()?;
    let orders = order_settings
        .get_mut("orders")
        .and_then(toml::Value::as_table_mut)
        .ok_or("orders table")?;
    orders.insert("send_ahead".into(), send_ahead.into());
    orders
        .get_mut("query")
        .and_then(toml::Value::as_table_mut)
        .ok_or("query table")?
        .insert("deadline_ms".into(), 30_000.into());
    if mode == "cobas" {
        orders.insert("specimen_system".into(), specimen_system.into());
    }
    let astm = orders
        .get_mut("astm")
        .and_then(toml::Value::as_table_mut)
        .ok_or("ASTM table")?;
    astm.insert("profile".into(), mode.into());
    if mode == "cobas" {
        if send_ahead {
            astm.insert("batch_container".into(), "MC".into());
        }
        astm.insert("receiver".into(), "cobas-e411".into());
        astm.insert("action_code".into(), "A".into());
        astm.insert(
            "specimen_type".into(),
            "group='order'\nrecord='O'\nfield=16\ncomponent=1\nrepetition=1"
                .parse::<toml::Table>()?
                .into(),
        );
    }
    Ok(toml::to_string(&order_settings)?)
}

fn structured_order(id: &str, assay: &str) -> serde_json::Value {
    structured_order_for(id, assay, "synthetic", "synthetic", "astm")
}

fn structured_order_for(
    id: &str,
    assay: &str,
    test_system: &str,
    specimen_system: &str,
    machine: &str,
) -> serde_json::Value {
    serde_json::json!({
        "id": id, "version": 1, "state": "requested",
        "sample_id": "009184",
        "tests": [
            { "namespace": test_system, "value": "271", "dilution_ratio": 50 },
            { "namespace": test_system, "value": assay }
        ],
        "specimen_type": {"namespace": specimen_system, "value": "2"},
        "priority": "routine", "target_analyzers": [machine],
        "expires_at": null, "tombstone": false
    })
}

async fn structured_reference(root: &Path, docs: &[serde_json::Value]) -> Result<Reference, Error> {
    let reference = Reference::start(
        &root.join("receiver.db"),
        TcpListener::bind("127.0.0.1:0").await?,
        false,
    )
    .await?;
    seed_structured_orders(&reference, docs).await?;
    Ok(reference)
}

async fn seed_structured_orders(
    reference: &Reference,
    docs: &[serde_json::Value],
) -> Result<(), Error> {
    let orders = docs
        .iter()
        .map(|doc| -> Result<_, Error> { Ok(analyte_contract::decode(&serde_json::to_vec(doc)?)?) })
        .collect::<Result<Vec<_>, _>>()?;
    reference.receiver.seed(orders).await?;
    Ok(())
}

// Roche cobas e 411 HIM v2.3 Tables 11–17 and §7. Only the test peer has orders.
struct ReplayOrders {
    settings: String,
    order: serde_json::Value,
}

impl ReplayOrders {
    fn for_stack(
        profile: analyte_config::AstmOrderProfile,
        stack: &analyte_config::Stack,
    ) -> Result<Self, Error> {
        use analyte_config::{AstmOrderProfile, RecordTransport, Stack};
        let Stack::Astm(RecordTransport::Stream(astm)) = stack else {
            return Err("structured orders require an ASTM link".into());
        };
        assert!(
            astm.orders().is_none(),
            "documented definition keeps orders disabled"
        );
        let mode = match profile {
            AstmOrderProfile::Elecsys => "elecsys",
            AstmOrderProfile::Cobas => "cobas",
        };
        let test_system = astm.settings().codes().test_system.as_str();
        let specimen_system = "roche.cobas-e411.specimen";
        Ok(Self {
            settings: structured_orders(mode, false, specimen_system)?,
            order: structured_order_for(
                "order-structured",
                "802",
                test_system,
                specimen_system,
                "fixture",
            ),
        })
    }
}

// Roche cobas e 411 HIM v2.3 Tables 11-17; AGENTS.md clinical rule 9.
#[tokio::test]
async fn structured_queries_without_a_sample_return_query_error() -> Result<(), Error> {
    for mode in ["cobas", "elecsys"] {
        assert_structured_query_error(mode, "", &[structured_order("order-structured", "802")])
            .await?;
    }
    Ok(())
}

// Roche cobas e 411 HIM v2.3 section 17; Analyte ORDERS.md, structured ASTM orders.
#[tokio::test]
async fn structured_queries_refuse_two_lists_for_one_sample() -> Result<(), Error> {
    let orders = [
        structured_order("first-list", "802"),
        structured_order("second-list", "803"),
    ];
    for mode in ["cobas", "elecsys"] {
        assert_structured_query_error(mode, "009184", &orders).await?;
    }
    Ok(())
}

async fn assert_structured_query_error(
    mode: &str,
    sample: &str,
    orders: &[serde_json::Value],
) -> Result<(), Error> {
    let temp = tempfile::tempdir()?;
    let path = structured_config(temp.path(), mode, false)?;
    let reference = structured_reference(temp.path(), orders).await?;
    let running = Running::start(&path, &reference.url, "synthetic-api").await?;
    let result = async {
        wait_feed(&path).await?;
        let mut peer = connect(&path, "astm").await?;
        let coordinates = if mode == "cobas" {
            format!("^^{sample}^0083^@19^04^^S1^MC")
        } else {
            format!("^{sample}^0083^@19^04^^SAMPLE^REDUCED")
        };
        let query = format!("H|\\^&||||||||||P||\rQ|1|{coordinates}||ALL||||||||O\rL|1|N\r");
        astm(&mut peer, query.as_bytes()).await?;
        let reply = receive_astm_orders(&mut peer).await?;
        let text = std::str::from_utf8(&reply)?;
        let records = text.split_terminator('\r').collect::<Vec<_>>();
        let [header, terminator] = records.as_slice() else {
            return Err(format!("{mode}: expected H and L records, got {records:?}").into());
        };
        assert!(header.starts_with("H|"), "{mode}: {header}");
        assert_eq!(*terminator, "L|1|Q", "{mode}");
        let reserved: i64 =
            database(&path)?
                .query_row("SELECT count(*) FROM machine_orders", [], |row| row.get(0))?;
        assert_eq!(
            reserved, 0,
            "{mode}: no order was eligible for this response"
        );
        Ok::<_, Error>(())
    }
    .await;
    running.stop().await?;
    reference.close().await?;
    result
}

// Roche cobas e 411 HIM v2.3 section 17; AGENTS.md clinical rule 8.
// ASTM frame ACKs do not establish what the analyzer did with a batch.
#[tokio::test]
async fn cobas_send_ahead_without_application_confirmation_stays_uncertain() -> Result<(), Error> {
    let temp = tempfile::tempdir()?;
    let path = structured_config(temp.path(), "cobas", true)?;
    let reference =
        structured_reference(temp.path(), &[structured_order("order-structured", "802")]).await?;
    let running = Running::start(&path, &reference.url, "synthetic-api").await?;
    let result = async {
        wait_feed(&path).await?;
        let mut peer = connect(&path, "astm").await?;
        let reply = receive_astm_orders(&mut peer).await?;
        let text = std::str::from_utf8(&reply)?;
        assert!(text.contains("|TSDWN^BATCH|"), "{text:?}");
        assert!(text.contains("\rO|1|009184|"), "{text:?}");
        assert!(text.ends_with("\rL|1|N\r"), "{text:?}");
        wait_database_count(
            &path,
            "SELECT count(*) FROM machine_orders WHERE order_id=?1 AND state != 'Sending'",
            ["order-structured"],
            1,
        )
        .await?;
        let (state, reason): (String, String) = database(&path)?.query_row(
            "SELECT state, source_code FROM machine_orders WHERE order_id=?1",
            ["order-structured"],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        assert_eq!(state, "Uncertain");
        assert_eq!(reason, "ASTM-transfer-confirmed-replacement-unverified");
        Ok::<_, Error>(())
    }
    .await;
    running.stop().await?;
    reference.close().await?;
    result
}

// VIDAS BCI guide C pp. 3-2 and 4-4 to 4-6; Autolyser Rev18 section 23.1.
async fn replay_vendor_worklist(
    vendor: VendorWorklist,
    header: &Header,
    events: &[Event],
) -> Result<(), Error> {
    let temp = tempfile::tempdir()?;
    let (machine, base, policy, mut order, state, code) = match vendor {
        VendorWorklist::Vidas => (
            "vidas",
            include_str!("../../../core/config/examples/vidas_literal.toml").rewrite(
                "download = false",
                "download = true\ndilution_required_assays = ['TEST']",
            ),
            "priorities = [{app='routine',machine='R'}]",
            serde_json::json!({
                "id":"synthetic-worklist", "version":1, "state":"requested",
                "sample_id":"000Ab12", "priority":"routine", "target_analyzers":["vidas"],
                "expires_at":null, "tombstone":false,
                "tests": [
                    {"namespace":"synthetic", "value":"TEST", "dilution_ratio":5},
                    {"namespace":"synthetic", "value":"SUB"}
                ],
                "patient": {
                    "id":{"namespace":"synthetic","value":"000PatA"},
                    "name":"Synthetic", "birth_date":"2000-02-29", "sex_code":"F"
                },
                "sample_origin":"LAB1"
            }),
            "Sent",
            "VIDAS-transfer-confirmed",
        ),
        VendorWorklist::Autolyser => (
            "autolyser",
            include_str!("../../../core/config/examples/autolyser.toml")
                .rewrite("download = false", "download = true"),
            "priorities = [{app='routine',machine='T'}]\nspecimen_system = 'synthetic'\nclone = false",
            serde_json::from_slice(include_bytes!(
                "../../../../docs/contract/vectors/order-context.json"
            ))?,
            "Accepted",
            "Autolyser-insertion-confirmed-position-03",
        ),
    };
    if matches!(vendor, VendorWorklist::Autolyser) {
        *order
            .pointer_mut("/specimen_type/value")
            .ok_or("specimen code")? = "S".into();
    }
    let text =
        format!("{base}\n[orders]\nsend_ahead=true\npatient_namespace='synthetic'\n{policy}");
    let path = vendor_config(temp.path(), machine, &text)?;
    let reference = Reference::start(
        &temp.path().join("receiver.db"),
        TcpListener::bind("127.0.0.1:0").await?,
        false,
    )
    .await?;
    reference
        .receiver
        .seed(vec![analyte_contract::decode(&serde_json::to_vec(
            &order,
        )?)?])
        .await?;
    let running = Running::start(&path, &reference.url, "synthetic-api").await?;
    let result = async {
        wait_feed(&path).await?;
        let mut peer = connect(&path, machine).await?;
        analyte_sim::replay(&mut peer, events, &header.exceptions, HANG_GUARD).await?;
        wait_database_count(
            &path,
            "SELECT count(*) FROM machine_orders WHERE state = ?1 AND source_code = ?2",
            [state, code],
            1,
        )
        .await
    }
    .await;
    running.stop().await?;
    reference.close().await?;
    result
}

async fn replay_ready(
    folder: &Path,
    model: &Path,
    text: &str,
    header: &Header,
    events: &[Event],
    answers: &ReplaySettings,
) -> Result<(), Error> {
    let checked = ready_definition(text, answers)?;
    let stack = checked.effective().stack();
    assert_eq!(header.stack, stack.layer_names(), "recording stack");
    if let Some(vendor) = answers.vendor_worklist {
        return replay_vendor_worklist(vendor, header, events).await;
    }
    readme(
        &folder.join("README.md"),
        checked.effective().machine().evidence.level,
    )?;
    replay_machine(
        model,
        text,
        ReplaySource::Recording { events, header },
        stack,
        answers,
    )
    .await
}

// YHLO LIS V1.1 §1.1; iFlash 1200 service manual §6.3.2.1.
#[test]
fn iflash_departures_apply_only_to_the_documented_software_band() -> Result<(), Error> {
    let definition = include_str!("../../../../machines/yhlo/iflash-1200/machine.toml");
    for mode in ["one-way", "two-way"] {
        for (version, departures) in [("v1-01-10-01-10", 4), ("other", 0)] {
            let settings = format!(
                "[choices]\ncommunication_type = '{mode}'\nencoding = 'ascii'\nsoftware_version = '{version}'"
            );
            let answers = toml::from_str(&settings)?;
            let validated = ready_definition(definition, &answers)?;
            assert_eq!(validated.effective().machine().deviations.len(), departures);
            let analyte_config::Stack::Hl7(analyte_config::RecordTransport::Stream(stack)) =
                validated.effective().stack()
            else {
                return Err("expected an HL7 stream stack".into());
            };
            assert!(stack.orders().is_none());
            assert_eq!(stack.refuses_record_queries(), departures == 4);
        }
    }
    Ok(())
}

/// Loads a shipped `machine.toml` with the replay's site choices, as a lab PC would.
fn ready_definition(
    text: &str,
    answers: &ReplaySettings,
) -> Result<analyte_config::Validated, Error> {
    if answers.recording.is_some() {
        return Err("use choices to supply site answers for machine.toml".into());
    }
    let raw: toml::Table = text.parse()?;
    let kind = transport_kind(&raw)?;
    let endpoint = match kind {
        "watched_folder" => std::env::temp_dir().to_string_lossy().into_owned(),
        "serial" => "COM3".into(),
        _ => "127.0.0.1:5600".into(),
    };
    let site = site(&endpoint, answers, kind == "serial")?;
    Ok(Draft::load(
        ("machine", text),
        ("site", &site),
        ("overrides", "schema_version=1"),
    )?
    .validate()?)
}

fn transport_kind(table: &toml::Table) -> Result<&str, Error> {
    table
        .get("transport")
        .and_then(|transport| transport.get("kind"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| "transport.kind missing".into())
}

const SERIAL_SETTINGS: &str =
    "baud=9600\ndata_bits=8\nparity='none'\nstop_bits=1\nflow_control='none'";

// Roche e 411 HIM v2.3 §3 Tables 1–3 and v2.2 §B.
#[test]
fn cobas_serial_settings_match_condition_choices() -> Result<(), Error> {
    for baud in [4800, 9600, 19200] {
        for (bits, parity, stops) in [
            (7, "even", 2),
            (7, "odd", 2),
            (7, "even", 1),
            (7, "odd", 1),
            (8, "none", 2),
            (8, "none", 1),
            (8, "even", 1),
            (8, "odd", 1),
        ] {
            for result in cobas_serial_config(baud, bits, parity, stops)? {
                result?;
            }
        }
    }
    for (baud, bits, parity, stops, reason) in [
        (38400, 8, "none", 1, "machine-supported baud rate"),
        (9600, 7, "none", 2, "supported combination"),
        (9600, 8, "even", 2, "supported combination"),
        (9600, 6, "odd", 1, "supported combination"),
    ] {
        for result in cobas_serial_config(baud, bits, parity, stops)? {
            let error = result.expect_err("unsupported serial setting must be refused");
            assert!(error.to_string().contains(reason), "{error}");
        }
    }
    Ok(())
}

fn cobas_serial_config(
    baud: u32,
    bits: u8,
    parity: &str,
    stops: u8,
) -> Result<[Result<analyte_config::Validated, analyte_config::Error>; 2], Error> {
    let definition = include_str!("../../../../machines/roche/cobas-e411/machine.toml");
    let machine = ("cobas-e411/machine.toml", definition);
    let choices = "[choices]\nprotocol_type='cobas'\nsoftware_version='him_v22_v23'";
    let answers = toml::from_str(choices)?;
    let serial = format!(
        "[serial]\nbaud={baud}\ndata_bits={bits}\nparity='{parity}'\nstop_bits={stops}\nflow_control='hardware'"
    );
    let normal = format!("{}\n{serial}\n", site("COM3", &answers, false)?);
    let capture = format!(
        "schema_version=1\nretention='keep'\nendpoint='COM3'\n{serial}\n[recording]\nanalyzer_mode='cobas'"
    );
    Ok([
        Draft::load(
            machine,
            ("site", &normal),
            ("overrides", "schema_version=1"),
        )
        .and_then(Draft::validate),
        analyte_config::recording::load(machine, ("site", &capture)),
    ])
}

fn recording_site(endpoint: &str, answers: &ReplaySettings, serial: bool) -> Result<String, Error> {
    let mut site: toml::Table = toml::from_str("schema_version=1\nretention='keep'")?;
    site.insert("endpoint".into(), endpoint.into());
    site.insert(
        "recording".into(),
        answers.recording.clone().unwrap_or_default().into(),
    );
    if serial {
        site.insert(
            "serial".into(),
            SERIAL_SETTINGS.parse::<toml::Table>()?.into(),
        );
    }
    Ok(toml::to_string(&site)?)
}

async fn replay_record_only(
    model: &Path,
    definition_file: &str,
    text: &str,
    header: &Header,
    events: &[Event],
    answers: &ReplaySettings,
) -> Result<(), Error> {
    if answers.choices.is_some() {
        return Err("record.toml replay takes recording answers instead of choices".into());
    }
    let gap = answers.expected_gap.as_ref();
    let mut definition: toml::Table = text.parse()?;
    let serial = transport_kind(&definition)? == "serial";
    let definition_path = model.join(definition_file);
    let definition_name = definition_path.to_string_lossy().replace('\\', "/");
    let saved_name = model
        .join("record.toml")
        .to_string_lossy()
        .replace('\\', "/");
    let original_site = recording_site(
        if serial { "COM3" } else { "127.0.0.1:5600" },
        answers,
        serial,
    )?;
    let validated =
        analyte_config::recording::load((&definition_name, text), ("site", &original_site))?;
    assert!(validated.effective().records_only());
    let stack = validated.effective().stack();
    assert_eq!(header.stack, stack.layer_names(), "recording stack");

    // Keep the model key and protocol settings when replacing the physical link.
    if serial {
        definition.insert(
            "transport".into(),
            "kind='tcp_server'".parse::<toml::Table>()?.into(),
        );
    }
    let temp = tempfile::tempdir()?;
    std::fs::create_dir_all(temp.path().join(model))?;
    std::fs::write(
        temp.path().join(definition_path),
        toml::to_string(&definition)?,
    )?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let endpoint = listener.local_addr()?;
    std::fs::write(
        temp.path().join("site.toml"),
        recording_site(&endpoint.to_string(), answers, false)?,
    )?;
    let path = temp.path().join("program.toml");
    std::fs::write(
        &path,
        analyte_fixtures::program(&format!(
            "[[machines]]\nid='fixture'\ndefinition='{saved_name}'\nsite='site.toml'\n"
        )),
    )?;
    let mut program = Program::load(&path)?;
    program.set_loopback_listener_for_test("fixture", listener)?;
    program.set_shutdown_io_budget_for_test(analyte_fixtures::STORE_BUDGET)?;
    let running = Running::start_program(program, "synthetic-api").await?;
    let result = async {
        let mut peer = connect(&path, "fixture").await?;
        let deadline = Duration::from_millis(u64::from(stack.operation_timeout_ms()));
        let replayed = analyte_sim::replay(&mut peer, events, &header.exceptions, deadline).await;
        check_replies(replayed, gap)?;
        peer.shutdown().await?;
        let mut extra = [0];
        let read = tokio::time::timeout(HANG_GUARD, peer.read(&mut extra)).await??;
        if read != 0 {
            return Err(format!("unscripted host byte: {extra:02x?}").into());
        }
        Ok::<_, Error>(())
    }
    .await;
    running.stop().await?;
    result?;
    assert_recorded(&path, events)
}

// BM500 LIS protocol §§3.3.1–3.3.2 and ADR 0034: a saved Record only
// connection follows the promoted definition and preserves the bytes and QC ACK.
#[tokio::test(flavor = "multi_thread")]
async fn lumi_legacy_recording_uses_bm500_result_envelope() -> Result<(), Error> {
    let model = Path::new("boule/swelab-lumi");
    let text = include_str!("../../../../machines/boule/swelab-lumi/machine.toml");
    let fixture = include_bytes!(
        "../../../../machines/boule/swelab-lumi/recordings/quality-control.rec.jsonl"
    );
    let (mut header, events) = recording::read(fixture.as_slice(), recording::Limits::default())?;
    let answers = ReplaySettings::default();
    let site = recording_site("127.0.0.1:5600", &answers, false)?;
    let recording =
        analyte_config::recording::load(("boule/swelab-lumi/machine.toml", text), ("site", &site))?;
    header.stack = recording
        .effective()
        .stack()
        .layer_names()
        .map(str::to_owned);
    replay_record_only(model, "machine.toml", text, &header, &events, &answers).await
}

fn validate_gap(events: &[Event], gap: Option<&ExpectedGap>) -> Result<(), Error> {
    if let Some(gap) = gap {
        // The full inbound conversation must still reach the durable store.
        let last = events.iter().rposition(|event| event.link.is_none());
        if gap.reason.trim().is_empty()
            || last != Some(gap.reply_event)
            || !events
                .get(gap.reply_event)
                .is_some_and(|event| event.direction == Direction::HostToMachine)
        {
            return Err(
                "expected_gap needs a reason and must name the final wire event (a host reply)"
                    .into(),
            );
        }
    }
    Ok(())
}

fn check_replies(
    result: Result<(), analyte_sim::Error>,
    gap: Option<&ExpectedGap>,
) -> Result<(), Error> {
    match (result, gap) {
        (Ok(()), None) => Ok(()),
        (Ok(()), Some(gap)) => Err(format!("remove resolved expected gap: {}", gap.reason).into()),
        (Err(analyte_sim::Error::Deadline(event)), Some(gap))
            if event == gap.reply_event && matches!(gap.failure, MissingReply::Deadline) =>
        {
            tracing::warn!(event, reason = %gap.reason, "expected reply deadline");
            Ok(())
        }
        (Err(analyte_sim::Error::Io { event, source }), Some(gap))
            if event == gap.reply_event
                && matches!(gap.failure, MissingReply::Disconnect)
                && source.kind() == std::io::ErrorKind::UnexpectedEof =>
        {
            tracing::warn!(event, reason = %gap.reason, "expected disconnect before reply");
            Ok(())
        }
        (Err(error), _) => Err(error.into()),
    }
}

// ADR 0009 replay amendment: a known gap expires as soon as the reply matches.
#[test]
fn expected_gap_requires_the_named_failure() {
    let gap = ExpectedGap {
        reason: "synthetic missing reply".into(),
        reply_event: 1,
        failure: MissingReply::Deadline,
    };
    assert!(check_replies(Err(analyte_sim::Error::Deadline(1)), Some(&gap)).is_ok());
    assert!(check_replies(Err(analyte_sim::Error::Deadline(0)), Some(&gap)).is_err());
    assert!(check_replies(Ok(()), Some(&gap)).is_err());
}

fn assert_recorded(path: &Path, events: &[Event]) -> Result<(), Error> {
    let expected: Vec<_> = events
        .iter()
        .filter(|event| event.link.is_none() && event.direction == Direction::MachineToHost)
        .flat_map(|event| event.bytes.iter().copied())
        .collect();
    let db = database(path)?;
    let mut query = db.prepare("SELECT metadata, raw FROM receipts ORDER BY rowid")?;
    let mut kept = Vec::new();
    for row in query.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
    })? {
        let (metadata, bytes) = row?;
        let metadata: analyte_model::ReceiptMetadata = serde_json::from_str(&metadata)?;
        assert_eq!(
            metadata.driver.namespace.as_str(),
            analyte_config::recording::RECORD_DRIVER
        );
        kept.extend(bytes);
    }
    assert_eq!(kept, expected, "every inbound byte is kept in order");
    for sql in [
        "SELECT count(*) FROM interpretations",
        "SELECT count(*) FROM outbox",
        "SELECT count(*) FROM machine_orders",
    ] {
        let count: i64 = db.query_row(sql, [], |row| row.get(0))?;
        assert_eq!(count, 0, "{sql}");
    }
    Ok(())
}

enum ReplaySource<'a> {
    Recording {
        events: &'a [Event],
        header: &'a Header,
    },
    Identity,
}

async fn replay_machine(
    model: &Path,
    definition: &str,
    source: ReplaySource<'_>,
    stack: &analyte_config::Stack,
    answers: &ReplaySettings,
) -> Result<(), Error> {
    let temp = tempfile::tempdir()?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let endpoint = listener.local_addr()?;
    let folder = stack.transport_kind() == analyte_config::TransportKind::WatchedFolder;
    let incoming = temp.path().join("incoming");
    std::fs::create_dir(&incoming)?;
    let endpoint = if folder {
        incoming.to_string_lossy().into_owned()
    } else {
        endpoint.to_string()
    };
    let definition_path = model.join("machine.toml");
    let name = definition_path.to_string_lossy().replace('\\', "/");
    std::fs::create_dir_all(temp.path().join(model))?;
    std::fs::write(temp.path().join(definition_path), definition)?;
    std::fs::write(
        temp.path().join("site.toml"),
        site(&endpoint, answers, false)?,
    )?;
    // Real framing, syntax, mapping and storage run over a loopback connection.
    // Explicit structured-order fixtures opt in with a test-only override.
    let orders = answers
        .order_profile
        .map(|profile| ReplayOrders::for_stack(profile, stack))
        .transpose()?;
    std::fs::write(
        temp.path().join("overrides.toml"),
        if folder {
            "schema_version=1".into()
        } else {
            format!(
                "schema_version=1\n[transport]\nkind='tcp_server'\noperation_timeout_ms={}\n{}",
                stack.operation_timeout_ms(),
                orders
                    .as_ref()
                    .map_or("", |orders| orders.settings.as_str()),
            )
        },
    )?;
    let path = temp.path().join("program.toml");
    std::fs::write(
        &path,
        analyte_fixtures::program(&format!(
            "[[machines]]\nid='fixture'\ndefinition='{name}'\nsite='site.toml'\noverrides='overrides.toml'\n",
        )),
    )?;
    let mut program = Program::load(&path)?;
    if !folder {
        program.set_loopback_listener_for_test("fixture", listener)?;
    }
    let deadline = Duration::from_millis(u64::from(
        program
            .machines()
            .first()
            .ok_or("machine absent")?
            .snapshot()
            .effective()
            .stack()
            .timeouts()
            .send_timeout_ms(),
    ));
    let reference = Reference::start(
        &temp.path().join("reference.db"),
        TcpListener::bind("127.0.0.1:0").await?,
        false,
    )
    .await?;
    if let Some(orders) = &orders {
        seed_structured_orders(&reference, std::slice::from_ref(&orders.order)).await?;
    }
    program.set_loopback_destination_for_test("demo", reference.url.clone())?;
    let running = Running::start_program(program, "synthetic-api").await?;
    let replayed = async {
        if orders.is_some() {
            wait_feed(&path).await?;
        }
        let incoming = folder.then_some(incoming.as_path());
        match source {
            ReplaySource::Recording { events, header } => {
                replay_ready_events(&path, incoming, events, header, answers, deadline).await
            }
            ReplaySource::Identity => replay_identity(&path, incoming, stack).await,
        }
    }
    .await;
    let stopped = running.stop().await;
    reference.close().await?;
    replayed?;
    stopped
}

async fn replay_ready_events(
    path: &Path,
    incoming: Option<&Path>,
    events: &[Event],
    header: &Header,
    answers: &ReplaySettings,
    deadline: Duration,
) -> Result<(), Error> {
    if let Some(incoming) = incoming {
        replay_file(path, incoming, events).await?;
    } else {
        replay_ready_streams(path, events, header, answers, deadline).await?;
    }
    if answers.order_profile.is_some() {
        wait_database_count(
            path,
            "SELECT count(*) FROM machine_orders WHERE state = 'Uncertain' AND source_code = 'ASTM-transfer-confirmed-replacement-unverified'",
            [],
            1,
        )
        .await?;
    }
    if let Some(expected) = &answers.interpretation {
        verify_interpretation(path, expected, events).await?;
    }
    Ok(())
}

async fn replay_ready_streams(
    path: &Path,
    events: &[Event],
    header: &Header,
    answers: &ReplaySettings,
    deadline: Duration,
) -> Result<(), Error> {
    if header
        .exceptions
        .iter()
        .any(|exception| exception.event >= events.len())
    {
        return Err("replay exception points outside the recording".into());
    }
    let mut start: usize = 0;
    for session in events.split_inclusive(|event| event.link == Some(Link::Disconnect)) {
        let exceptions: Vec<_> = header
            .exceptions
            .iter()
            .filter_map(|exception| {
                let event = exception.event.checked_sub(start)?;
                (event < session.len()).then(|| recording::Exception {
                    event,
                    ..exception.clone()
                })
            })
            .collect();
        let mut peer = connect(path, "fixture").await?;
        // BCI Link C pp. 3-2 to 3-4: wait with the link open, before the first ENQ.
        if let Some(ms) = answers.initial_idle_ms.filter(|_| start == 0) {
            let wait = Duration::from_millis(u64::from(ms));
            assert!(wait < HANG_GUARD, "replay idle wait must be bounded");
            tokio::time::sleep(wait).await;
        }
        let replayed = analyte_sim::replay(&mut peer, session, &exceptions, deadline).await;
        check_replies(replayed, answers.expected_gap.as_ref())?;
        if answers.interpretation.is_some() {
            peer.shutdown().await?;
            let mut extra = [0];
            let read = tokio::time::timeout(HANG_GUARD, peer.read(&mut extra)).await??;
            assert_eq!(read, 0, "unscripted host byte: {extra:02x?}");
        }
        start = start
            .checked_add(session.len())
            .ok_or("replay event index overflow")?;
    }
    Ok(())
}

async fn verify_interpretation(
    path: &Path,
    expected: &ReplayInterpretation,
    events: &[Event],
) -> Result<(), Error> {
    wait_database_count(
        path,
        "SELECT count(*) FROM interpretations",
        [],
        expected.receipts,
    )
    .await?;
    {
        let db = database(path)?;
        let results: i64 = db.query_row(
            "SELECT coalesce(sum(json_array_length(evidence, '$.outcome.Results')), 0) FROM interpretations",
            [],
            |row| row.get(0),
        )?;
        if results != expected.results {
            let failure = db.query_row(
                "SELECT json_extract(evidence, '$.outcome.Failed') FROM interpretations WHERE json_type(evidence, '$.outcome.Failed') = 'text' LIMIT 1",
                [],
                |row| row.get::<_, String>(0),
            );
            return Err(format!(
                "expected {} retained results, got {results}; mapping failure: {failure:?}",
                expected.results,
            )
            .into());
        }
        if let Some(enabled) = expected.enabled_departures {
            let actual: i64 = db.query_row(
                "SELECT sum(json_array_length(evidence, '$.departures.enabled')) FROM interpretations",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(actual, enabled, "recorded enabled departures");
        }
        if let Some(reason) = &expected.failure_reason {
            let actual: String = db.query_row(
                "SELECT json_extract(evidence, '$.outcome.Failed') FROM interpretations",
                [],
                |row| row.get(0),
            )?;
            assert!(actual.contains(reason), "{actual}");
        }
        let deliveries: i64 = db.query_row(
            "SELECT count(*) FROM outbox WHERE kind = 'result'",
            [],
            |row| row.get(0),
        )?;
        if deliveries != expected.deliveries {
            return Err(format!(
                "expected {} result deliveries, got {deliveries}",
                expected.deliveries
            )
            .into());
        }
        check_reading_fields(&db, expected, events)?;
        if let Some(reason) = &expected.review_reason {
            let reviews: i64 = db.query_row(
                "SELECT count(*) FROM parked WHERE resolution IS NULL AND instr(evidence, ?1) > 0",
                [reason],
                |row| row.get(0),
            )?;
            if reviews != 1 {
                return Err(
                    format!("expected one open review matching {reason:?}, got {reviews}").into(),
                );
            }
        }
        if let Some(reason) = &expected.absent_review_reason {
            let reviews: i64 = db.query_row(
                "SELECT count(*) FROM parked WHERE instr(evidence, ?1) > 0",
                [reason],
                |row| row.get(0),
            )?;
            assert_eq!(reviews, 0, "unexpected review matching {reason:?}");
        }
        if let Some(part) = &expected.part {
            part.verify(&db)?;
        }
    }
    if expected.deliveries > 0 {
        wait_database_count(
            path,
            "SELECT count(*) FROM outbox WHERE kind = 'result' AND state = 'done'",
            [],
            expected.deliveries,
        )
        .await?;
    }
    Ok(())
}

impl ReplayPart {
    fn verify(&self, db: &rusqlite::Connection) -> Result<(), Error> {
        use analyte_model::{DilutionApplied, QcClass, TimePrecision, ValueInterpretation};
        let evidence: String = db.query_row(
            "SELECT evidence FROM interpretations WHERE json_type(evidence, '$.outcome.Results') = 'array'",
            [],
            |row| row.get(0),
        )?;
        let interpretation: analyte_store::Interpretation = serde_json::from_str(&evidence)?;
        let analyte_store::Reading::Results(results) = interpretation.outcome else {
            return Err("expected structured result".into());
        };
        let [result] = results.as_slice() else {
            return Err("expected one result in interpretation".into());
        };
        let [part] = result.parts.as_slice() else {
            return Err("expected one result part".into());
        };
        let [value] = part.values.as_slice() else {
            return Err("expected one value".into());
        };
        assert_eq!(part.test.value.as_str(), self.assay);
        assert_eq!(value.original.as_str(), self.value);
        if self.value_is_text {
            assert_eq!(*value.parsed(), ValueInterpretation::Text);
        }
        if let Some(expected) = &self.dilution {
            let dilution = part.dilution.as_ref().ok_or("expected dilution")?;
            assert_eq!(
                dilution
                    .original
                    .as_ref()
                    .ok_or("original dilution")?
                    .as_str(),
                expected
            );
            assert_eq!(dilution.factor, None);
            assert_eq!(dilution.applied, DilutionApplied::Unknown);
        }
        if let Some(expected) = &self.unrecognized_completion {
            let [completion] = part.times.as_slice() else {
                return Err("expected one source time".into());
            };
            assert_eq!(completion.time.original.as_str(), expected);
            assert_eq!(completion.time.parsed, None);
            assert_eq!(completion.time.precision, TimePrecision::Unknown);
        }
        if let Some(expected) = &self.control_name {
            let details = part.details.as_ref().ok_or("expected control details")?;
            assert_eq!(
                details
                    .control_name
                    .as_ref()
                    .ok_or("control name")?
                    .as_str(),
                expected
            );
            assert_eq!(part.qc_class, QcClass::Control);
            assert!(result.sample.is_none());
        }
        Ok(())
    }
}

fn check_reading_fields(
    db: &rusqlite::Connection,
    expected: &ReplayInterpretation,
    events: &[Event],
) -> Result<(), Error> {
    if expected.held {
        let without_review: i64 = db.query_row(
            "SELECT count(*) FROM interpretations WHERE NOT EXISTS (
                SELECT 1 FROM parked, json_each(parked.evidence, '$.targets') AS target
                WHERE resolution IS NULL AND target.value = json_extract(interpretations.receipt, '$')
            )",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(
            without_review, 0,
            "interpretations without an open review item"
        );
    }
    for (path, value) in &expected.fields {
        let stored: String = db.query_row(
            "SELECT json_extract(evidence, ?1) FROM interpretations WHERE json_extract(evidence, ?1) IS NOT NULL",
            [path],
            |row| row.get(0),
        )?;
        assert_eq!(stored, *value, "{path}");
    }
    for path in &expected.null_fields {
        let present: i64 = db.query_row(
            "SELECT count(*) FROM interpretations WHERE json_extract(evidence, ?1) IS NOT NULL",
            [path],
            |row| row.get(0),
        )?;
        assert_eq!(present, 0, "{path}");
    }
    if let Some(index) = expected.journal_event {
        let event = events.get(index).ok_or("journaled event is missing")?;
        assert_eq!(event.direction, Direction::MachineToHost);
        let stored: i64 = db.query_row(
            "SELECT count(*) FROM receipts WHERE raw = ?1",
            [&event.bytes],
            |row| row.get(0),
        )?;
        assert_eq!(stored, 1, "merged transport bytes were journaled once");
    }
    if let Some(index) = expected.raw_response_event {
        let response = events.get(index).ok_or("raw response event is missing")?;
        assert_eq!(response.direction, Direction::MachineToHost);
        let stored: i64 = db.query_row(
            "SELECT count(*) FROM interpretations JOIN receipts ON receipt = receipts.id WHERE raw = ?1",
            [&response.bytes],
            |row| row.get(0),
        )?;
        assert_eq!(stored, 1, "original response");
    }
    Ok(())
}

fn site(endpoint: &str, answers: &ReplaySettings, serial: bool) -> Result<String, Error> {
    let mut site: toml::Table =
        toml::from_str(include_str!("../../../core/config/examples/site.toml"))?;
    site.insert("endpoint".into(), toml::Value::String(endpoint.into()));
    if let Some(choices) = &answers.choices {
        site.insert("choices".into(), choices.clone().into());
    }
    if let Some(repeats) = answers.repeated_results {
        site.insert("repeated_results".into(), repeats.as_str().into());
    }
    if let Some(seconds) = answers.autolyser_poll_seconds {
        site.insert("autolyser_poll_seconds".into(), i64::from(seconds).into());
    }
    if let Some(namespace) = &answers.vidas_patient_namespace {
        site.insert("vidas_patient_namespace".into(), namespace.clone().into());
    }
    if serial {
        site.insert(
            "serial".into(),
            SERIAL_SETTINGS.parse::<toml::Table>()?.into(),
        );
    }
    Ok(toml::to_string(&site)?)
}

async fn replay_file(path: &Path, incoming: &Path, events: &[Event]) -> Result<(), Error> {
    let mut bytes = Vec::new();
    for event in events {
        assert!(
            event.link.is_none(),
            "file recording cannot contain stream link transitions"
        );
        assert_eq!(
            event.direction,
            Direction::MachineToHost,
            "file pickup cannot send wire responses"
        );
        bytes.extend_from_slice(&event.bytes);
    }
    std::fs::write(incoming.join("recording"), &bytes)?;
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let stored = database(path).is_ok_and(|db| {
                db.query_row(
                    "SELECT count(*) FROM receipts WHERE raw=?1",
                    [&bytes],
                    |row| row.get::<_, i64>(0),
                )
                .is_ok_and(|count| count > 0)
            });
            if stored {
                return Ok::<_, Error>(());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await??;
    Ok(())
}

// ADR 0012 §5
#[test]
fn missing_definition_requires_blocked_declaration() -> Result<(), Error> {
    let temp = tempfile::tempdir()?;
    let model = temp.path().join("vendor/model");
    std::fs::create_dir_all(&model)?;
    std::fs::write(
        model.join("README.md"),
        "This is a blocked\nmachine definition, pending evidence.",
    )?;
    assert!(definitions(temp.path())?.is_empty());
    std::fs::write(model.join("machine.toml"), "synthetic")?;
    assert_eq!(definitions(temp.path())?, [model.join("machine.toml")]);
    Ok(())
}

// ADR 0012 §5
#[test]
#[should_panic(expected = "missing machine.toml")]
fn deleted_definition_is_rejected() {
    let temp = tempfile::tempdir().expect("temporary inventory");
    let model = temp.path().join("vendor/model");
    std::fs::create_dir_all(&model).expect("machine folder");
    std::fs::write(model.join("README.md"), "Level: documented").expect("machine README");
    definitions(temp.path()).expect("read inventory");
}

// ADR 0034 decisions 1 and 3: the original six models can record from
// either definition format, and every shipped record.toml must also load.
#[test]
fn shipped_models_load_as_recording_connections() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../machines");
    let mut first_lab = std::collections::BTreeSet::from([
        "biocare/biolyte-2000",
        "biomerieux/vidas",
        "boule/swelab-lumi",
        "dialab/autolyser",
        "roche/cobas-e411",
        "yhlo/iflash-1200",
    ]);
    for path in definitions(&root)? {
        let model = path
            .parent()
            .ok_or("machine directory missing")?
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");
        if first_lab.remove(model.as_str()) || path.ends_with(analyte_config::RECORD_FILE) {
            assert_recording_config(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    assert!(
        first_lab.is_empty(),
        "missing first-lab models: {first_lab:?}"
    );
    Ok(())
}

fn assert_recording_config(path: &Path) -> Result<(), Error> {
    let text = std::fs::read_to_string(path)?;
    let table: toml::Table = text.parse()?;
    let (endpoint, serial) = if transport_kind(&table)? == "serial" {
        ("COM3", format!("[serial]\n{SERIAL_SETTINGS}\n"))
    } else {
        ("127.0.0.1:5600", String::new())
    };
    let answers = match table.get("protocol").and_then(toml::Value::as_str) {
        Some("vidas") => "acknowledgment = \"literal\"\n",
        Some("autolyser") => "poll_seconds = 30\ncontrols = false\n",
        _ => "",
    };
    let site = format!(
        "retention = \"keep\"\nschema_version = 1\nendpoint = \"{endpoint}\"\n{serial}[recording]\n{answers}"
    );
    // A model file that asks its analyzer mode (a record file's, or a ready
    // definition's mode choice that selects a link departure) loads with
    // each offered value.
    let asked = analyte_config::recording::analyzer_mode(&path.display().to_string(), &text)?;
    let modes = asked.as_ref().map_or_else(
        || vec![None],
        |mode| {
            mode.values
                .iter()
                .map(|value| Some(value.value.as_str()))
                .collect()
        },
    );
    for mode in modes {
        let chosen = mode
            .map(|mode| format!("analyzer_mode = \"{mode}\"\n"))
            .unwrap_or_default();
        let validated = analyte_config::recording::load(
            (&path.display().to_string(), &text),
            ("site.toml", &format!("{site}{chosen}")),
        )?;
        let effective = validated.effective();
        assert!(effective.records_only());
        // ADR 0034, note of 2026-11-27: only link departures carry, and an
        // asked mode's departures are that mode's own.
        for departure in &effective.machine().deviations {
            assert!(
                matches!(
                    departure,
                    analyte_config::MachineDeparture::AstmPackedRecordsInFrame(_)
                        | analyte_config::MachineDeparture::AstmRepeatEnqAfterLostAck(_)
                        | analyte_config::MachineDeparture::Hl7Bm500ResultEnvelope(_)
                ),
                "{}: {}",
                path.display(),
                departure.tag()
            );
            if let Some(mode) = mode {
                assert_eq!(departure.declaration().scope.mode.as_str(), mode);
            }
        }
    }
    Ok(())
}
