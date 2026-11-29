//! Translates installed autolyser dialog settings.
use crate::machine::receive::custody::ms;

pub(crate) fn dialog(
    settings: &analyte_config::AutolyserStack,
) -> analyte_dialog::autolyser::Config {
    let policy = settings.policy();
    analyte_dialog::autolyser::Config {
        poll: ms(settings.poll_ms()),
        ack: ms(policy.acknowledgment_ms),
        response: ms(settings.response_ms()),
        inter_byte: ms(policy.interbyte_ms),
        storage: ms(policy.storage_ms),
        max_bytes: settings.settings().frame_limit(),
        controls: policy.controls,
        recovery: if policy.recover_last_on_poll {
            analyte_dialog::autolyser::Recovery::LastOnPoll
        } else {
            analyte_dialog::autolyser::Recovery::ManualLast
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analyte_config::{Draft, RecordLink, Stack, recording};
    use analyte_dialog::autolyser::{Action, Dialog, Event, Request};
    use std::time::Duration;

    const MODEL: &str = include_str!("../../../../../machines/dialab/autolyser/machine.toml");
    const SITE: &str = "schema_version = 1\nretention = 'keep'\nendpoint = 'COM3'\n";
    const SERIAL: &str = "[serial]\nbaud = 9600\ndata_bits = 8\nparity = 'none'\nstop_bits = 1\nflow_control = 'none'\n";
    const NORMAL_CHOICES: &str = "[choices]\nsoftware_version = 'v21-18'\nserial_reports = 'controls-manual'\nrecovery = 'stop'\npatient_work = 'no-or-not-sure'\n";
    const RECORDING: &str = "[recording]\npoll_seconds = 1\nserial_reports = 'controls-manual'\n";
    const DESTINATION: &str = "[destination]\nname = 'demo'\nbase_url = 'https://lab.example.invalid'\napi_key_name = 'demo-api'\nsigning_key_name = 'demo-signing'\n";

    fn normal(serial: &str) -> Result<analyte_config::Validated, analyte_config::Error> {
        let normal_site = format!(
            "{SITE}autolyser_poll_seconds = 1\nrepeated_results = 'always_ask'\n{serial}{NORMAL_CHOICES}{DESTINATION}"
        );
        Draft::load(
            ("machine.toml", MODEL),
            ("site.toml", &normal_site),
            ("local.toml", "schema_version = 1"),
        )?
        .validate()
    }

    fn record(serial: &str) -> Result<analyte_config::Validated, analyte_config::Error> {
        recording::load(
            ("machine.toml", MODEL),
            ("site.toml", &format!("{SITE}{serial}{RECORDING}")),
        )
    }

    // Rev18 §§23.2–23.3 define the controls envelope and checksum. Use
    // simulated serial time, including analyzer turnaround, in both hosts.
    #[test]
    fn full_size_serial_report_fits_both_response_windows() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut body = b"FULLSIZE       TSNK001                    999".to_vec();
        body.extend(b"TEST<0.1   ".repeat(999));
        let report = analyte_framing::autolyser::encode(body);
        assert_eq!(report.len(), 11_038);
        for config in dialogs(SERIAL)? {
            assert_eq!(config.response, ms(16_498));
            let mut dialog = Dialog::new(config)?;
            dialog.step(Duration::ZERO, Event::Poll(Request::Next))?;
            dialog.step(Duration::ZERO, Event::Byte(6))?;
            for (offset, byte) in (1u64..).zip(report.iter().copied()) {
                let wire_us = offset.saturating_mul(10_000_000).div_ceil(9600);
                let arrival = Duration::from_secs(3).saturating_add(Duration::from_micros(wire_us));
                let actions = dialog.step(arrival, Event::Byte(byte))?;
                if let [Action::Store(token, bytes), ..] = actions.as_slice() {
                    assert_eq!(bytes, &report);
                    let stored = dialog.step(arrival, Event::Stored(*token))?;
                    assert!(
                        matches!(stored.first(), Some(Action::Report(report)) if report.values.len() == 999)
                    );
                    break;
                }
                assert_ne!(
                    usize::try_from(offset)?,
                    report.len(),
                    "no durable store requested"
                );
            }
        }
        Ok(())
    }

    fn dialogs(
        serial: &str,
    ) -> Result<[analyte_dialog::autolyser::Config; 2], Box<dyn std::error::Error>> {
        let normal = normal(serial)?;
        let Stack::Autolyser(stack) = normal.effective().stack() else {
            return Err("expected normal Autolyser stack".into());
        };
        let capture = record(serial)?;
        let Stack::Record(capture) = capture.effective().stack() else {
            return Err("expected record-only stack".into());
        };
        let RecordLink::Autolyser(link) = capture.link() else {
            return Err("expected Autolyser capture link".into());
        };
        Ok([dialog(stack), super::super::recording::config(link)])
    }

    // Rev18 §§23.2–23.3; §23.6 does not establish the application baud or
    // character format. The installed format determines the wire-time bound.
    #[test]
    fn both_modes_check_the_selected_character_format_and_response_cap()
    -> Result<(), Box<dyn std::error::Error>> {
        let slow = SERIAL.replace("9600", "4800");
        for result in [normal(&slow), record(&slow)] {
            let Err(error) = result else {
                return Err("serial settings exceeded the response cap".into());
            };
            assert!(error.to_string().contains("27996 ms"), "{error}");
        }
        let parity_and_stop_bits = SERIAL.replace("'none'\nstop_bits = 1", "'even'\nstop_bits = 2");
        for config in dialogs(&parity_and_stop_bits)? {
            assert_eq!(config.response, ms(18_798));
        }
        Ok(())
    }
}
