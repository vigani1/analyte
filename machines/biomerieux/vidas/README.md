# bioMérieux VIDAS

## Machine

Original five-section VIDAS (A–E) operated from a VIDAS PC. The host cable
connects to the PC's COM port. `machine.toml` is a full definition written
from the interface manuals (ADR 0034 amendment, 2026-11-26). With a confirmed
sample-ID layout and `patient_work = "yes"`, an eligible first result can
reach the lab app. With `no-or-not-sure`, a name in `ci` or an unconfirmed
layout, uploads stay in Needs review. The upload carries no processing mode
(guide C pp. 4-2, 4-6–4-8).
Work-list downloads are disabled. The evidence level is documented.

## Connection

BCI Link Literal over RS-232 (guide C p. 2-2). The manufacturer's starting
settings are 9600 baud, 8 data bits, no parity and one stop bit (guide C
p. 3-8). The definition suggests these four. The guide gives COM3 as the PC's
default port and gives no flow-control setting. Manual F p. 10-19
illustrates COM4 with hardware flow control set to None. The lab confirms
the actual ports and selects flow control in Setup (ADR 0031).

With CR/LF disabled, the two modes share the same packet structure (guide
C pp. 3-1–3-7). At ENQ the receiver checks storage capacity before replying
with ACK. If storage cannot admit the upload, it replies with NAK.
STX starts a packet, each RS starts a chunk of up to 80 printable ASCII bytes,
and GS introduces two ASCII hex checksum digits. The PC puts RS at the
start and at each 80-character boundary. Analyte also accepts shorter
chunks. The maximum data payload is 1,920 bytes. Add the bytes from the
first RS through GS inclusive and retain the low eight bits. STX and ETX
are outside the sum. The PC writes
lowercase hex and accepts either case. ETX ends the packet and EOT ends the
session. Literal acknowledges immediately after the checksum, subject to
durable storage. Alternate waits for ETX. The PC opens a new session for each
uploaded result (guide C p. 3-3). The serial listener stays open between
sessions and handles an EOT immediately followed by the next ENQ, even
within a single read.

Analyte allows 10 s per transport operation, 180 s for the whole session and
5 s each for acknowledgment, byte gaps and commit. The upload transfer
clock starts at ENQ, and the idle listener can be cancelled. The active
VIDAS timers come from the definition's VIDAS policy. At 300 baud with
12 bits per byte, the guide's 80-character chunks and a full payload
take about 78 s on the wire. Allowing an RS before every byte raises the
host's worst-case estimate to about 154 s. Setup offers 300 baud and above.
At 110 baud, the guide's chunk layout alone would take about 213 s.
These figures exclude waits. Guide C pp. 3-6, 3-8, A-3 and Manual F
p. 10-19 show configurable waits, delays and retry limits. Check the
installed values against the host bounds. Analyte keeps timed-out
transfers for review.

## Settings on the machine

Confirm that the BCI link is enabled, Upload is on, and the link is Back
in Service in **Link Operations** (Manual F pp. 10-11–10-14). In
**Routine**, check the
display and demographics options and the results-validation setting.
In **Link BCI**, check formatting and field selection (Manual F
pp. 10-4–10-8, 10-25). Setup asks the lab to confirm its installed
settings (ADR 0032).

### Setup questions

