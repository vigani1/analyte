# BioCARE Biolyte 2000

## Machine

Electrolyte analyzer. Appendix VI documents Na+, K+, Cl- and Li+ on the
wire. Confirm which electrodes are installed on the lab's unit.

The [machine definition](machine.toml) is written from the Service Manual
V4.2A and ships at evidence level **documented** (ADR 0034 amendment,
2026-11-26). The definition awaits confirmation on a real analyzer. It keeps
preliminary measurements for review with unknown processing mode. Sample
and test identify repeats.

## Connection

The rear DB25 female RS-232 port uses 9600 baud, 8 data bits, no parity and
one stop bit (Service Manual V4.2A, pp. 13–14). Setup suggests those values.
Appendix I p. 73 lists a serial diagnostic and gives no menu for changing
the settings. The lab chooses flow control with no
suggestion (ADR 0031): the pinout lists CTS, RTS, DTR and DSR, but the manual
does not say which handshake the analyzer uses.

The analyzer initiates with ENQ, the host replies with ACK or NAK, and the
analyzer ends with EOT. Each documented frame is STX, a frame number
(1–7 then 0 in the ASTM cycle), one CR-terminated record, ETX, two
hexadecimal checksum digits and CR/LF. The checksum sums the frame
number through ETX modulo 256. The host has 15 seconds for establishment
or frame acknowledgment. The receiver waits up to 30 seconds for the
first or next frame or EOT. The analyzer retries ENQ once after silence
and aborts after six failed sends of a frame (Appendix VI §§2–3 and p. 86).
These deadlines equal the LIS01-A2 defaults the definition uses. The ASTM
stack supplies the frame bound and instrument contention priority. Analyte
supplies the separate transport and parser limits and stores each frame
before acknowledging it. The definition uses strict ASCII based on the
documented R.4 value format and the printed transfer (Appendix VI pp. 84, 86).

## Settings on the machine

Read the software version from **Menu → 4 (Software version)**. The menu
also has Data → Transfer and settings for test selection, units and
resolution (Appendix I, p. 73). These settings change the analytes,
unit strings or value text on the wire; Analyte passes each through as sent,
so none of them is a Setup question. Appendix VI gives one layout and
establishes neither a transfer mode choice nor firmware-dependent field
layouts. The only ADR 0032 choice is the software version.

### Setup questions

| Setup asks | Where staff find the answer |
| --- | --- |
| Baud, data bits, parity, stop bits | Suggested values 9600, 8, none, 1 match the documented serial port (Service Manual pp. 13–14). |
| Software version coverage (no suggestion) | **Menu → 4 (Software version)** on the analyzer (Appendix I p. 73 and Appendix V step 10, p. 79). Setup offers **Documented upload layout (Service Manual V4.2A)** and **Other version (not checked)**. Both use the same layout and leave the software version unchecked. Overview shows the warning for either selection. |
| Flow control (no suggestion) | Confirm the wiring and flow control with the lab or vendor. Service Manual p. 14 lists the handshake pins but does not identify the method in use. |
| Repeated results | Always ask me. Appendix VI pp. 83–85 gives no stable run field. |

Appendix II p. 75 lists sample **ID**, accession (**Acc.**) and **Name**
separately. Appendix VI pp. 82–83 describes P.4 as a laboratory-assigned
patient ID, lists P.6 and O.3 as unused, and gives no dedicated wire field
for accession. The manual leaves the keypad-to-wire mapping and what
appears on the printed slip unconfirmed. A blank P.4 is held.

### Record-only checklist

| Confirm or capture | Manual |
| --- | --- |
| The analyzer's Data → Transfer command for stored results. | Service Manual V4.2A Appendix I, p. 73 |
| Urine and CSF if the lab uses them, including the documented urine dilution workflow. | Service Manual V4.2A p. 61 and Appendix II, p. 74 |

Open evidence: which, if any, fields distinguish these specimen types or
their processing in installed uploads.

## Supported workflows

Result upload only. Appendix VI §2 makes the analyzer the sender. The host
returns link acknowledgments. No queries or orders are configured. Menu
transfer of stored data is the documented workflow.

