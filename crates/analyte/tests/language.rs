//! Checks the language selected through the command-line executable.
#![forbid(unsafe_code)]

// ADR 0039 and the recording checklist request, 2026-11-29: the command
// renders the same ordered catalog items as the page without reading captures.
#[test]
fn captures_checklist_uses_the_shared_guidance() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    let program = root.join("program.toml");
    std::fs::create_dir_all(root.join("test/recorder"))?;
    std::fs::write(
        &program,
        analyte_fixtures::program(
            "[[machines]]\nid = 'recorder'\ndefinition = 'test/recorder/record.toml'\nsite = 'site.toml'\n",
        ),
    )?;
    std::fs::write(
        root.join("test/recorder/record.toml"),
        "recording_schema_version = 1\nprotocol = 'hl7'\nrecording_checklist = ['dilution']\n[transport]\nkind = 'tcp_server'\n",
    )?;
    std::fs::write(
        root.join("site.toml"),
        "retention = 'keep'\nschema_version = 1\nendpoint = '127.0.0.1:5600'\n[recording]\n",
    )?;
    for tag in ["en", "de"] {
        let language = analyte_i18n::Language::select([tag]);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
            .args(["--lang", tag, "--config"])
            .arg(&program)
            .args(["captures", "checklist", "recorder"])
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected = language.sync_scope(|| {
            use analyte_i18n::text;
            let mut lines = vec![text("admin-recording-checklist-title").to_owned()];
            lines.extend(
                [
                    "admin-recording-checklist-dilution",
                    "admin-recording-checklist-patient-samples",
                    "admin-recording-checklist-control",
                    "admin-recording-checklist-resend",
                    "admin-recording-checklist-rerun",
                    "admin-recording-checklist-software-version",
                ]
                .map(|key| format!("- {}", text(key))),
            );
            lines
        });
        assert_eq!(
            String::from_utf8(output.stdout)?
                .lines()
                .collect::<Vec<_>>(),
            expected
        );
    }
    Ok(())
}

// ADR 0039: the full Needs review guidance uses the admin catalog, and help
// works even when there is no installation to open.
#[test]
fn review_help_and_explain_use_the_admin_guidance() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    for language in analyte_i18n::Language::installed() {
        let (title, correction, pending) = language.sync_scope(|| {
            (
                analyte_i18n::text("admin-help-what-each-choice-means"),
                analyte_i18n::text("admin-help-correction-does"),
                analyte_i18n::text("admin-help-left-alone"),
            )
        });
        for command in [&["decide", "--help"][..], &["explain"][..]] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
                .args(["--lang", language.tag(), "--config"])
                .arg(directory.path().join("missing.toml"))
                .arg("parked")
                .args(command)
                .output()?;
            assert!(output.status.success(), "{command:?}: {:?}", output.stderr);
            let stdout = String::from_utf8(output.stdout)?;
            let plain = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
            for message in [title, correction, pending] {
                let expected = message.split_whitespace().collect::<Vec<_>>().join(" ");
                assert!(plain.contains(&expected), "{command:?}: {stdout}");
            }
            if command == ["decide", "--help"] {
                for value in ["resend", "rerun", "correction", "supersede"] {
                    assert!(stdout.contains(&format!("{value}:")), "{stdout}");
                }
            }
        }
    }
    Ok(())
}

// ADR 0039: the explicit tag scopes the command's diagnostic output.
#[test]
fn doctor_renders_in_albanian() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
        .args(["--lang", "sq", "--config"])
        .arg(directory.path().join("missing.toml"))
        .arg("doctor")
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    let diagnostics = String::from_utf8(output.stdout)?;
    assert!(diagnostics.contains("Skedari i programit"), "{diagnostics}");
    assert!(
        diagnostics.contains("Diagnostika: 1 dështim dhe 0 paralajmërime."),
        "{diagnostics}"
    );
    Ok(())
}

// ADR 0039 and Unicode CLDR plural rules: French uses the singular for 0.
#[test]
fn doctor_renders_in_french() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
        .args(["--lang", "fr", "--config"])
        .arg(directory.path().join("missing.toml"))
        .arg("doctor")
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    let diagnostics = String::from_utf8(output.stdout)?;
    assert!(
        diagnostics.contains("Fichier du programme"),
        "{diagnostics}"
    );
    assert!(
        diagnostics.contains("Diagnostic\u{a0}: 1 échec et 0 avertissement."),
        "{diagnostics}"
    );
    Ok(())
}

// ADR 0039: a Spanish tag uses the Spanish catalog and its plural rules.
#[test]
fn doctor_renders_in_spanish() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
        .args(["--lang", "es", "--config"])
        .arg(directory.path().join("missing.toml"))
        .arg("doctor")
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    let diagnostics = String::from_utf8(output.stdout)?;
    assert!(
        diagnostics.contains("Archivo del programa"),
        "{diagnostics}"
    );
    assert!(
        diagnostics.contains("Diagnóstico: 1 fallo y 0 avisos."),
        "{diagnostics}"
    );
    Ok(())
}

// ADR 0039: `--lang de` scopes the diagnostic output to German, with the
// German plural forms for the counts.
#[test]
fn doctor_renders_in_german() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_analyte"))
        .args(["--lang", "de", "--config"])
        .arg(directory.path().join("missing.toml"))
        .arg("doctor")
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    let diagnostics = String::from_utf8(output.stdout)?;
    assert!(
        diagnostics.contains("Diagnose: 1 Fehler und 0 Warnungen."),
        "{diagnostics}"
    );
    Ok(())
}
