# bioMérieux VIDAS

## Machine

Original five-section VIDAS (A–E) operated from a VIDAS PC. The host cable
connects to the PC's COM port. `machine.toml` is a full definition written
from the interface manuals (ADR 0034 amendment, 2026-11-26). It reads and
delivers uploaded results. Work-list downloads stay off (see
[Supported workflows](#supported-workflows)). No real analyzer has confirmed
it yet, so it ships at level documented.

## Connection

BCI Link Literal over RS-232 (guide C p. 2-2). The manufacturer's starting
settings are 9600 baud, 8 data bits, no parity and one stop bit (guide C
p. 3-8). The definition suggests these four. The guide gives COM3 as the PC's
default port and names no flow control. The lab selects the port on each end
and the flow control in Setup (ADR 0031).

With CR/LF disabled, the two modes share the same packet structure (guide
C pp. 3-1–3-7). At ENQ the receiver checks storage capacity before replying
with ACK. If storage cannot admit the upload, it replies with NAK.
STX starts a packet, each RS starts a chunk of up to 80 printable ASCII bytes,
and GS introduces two ASCII hex checksum digits. The maximum data payload
is 1920 bytes. Add the bytes from the first RS through GS inclusive and
retain the low eight bits. STX and ETX are outside the sum. The PC writes
lowercase hex and accepts either case. ETX ends the packet and EOT ends the
session. Literal acknowledges immediately after the checksum, subject to
durable storage. Alternate waits for ETX. The PC opens a new session for each
uploaded result (guide C p. 3-3).

Analyte allows 10 s per transport operation, 180 s for the whole session and
5 s each for acknowledgment, byte gaps and commit. At 300 baud, the slowest
rate Setup offers, the maximum 1,920-byte payload with an RS before every
byte and up to 12 bits per wire byte takes about 154 s with framing and
session controls. The rest of the session budget covers handshakes and
commit. These are host bounds. Guide C pp. 3-1–3-4 describes retries without
a numeric schedule. A timed-out transfer is kept for review.

## Settings on the machine

Confirm that the BCI link is enabled and that Upload is on (Manual F
pp. 10-11–10-14). Setup asks these questions (ADR 0032). None has a
suggestion: the manuals give no factory default, and only the lab knows its
installed build.

### Setup questions

| Choice | Values | Where staff find it | Source |
| --- | --- | --- | --- |
| `acknowledgment` | `literal`: acknowledge after the checksum. `alternate`: acknowledge after ETX. | The protocol of the RS232 link in the BCI Link settings | Guide C pp. 3-2–3-4 |
| `software_version` | `manual-f`: software 4.0.0. `vu-06`: VU_06. `other`: Other version (not checked). | The VIDAS PC About screen (Manual F p. 8-54) | Manual F introduction, p. 4-14; guide C pp. 4-1, 4-5 |
| `patient_work` | `yes`: yes, patient work only. `no-or-not-sure`: no or not sure. | Confirm with the lab that test, training and demonstration runs never use this connection. | Guide C pp. 4-5–4-7; [ADR 0040](../../../docs/adr/0040-lab-confirmed-patient-work-connections.md) |
| Repeated results | Always ask me | The guide describes completion only to the minute | Guide C p. 4-6 |
| `sample_id_length` | `12`: sample ID up to 12 characters. `17`: sample ID up to 17 characters on the wire. | The longest sample ID the VIDAS PC accepts | Manual F p. 4-14; guide C pp. 4-1, 4-5 |
| `upload_layout` | `sample-id`: confirmed format with the sample ID in `ci`. `name-in-ci`: special layout sends a name, so uploads go to review. `unconfirmed`: hold uploads for review. | Inspect the BCI RS232 link settings and a de-identified upload. | Manual F pp. 10-7–10-8, 10-25; guide C pp. 3-6, 4-5 |

Read the VIDAS PC software version from its About screen. BCI Link has its
own version (guide C pp. 1-1, 2-2). Confirm the sample ID limit separately
on the installed PC. Manual F describes 12 characters and guide C describes
a 17-character wire field. The manuals give no changeover version. Select
Other version for an unlisted build. Setup keeps an unchecked-version
warning visible (ADR 0036). VIDAS uploads carry no software version tag.
Existing sites must answer the upload layout and patient-work questions in Setup.

Before choosing the confirmed layout, check that all per-control CR/LF
switches are off and uploads use printable ASCII, variable-width fields,
case as entered, lowercase two-character tags and pipe separators. Verify the required tags
(`mt`, `pi`, `si`, `ci`, `rt`, `tt`, `td`, `ql`, `qn`) and
that ordinary `ci` values match the sample IDs entered on the PC. Manual F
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
| `ql`, `qn`, `y3` | Qualitative call, written test value and separately sent unit. Qualitative uploads can carry a numeric test value as well as the call and omit `y3`. Quantitative uploads can leave `ql` empty and place the comparator, number and unit together in `qn`. Each stays as sent; no unit is converted. |
| `qd` | Analyte keeps dilution as written and leaves the applied state unknown. Guide C p. 4-6 describes integer dilution for requests. The Manual F p. 10-26 upload shows a ratio. |
| `nc` | Source flag for expired lot or calibration, missing controls, incomplete calibration, control-rule failures or validated calibration (guide C p. B-7; Manual F p. 10-8). The mnemonic stays unchanged. |
| `tt`, `td` | Completion time and date (guide C p. 4-6). Analyte keeps a day-first date from the Manual F form as written, with unrecognized time precision. The upload goes to Needs review. |
| `id`, `sn`, `m4` | Instrument ID, configured serial number and operator. These remain in the source message. |

The upload has no result status or free-text comment tag. The shipped
`pc_slots` setting recognizes `C1`–`C3` and `QC1`–`QC6` as controls
(Manual F pp. 8-3, 8-8, guide C pp. 4-5, B-7). Analyte holds `L1`–`L8`
for review because Manual F pp. 8-3, 8-14 uses those sample-field labels for
linearity and the guide does not establish how the PC uploads them.
Calibration flags and invalid calls remain source evidence.

The Rev A p. 4-7 `ql` row is internally inconsistent. The `qn` row, revs
B and C p. 4-7 and the Manual F upload agree with reading `ql` as the call
and `qn` as the value. The older Alternate form can send a decimal comma in
`qn` and a ratio in `qd`. Both stay as source text. A global HIV5 result
can carry an empty `qn`, with the AB and AG measurements in separate uploads
(guide C pp. 4-7, 6-1).

### Repeats

Analyte compares the exact sample ID and assay code. The first result keeps
that key. The upload has no processing mode. If the lab confirms patient-only
use, an eligible first result can reach the lab app. Otherwise it waits for
review. Later receipts for the same key always wait for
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
| QC and identity | Guide C p. 4-6; ADR 0035 | Sample ID and assay give a repeat key for ordinary uploads. The wire has no processing mode. The interpretation attributes production mode to the lab's confirmation when it applies. |
| Config | Manual F pp. 10-7–10-8, 10-25; ADRs 0032, 0036 | Setup asks for the acknowledgment mode, version, sample-ID ceiling and upload layout independently. |
| Dialog and custody | Guide C pp. 3-1–3-4 | With insufficient storage, Analyte refuses ENQ. The packet ACK still requires durable custody. Bad checksums are retained before NAK. |
| Replay | ADRs 0009, 0032, 0034 | Each upload recording checks the wire replies and stored interpretation or review outcome. |

Still open:

| Layer | Source | Gap and consequence |
| --- | --- | --- |
| Serial transport | Guide C pp. 2-2, 3-8, 4-1; appendix A | The PC menu can offer baud rates outside Analyte's standard list, four data bits, forced parity and 1.5 stop bits. Analyte cannot select those combinations. Confirm an overlapping setting, the actual connector and cable wiring. |
| Framing | Guide C pp. 3-1, 3-6–3-7, C-4 | BCI can add CR/LF after selected control characters; Analyte requires one uniform suffix policy and ships none. Captures are needed to confirm the exact span with selective suffixes. |
| Dialog and custody | Guide C pp. 3-1–3-4 | The guide calls for NAK when parity errors are detected. The serial byte stream supplies no explicit parity-error event Analyte can use to send this reply. Confirm parity reporting and retry behavior with the installed adapters. |
| Dialog and orders | Guide C pp. 3-2–3-4, 4-6, 10-2–10-3 | The PC can refuse unknown assays or dilution settings, coalesce repeats, or prompt for demographic changes after transport ACKs. Work lists stay off until acceptance can be confirmed. |
| Config and orders | ADR 0032, Guide C pp. 4-4 to 4-6, Manual F pp. 10-7 to 10-9 | Which assays expect a dilution is an installed setting (`vidas.dilution_required_assays`) the shipped definition cannot know. A lab enabling work lists also needs its patient namespace and enabled fields confirmed. |
| Syntax and encoding | Guide C pp. 3-2–3-3, 4-1–4-8, B-1, C-1–C-2; Manual F pp. 10-7–10-8 | The framing limit covers up to 1,920 payload bytes per packet. Separately, the shipped parser settings budget one 1,920-byte tagged result, 128 fields and scalar tags. Other block layouts and non-ASCII ISO-8859-1/UTF-8 need captures. Unsupported bytes, missing required tags or padded structural fields can lead to a retained framing or parsing failure. |
| Result identity | Guide C p. 4-6; ADR 0035 | Minute precision cannot distinguish runs. Retransmission, rerun and correction behavior still needs captures. |
| QC | Guide C pp. 4-5, 4-8–4-9, B-7; Manual F pp. 8-3, 8-14 | Confirm the wire classification of linearity uploads and whether controls with other identifiers carry the exact Appendix B flags. |
| Transport and syntax | Guide C pp. 2-6 and chapters 6–9 | BCI Link also describes ASTM-derived XML over FTP for the VIDAS PC. Its file exchange and XML message schema are outside this serial stack. |

## Evidence

Level: documented

Synthetic recordings cover quantitative, qualitative, invalid and
bad-checksum uploads in both modes. See the
[Literal quantitative](recordings/literal-quantitative.rec.jsonl) and
[Alternate bad-checksum](recordings/alternate-bad-checksum.rec.jsonl) cases.
Additional uploads cover the older [Manual F form](recordings/manual-f-alternate.rec.jsonl),
ambiguous sample layouts, controls and the HIV5 global and sub-assay forms.
The upload recordings run over TCP loopback and exercise the VIDAS
framing, dialog and reading code. To reach proven, replay de-identified
real-machine recordings for the workflows claimed.

## Open questions

- Confirm with the lab whether this connection carries only patient work. Test,
  training or demonstration results sent over a confirmed connection can reach
  the lab app as patient results.
- Read the installed VIDAS PC and BCI Link versions. Confirm the sample-ID
  ceiling, patient-ID limit and any identifier character restrictions.
- Confirm Literal or Alternate, active CR/LF switches, serial parameters
  including flow control and parity reporting, both connector genders and
  cable pinout. Check the configured codepage, case, date format, enabled
  fields and result-release mode. Check whether `ci` carries a name and
  whether the upload then provides a separate trusted sample field.
- Capture a de-identified result of each type, a Cx and QCx control, a
  linearity upload, a retransmission, a rerun and a correction. Check whether two runs
  can finish in the same minute and whether resends keep `tt` and `td`.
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