| Wire field | Documented meaning and how the definition uses it |
| --- | --- |
| H.5.3 / H.5.4 | Software version and analyzer serial number. H.5.3 remains the selector for a future evidenced comparison. The example summary on p. 85 lists `2.1.1.1`, while the serialized header on p. 86 contains `1.2.1.1`. Neither token is paired with the version screen. H.14 is transmission time. H.3 and H.12 are unused. |
| P.4 | The laboratory-assigned ID, blank when unavailable. It is the sample ID, kept exactly as sent, including padding and leading zeros. |
| O.3 / O.4 | O.3 is unused. O.4 is the analyzer's sample serial number. Its reuse behavior is unverified, and Analyte keeps it out of the identity key. |
| O.16 / O.26 | Specimen descriptor (Serum/Plasma, Whole Blood or Urine) and preliminary report code P, kept as result details. One P and one O record per message, each with record sequence 1. |
| R.3 | Component 4 carries the BioCARE analyte code, passed through under `test_system = "biocare/biolyte-2000"` (ADR 0029). Component 5 is the measured (M) or calculated (C) marker. The lab app owns the names and test list; none ships. |
| R.4 / R.5 | ASCII value text, possibly padded, and the original unit (`mmol/L` or `mEq/L`). Value and unit spelling are kept as sent; there is no unit translation or conversion. |
| R.7 / R.9 / R.12 | Abnormal flags and observation status are unused. The analysis start time appears on the first R record only. |
| L.3 | N for normal termination, T for sender abort (Appendix VI §13.1.3, p. 85). T holds every result. |

**Repeats.** Appendix VI pp. 83–85 documents only the sample ID and test
code for this key. R.12 appears on the first result, R.13 and R.9 are unused,
and O.4 reuse is unverified. Later receipts for the same sample and test wait
in Needs review. Preliminary reports (O.26 P) remain held on the first receipt.

**Controls.** The layout has no patient/control marker, so every result
carries an unknown material class. No rule is invented.

## Departures

`astm_repeat_enq_after_lost_ack` is documented for Biolyte 2000 Data
Transfer uploads in Appendix VI §2.1. The manual describes this behavior
for the model, so its scope is `firmware = "unknown"` with manual coverage
for unknown firmware. After 15 seconds without a reply reaching the analyzer,
the analyzer repeats ENQ once. The host acknowledges the repeated ENQ before
any frame and starts a fresh 30-second first-frame window after that ACK.
A third ENQ during the transfer cannot restart the timer.

The p. 86 frame description contains one record ending in CR per ETX frame;
the research does not establish packed-frame support. Analyte refuses
multiple records per frame under LIS01-A2 §§3.3.2/6.3.1.1; no packed-frame
tolerance is declared.

### Gap report