| Choice | Values | Where staff find it | Source |
| --- | --- | --- | --- |
| `acknowledgment` | `literal`: acknowledge after the checksum. `alternate`: acknowledge after ETX. | The protocol of the RS232 link in the BCI Link settings | Guide C pp. 3-2–3-4 |
| `software_version` | `manual-f`: software 4.0.0. `vu-06`: VU_06. `other`: Other version (not checked). | The VIDAS PC About screen (Manual F p. 8-54) | Manual F introduction, p. 4-14; guide C pp. 4-1, 4-5 |
| `patient_work` | `yes`: patient work only, with only QC1–QC6 or kit C1–C3 as control identifiers. `no-or-not-sure`: other use, other control identifiers or unknown. | Confirm both conditions with the lab and check the identifiers sent in `ci`. | Manual F pp. 8-8, 8-49–8-50; guide C pp. 4-5–4-7; [ADR 0040](../../../docs/adr/0040-lab-confirmed-patient-work-connections.md) |
| Repeated results | Always ask me | The guide describes completion only to the minute | Guide C p. 4-6 |
| `sample_id_length` | `12` for up to 12 alphanumeric characters per Manual F. `17` for up to 17 characters on the wire per Guide C. | The longest sample ID the VIDAS PC accepts | Manual F pp. 4-14, 12-18; guide C pp. 4-1, 4-5 |
| `upload_layout` | `sample-id` can deliver an eligible first result when `patient_work` is `yes`. `name-in-ci` and `unconfirmed` hold uploads for review. | Check Link BCI, Routine and Link Operations against a de-identified upload. | Manual F pp. 10-4–10-14, 10-25; guide C pp. 3-6, 4-5 |
| `completion_date_order` | `year-month-day`, `day-month-year`, `month-day-year` or `unconfirmed`. Select `unconfirmed` for a two-digit year or an order the lab cannot verify. | Check the format in Link BCI against `td` in a de-identified upload. | Guide C pp. 4-3, 4-6; Manual F pp. 10-7, 10-26 |

Read the VIDAS PC software version from its About screen. BCI Link has its
own version (guide C pp. 1-1, 2-2). Confirm the sample ID limit separately
on the installed PC. Manual F describes 12 characters and guide C describes
a 17-character wire field. The manuals give no changeover version. Select
Other version for an unlisted build. Setup keeps an unchecked-version
warning visible (ADR 0036). VIDAS uploads carry no software version tag.
Existing sites must select the completion date order and reconfirm patient work
in Setup. In the site file's `[choices]` table and with
`analyte machines set --choice patient_work=yes`, `yes` confirms both
patient-only use and the standard control identifiers. Select
`no-or-not-sure` when the lab sends custom control identifiers or cannot
confirm what it sends.

Before choosing the confirmed layout, check that all per-control CR/LF
switches are off and uploads use printable ASCII, variable-width fields,
case as entered, lowercase two-character tags and pipe separators. Verify
that the required tags `mt`, `pi`, `si`, `ci`, `rt`, `tt`, `td`, `ql` and
`qn` are present and ordinary `ci` values match the sample IDs entered on
the PC. Record the installed date order and check for `/` in dates and
`:` in times. Compare the fields with a de-identified upload. Manual F
p. 10-25 describes a special Patient ID configuration that puts a name in
`ci`. That layout needs separate evidence of a trusted sample field before
results can be interpreted. Use record-only to investigate a link whose
format has yet to be established.

Setup also asks the serial port and flow control, as for every serial
definition.

### Record-only checklist

| Confirm or capture | Manual |
| --- | --- |
| BCI link started, Upload enabled and the RS232 protocol matched to Analyte's acknowledgment setting. | Manual F pp. 10-11–10-14 and guide C pp. 3-2–3-4 |
| Every CR/LF switch for individual control characters turned off in BCI Link RS232 Configuration. | Guide C pp. 3-6–3-7; Manual F p. 10-19 |
| A diluted sample on an assay the lab runs with dilution. | Guide C p. 4-6 |

Open evidence: which assays use dilution at the site and what their result
uploads contain.

## Supported workflows

The documented upload is an ordered sequence of pipe-terminated, two-character
tags with message type `mt=rsl` (guide C pp. 4-2–4-9). The VIDAS mapper reads
the fixed fields below. Analyte retains original bytes alongside any mapped
text.