| Manual source | Why it matters | Status |
| --- | --- | --- |
| Appendix VI §§2–4 | The documented editions are E1381-91 and E1394-91. Matching envelopes and timers establish only part of compatibility. | **Open.** Framing, dialog and syntax use LIS01-A2 and LIS02-A2; config cannot select the older editions. |
| Appendix VI §§2.1–2.2 | The analyzer repeats ENQ once. | **Closed:** the repeat ACK opens a fresh first-frame window. |
| Appendix VI §§2.1–2.2, p. 80 | The analyzer allows 15 seconds for each ENQ or frame reply. | **Closed in synthetic tests:** one deadline covers storage and the write. Record only sends NAK and ends the session when the chunk journal cannot confirm custody and the link can still reply in time. |
| Appendix VI §3 and p. 86 | The prose allows only 0–9 and A–F; the example prints lowercase. If the analyzer emits lowercase, Analyte NAKs the frame (raw bytes are kept). | **Open.** The conflicting evidence does not justify the lowercase-checksum departure; a capture decides. |
| Appendix VI p. 82, H.12, and p. 84, O.26 | A preliminary report gives no processing mode. | **Open.** Analyte retains the readings with unknown processing for review. Vendor evidence is needed to establish the processing mode. |
| Appendix I p. 73, Appendix V p. 79 and Appendix VI pp. 82, 85–86 | The location of the software version is documented, and the example tokens conflict. | **Open.** A capture paired with the version screen is needed before any band can be checked. |
| Appendix II p. 75 and Appendix VI pp. 82–83, P.4, P.6 and O.3/O.4 | The keypad mapping to P.4 is unconfirmed. | **Partly closed.** P.4 is kept as the sample ID, and a blank P.4 is held. Verify the mapping and ID spelling with distinct keypad entries in a capture. |
| Appendix I p. 73 and Appendix VI pp. 82–85 | A QC menu exists, but the transfer layout has no patient/control discriminator and does not say whether controls are exported. | **Open.** Material class stays unknown. No site choice can supply a marker missing from the bytes. |
| Appendix VI pp. 84–85, O.16, O.26 and R.9 | Specimen descriptor and preliminary report status. | **Closed:** kept as result details. Observation status stays unknown. |
| Appendix VI pp. 84 and 86, R.3/R.4 | Measured/calculated marker and padded values. | **Partly closed.** R.3.5 is read and the original value text is kept. The over-width notation on p. 84 has no exact wire example. |
| Service Manual p. 61, Appendix II p. 74 and Appendix VI pp. 84–85 | The analyzer can dilute urine, and the layout provides no dilution metadata. | **Open.** No dilution is inferred. |
| Appendix VI pp. 82–85, H.3, H.14, O.4, R.9, R.12 | No stable run ID or correction marker. | **Open.** P.4 and the test code support repeat review. Run evidence still needs real recordings (ADR 0035). |
| Appendix VI §13.1.3, p. 85 | L.3 T marks a sender abort. | **Closed:** the measurements are kept and held. |

## Evidence

Level: documented

The [recordings](recordings/) are synthetic ADR 0009 conversations with
made-up identifiers, values and times. Patient includes padding, leading
zeros, the four documented analyte code spellings and frame-number wrap.
QC is a hypothetical control run on the same documented layout. It
establishes no QC marker and makes no claim that the analyzer exports QC.
Empty optional fields leaves P.4 blank and places the start time only on
the first result. Broken checksum tests a correct lowercase checksum, an
incorrect uppercase checksum and an accepted uppercase retry.
The two lost-ACK recordings show the first ACK on the host side and a
second ENQ before the upload, modelling an ACK that never reaches the
analyzer. The first frame arrives at 35 seconds, 20 seconds after the
retry ACK (Appendix VI §§2.1–2.2, p. 80).

The machine replay suite replays them through the definition, with the
site answers in [replay.toml](replay.toml). Each lost-ACK recording checks a
different software selection. The suite checks wire replies, retained
measurements and zero result deliveries. Each lost-ACK replay also checks
that the ENQ retry is the one enabled departure. A shared de-identified
recording from a real analyzer is needed to raise the level to proven.

## Open questions

- Include establishment retries and first-frame timing when observed in a real trace.
- Record the analyzer's retry and recovery after a busy NAK in Record only
  (Appendix VI §§2.1–2.2).
- Which flow control and cable wiring does the installed analyzer use?
- Record Menu → 4 and H.5.3 from the same installed analyzer to establish
  the screen-to-wire pairing. Note the device serial and installed electrodes.
- Ask the vendor how processing mode is established with H.12 unused.
- Confirm which keypad field feeds P.4. Use distinct synthetic values for
  ID, Acc. and Name. Include leading zeros, mixed case and a blank-ID run,
  and compare the wire and printed slip.
- Capture patient uploads, a QC run, an out-of-range/failed result, a
  repeat transfer and a new run for the same specimen. Check checksum
  case, padding, QC visibility, result codes, values and ID stability. If
  urine is relevant, record the configured dilution and compare the wire
  value with the analyzer report. Confirm which actions trigger uploads.

## Sources

- BioCARE Biolyte 2000 Service Manual V4.2A, RS232 Port (pp. 13–14), urine
  handling (p. 61), Appendix I (p. 73), Appendix II (pp. 74–75), Appendix V
  (p. 79) and Appendix VI (pp. 80–86).
- [ASTM protocol notes](../../../docs/protocols/astm/README.md) and
  [machine research notes](../../../docs/research/machines/biolyte-2000.md).