| Fields | Meaning and current behavior |
| --- | --- |
| `pi`, `si`, `ci`, `rt` | Patient ID, empty specimen separator, confirmed sample ID and short assay code (up to four characters). Sample IDs keep leading zeros and case. Assay codes pass through in the `biomerieux-vidas` test system (ADR 0029). The PC assigns tube positions. |
| `ql`, `qn`, `y3` | Qualitative call, written test value and separately sent unit. Qualitative uploads can carry a numeric test value as well as the call and omit `y3`. Quantitative uploads can leave `ql` empty and place the comparator, number and unit together in `qn`. Analyte stores the exact nonempty call as structured evidence alongside the written value and keeps units as sent. |
| `qd` | Analyte keeps dilution as written and leaves the applied state unknown. Guide C p. 4-6 describes integer dilution for requests. The Manual F p. 10-26 upload shows a ratio. |
| `nc` | Source flag for expired lot or calibration, missing controls, incomplete calibration, control-rule failures or validated calibration (guide C p. B-7; Manual F p. 10-8). The mnemonic stays unchanged. |
| `tt`, `td` | Completion time and date (guide C pp. 4-3, 4-6 and Manual F p. 10-26). Analyte retains the original text and parses only the selected four-digit wire date order with `HH:MM`, as local time at minute precision. Conflicting dates, unconfirmed orders, two-digit years and unsupported separators go to review. |
| `id`, `sn`, `m4` | Instrument ID, configured serial number and operator. Analyte retains these as structured evidence and in the original bytes. |

The upload has no result status or free-text comment tag. The shipped
`pc_slots` setting recognizes `C1`–`C3` and `QC1`–`QC6` as controls
(Manual F pp. 8-3, 8-8, guide C pp. 4-5, B-7). Manual F pp. 8-49–8-50
allows custom control identifiers. An ordinary result flag gives Analyte
no way to recognize a custom identifier as a control. Analyte holds `L1`–`L10`
for review. Manual F's workflow discusses `L1`–`L8`, and its glossary
lists through `L10` (pp. 8-3, 8-14, 13-2). The upload classification
requires installed-wire evidence.
Calibration flags and invalid calls remain source evidence.

The Rev A p. 4-7 `ql` row is internally inconsistent. The `qn` row, revs
B and C p. 4-7 and the Manual F upload agree with reading `ql` as the call
and `qn` as the value. The older Alternate form can send a decimal comma in
`qn` and a ratio in `qd`. Both stay as source text. A global HIV5 result
can carry an empty `qn`, with the AB and AG measurements in separate uploads
(guide C pp. 4-7, 6-1).

### Repeats

Analyte compares the exact sample ID and assay code. The first result keeps
that key. The upload has no processing mode. The lab's patient-work
confirmation supplies the mode for eligible uploads. Later receipts for the same key always wait for
a repeat decision. Guide C p. 4-6 describes completion only to the minute.
PC-side edits and retransmissions (Manual F chapter 10 and Guide C
pp. 10-2–10-3) carry no revision marker. VIDAS CMVA doses stay unresolved
because the uploads lack a unique component.

### Work lists

Off. The definition sets `download = false` and declares no `[orders]`, and
Setup offers no work-list choice. A complete safe configuration is not
documented: the installed PC's enabled request fields, the assays that expect
a dilution and the operator's way to confirm that the PC accepted a request
are site facts the manuals leave open. The
[work-list recording](recordings/worklist-download.rec.jsonl) is a
protocol-level fixture: the replay test checks that the shipped definition
speaks the same stack and then replays it through the order-enabled VIDAS
test peer.

Guide C pp. 3-2–3-4 allows one request per session or multiple request
packets in a session. Analyte's work-list peer groups the assay packets for
one order per session. That fixture verifies transfer ACKs. Application
acceptance depends on the PC's configuration and behavior (guide C pp. 4-6,
10-2–10-3). Manual F p. 10-21 documents upload with download disabled.

## Departures

No protocol departure is declared. The implementation gaps are listed below
so they can be fixed at their owning boundary.

### Gap report

Closed by this definition:

| Layer | Source | How it closed |
| --- | --- | --- |
| Result mapping | Guide C pp. 4-5 to 4-9 and appendix B | The definition reads uploads: exact `qn`, `ql`, `nc`, separate `y3` and explicit `qd`, with invalid calls and completion, instrument ID, serial and technologist exposed. |
| QC and identity | Manual F pp. 8-8, 8-49–8-50; guide C pp. 4-5–4-7; ADRs 0035, 0040 | Sample ID and assay give a repeat key. The lab confirms patient-only use and standard QC identifiers before eligible uploads can deliver. A standard QC label with a `valid` flag stays in review. |
| Config | Manual F pp. 10-4–10-14, 10-25–10-26; guide C pp. 4-3, 4-6; ADRs 0032, 0036 | Setup asks for acknowledgment mode, PC version, sample-ID ceiling, upload layout and wire date order. Only the selected order is parsed. |
| Dialog and custody | Guide C pp. 3-1–3-4 | With insufficient storage, Analyte refuses ENQ. ENQ starts transfer deadlines and triggers storage admission. A packet ACK requires durable custody. Bad checksums are retained before NAK, and EOT leaves the link ready for another session. |
| Replay | ADRs 0009, 0032, 0034 | Each upload recording checks the wire replies and stored interpretation or review outcome. |

Still open:

| Layer | Source | Gap and consequence |
| --- | --- | --- |
| Processing mode and QC | Guide C pp. 4-2, 4-5–4-8; Manual F pp. 8-49–8-50, 10-5, 10-23, 10-26 | The PC's release setting supplies no processing marker. Labs with mixed use or custom QC identifiers choose `no-or-not-sure` and review uploads locally. |
| Upload settings | Guide C pp. 3-6, 4-2–4-8, A-3; Manual F pp. 10-4–10-14, 10-25 | Compare the required tags, date order and separators, Routine display and release settings, and link status with a de-identified upload. |
| Installed settings | Guide C pp. 2-2, 3-8, 4-1, A-3; Manual F pp. 4-14, 10-19 | Setup asks for PC version, sample-ID ceiling, serial settings and flow control. Record the separate BCI Link version, character restrictions, connectors and pinout. Verify an overlapping wire-capable setting. The PC's 110 baud, four data bits, forced parity and 1.5 stop bits are outside Setup's options. |
| Timing and alarms | Guide C pp. 3-6, 3-8, A-3, 10-1; Manual F p. 10-19 | Record installed delays, response timeouts and retry limits and check them against the host deadlines. The BCI Link User Manual (4501-2122) is needed for authoritative timing, retry, configuration and alarm details. |
| Framing | Guide C pp. 3-1, 3-6–3-7, C-4 | Setup and record-only use CR/LF off. Supporting CR/LF needs individual control-ending rules, including the documented RS ending inside the checksum span and GS ending after the checksum digits. |
| Serial parity and recovery | Guide C pp. 3-1–3-4, 3-8 | Analyte receives a byte stream without parity-error events. Qualify adapter parity reporting with a two-way recording before adding parity-error NAK. Record immediate EOT-to-ENQ transitions and retries with the installed cable. |
| Work-list Setup and mapping | Guide C pp. 3-2–3-4, 3-9, 4-4–4-6, B-7; Manual F pp. 4-13–4-15, 10-25 | Downloads are disabled. Before enablement, confirm patient namespace, enabled fields, locale, identifier rules, date format, parent assays, dilution and bounds for multiple requests. Add replays for the installed configuration. |
| Work-list acceptance | Guide C pp. 4-6, 10-2–10-3 | Compare transfer ACKs with the VIDAS PC job list for valid, duplicate, unknown-assay and invalid-dilution requests. Confirm the operator's acceptance workflow. |
| Syntax and encoding | Guide C pp. 3-2–3-3, 4-1–4-8, B-1, C-1–C-2; Manual F pp. 10-7–10-8 | The live reader accepts one tagged result of up to 1,920 printable ASCII bytes, with inbound bounds in the framer and VIDAS parser. The general link can carry several blocks. Unsupported bytes receive no result ACK and remain in the protected journal for review. For wider encoding or other layouts, capture exact wire bytes, including localized calls, tags, field widths, special `ci` forms and packet boundaries. |
| Result identity | Guide C pp. 4-6, 4-9, A-2; Manual F pp. 4-14, 7-10, 10-27; ADR 0035 | Compare a resend, same-minute rerun, recalculation and CMVA dose pair. Check time stability and whether one PC routes instruments with overlapping sample IDs. |
| QC | Guide C pp. 4-5, 4-8–4-9, B-7; Manual F pp. 8-3, 8-8, 8-14, 13-2 | Capture kit controls, named QC and linearity uploads. Check identifiers, lot format, flags and the PC's case transformation. |
| Network interfaces | Guide C pp. 2-6 and chapters 6–9; Manual F p. 10-1 | The ASTM-derived XML/FTP workflow is outside this serial stack. The separate BCI NET User's Manual is needed for the older network interface. |

## Evidence

Level: documented

Synthetic recordings cover quantitative, qualitative, invalid and
bad-checksum uploads in both modes. See the
[Literal quantitative](recordings/literal-quantitative.rec.jsonl) and
[Alternate bad-checksum](recordings/alternate-bad-checksum.rec.jsonl) cases.
Additional uploads cover the older [Manual F form](recordings/manual-f-alternate.rec.jsonl),
ambiguous dates and sample layouts, controls and the HIV5 global and sub-assay
forms. The replays cover a successful retry after NAK, consecutive uploads
with EOT and ENQ in one read, and an upload after the idle gap exceeds the
transfer byte-gap deadline. The upload recordings run over TCP loopback and
exercise VIDAS framing, dialog, custody and mapping. To reach proven,
replay de-identified real-machine recordings for the workflows claimed.

## Open questions

- Verify that the installed connection carries only patient work and sends
  only QC1–QC6 and kit C1–C3 for controls. Capture the `ci` identifiers as
  sent. Test, training and demonstration runs or custom controls sent on a
  confirmed connection can reach the lab app as patient results.
- Read the installed VIDAS PC and BCI Link versions. Confirm the sample-ID
  ceiling, patient-ID limit and any identifier character restrictions.
- Confirm Literal or Alternate, that every CR/LF switch is off, serial
  parameters including flow control and parity reporting, both connector genders and
  cable pinout. Check the configured waits, retry limits, codepage, case,
  date and time separators, display mode, enabled fields and result-release
  mode in Link Configuration, Link BCI, Routine and Link Operations.
  Check whether `ci` carries a name and whether the upload then provides
  a separate trusted sample field.
- Capture a de-identified result of each type, a Cx and QCx control, a
  linearity upload, a retransmission, a rerun and a correction. Capture
  consecutive sessions and parity recovery with the real adapter. Check
  whether two runs can finish in the same minute and whether resends keep
  `tt` and `td`.
- If the lab uses work lists, confirm its patient namespace, enabled assay
  codes, dilution requirements and the operator's way to verify acceptance.

## Sources

Private reference documents, consulted locally. Sections and page numbers
refer to printed pagination.

- bioMérieux BCI Link LIS Interface Driver Development Guide 161150-486,
  rev A (2014), rev B (2017) and rev C (2020). Chapter 3 retains the same
  PC packet/checksum and ACK boundaries in all three revisions. Rev B
  updates network guidance and adds the VIDAS 3 CMVA behavior. The older
  two-dose PC behavior remains. Rev C adds BCI 4.2.1, FlexPro, VIDAS 3 TB-IGRA
  and FTPS coverage and removes the simulator chapter. Its changes do not
  establish a different Literal packet format for the original VIDAS PC.
- bioMérieux VIDAS PC User Manual F (2008), introduction, chapter 4,
  chapter 8 (About screen, p. 8-54), chapter 10 including the communication
  traces on pp. 10-24–10-26, and p. 12-18.
- [Repository research](../../../docs/research/machines/vidas.md) and
  [VIDAS protocol notes](../../../docs/protocols/vidas/README.md).
