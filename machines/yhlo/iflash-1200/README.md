# YHLO iFlash 1200

## Machine

The [machine definition](machine.toml) is written from the interface manuals
and ships at evidence level documented (ADR 0034 amendment, 2026-11-26). No
real analyzer has confirmed it yet. A de-identified recording can support
a higher evidence level for the capabilities it exercises.

The iFlash 1200-A is run from an analyzer PC. The service manual installs it
with the iFlash 3000 PC software: the installer offers the 1200 as one model,
and the PC's folders, logs and LIS screens are those of the iFlash 3000
(service §§6.3.2 and 6.4). The LIS manual V1.1 is written for the iFlash 3000
series. The shared installer makes those wire rules a provisional fit for
the one build shown below. Staff can enter
a tube barcode with a handheld scanner at the PC.

The service manual's iFlash 1200 installer shows PC build V1.01.10.01.10
on the confirmation and completion screens (§6.3.2.1, p. 93, Figures 6-39
and 6-40). The LIS settings screenshot shows only a short V1 label (§6.4.1,
p. 96, Figure 6-48). Read the full build from the installer completion
screen or confirm it with the installer. LIS V1.1 §2.3.1, p. 11 assigns
MSH-3 to the application and MSH-4 to the model. The definition has no wire
selector for the PC build.

## Connection

The definition offers the TCP profile. The iFlash PC connects to the LIS, so
Analyte listens. In **Utility → System settings → LIS settings**, set
Transmission mode to TCP/IP and enter the Analyte listener's address and port
(service §6.4.1). Put that listener and the iFlash PC's source IP in the
site's `endpoint` and `allowed_peers` (ADR 0026). The manuals give no fixed
port.

HL7 2.3.1 messages end each segment with CR and travel in MLLP blocks, with
VT before the message and FS CR after it (LIS V1.1 §§2.1.1–2.1.4). On the
same screen the Protocol field must read HL7: the screen also offers ASTM
(LIS V1.1 §3), which this definition does not cover.

The service manual's **Respond timeout limit** defaults to 15 s and describes
the timeout for connecting to the LIS (service §6.4.2.1, p. 97). Analyte uses
a 10 s transport-operation limit for reads and writes and a 30 s HL7
receive limit. The shared configuration requires a dialog send timeout,
which this HL7 receiver does not use. Measure installed transaction times
before qualifying those limits. Auto reconnection uses an interval of 30 to
60 s. Connect to LIS after startup is a separate checkbox.

## Settings on the machine

### Setup questions

Setup asks exactly these. Staff read each answer on the iFlash PC.

| Choice | Values | Where staff find it | Suggested |
| --- | --- | --- | --- |
| `communication_type` (analyzer mode in Record only) | `one-way` (results only), `two-way` (results, with order replies pending site verification) | iFlash PC → Utility → System settings → LIS settings, Communication type | None: the manuals give no factory default |
| `encoding` | Confirm TCP/IP, HL7 and ASCII-only text, and review both real-time transmit options against the lab workflow | iFlash PC → Utility → System settings → LIS settings (service §§6.4.1–6.4.2.1) | None |
| `software_version` (both connection modes) | V1.01.10.01.10, Other version (not checked) | iFlash PC installer completion screen | None |
| Repeated results | Always ask me | LIS V1.1 §2.3.4.1 gives no stable run field | Required |

Choose V1.01.10.01.10 only when the full build is confirmed. Choose Other
version (not checked) for any other or unconfirmed build. Overview warns
about that choice. Its standard HL7 profile has no iFlash departures. Use
record-only mode to capture the installed dialect.

On the checked build, either communication choice refuses a readable record query
with QCK^Q02 and AR. Two-way order delivery still requires evidence from the
installed PC.

### Other settings to check on the iFlash PC

- **Protocol:** HL7. ASTM is not covered.
- **Encoding:** Confirm that PC ASCII mode sends only ASCII characters. LIS V1.1 §1.3 offers UTF-8 and an "ASCII" option.
  ASCII actually uses the PC's local code page, for example GBK on a Chinese
  Windows. Analyte reads strict ASCII, so a byte outside ASCII is refused
  visibly and kept. The manual does not say which MSH-18 label the UTF-8
  option sends, so it is not offered.
- **Real-time transmit completed test / uncompleted test:** each checkbox
  sends the current day's results when a sample changes state
  (service §6.4.2.1). Uncompleted results have no documented wire marker.
  Analyte holds uploads whose received status does not establish completion.
- **Channel No.** per assay (service §6.4.2.2). This is the OBX-3 code
  Analyte delivers. Give the lab app team the list. The `test_system` is
  `yhlo/iflash-1200` (ADR 0029). No test list ships with Analyte.

### Record-only checklist

| Confirm or capture | Manual |
| --- | --- |
| One-way communication for routine recording, on the PC's LIS settings screen. | Service Manual §6.4.1, Figure 6-48 |
| A manually diluted sample, and a supervised barcode order request if the lab uses that workflow. | LIS V1.1 §§2.2.2, 2.3.4.1 and 2.4.2 |

Open evidence: how the installed PC reports manual dilution and which
query and reply fields the installed version uses.

On the checked build, Record only echoes the upload ID and category in the
result ACK after the chunks are durable (LIS V1.1 §§2.3.1–2.3.2, 2.4.1).
With Other version, the capture uses the standard HL7 ACK.

## Supported workflows

| Wire behavior | Handling | Source |
| --- | --- | --- |
| Patient result upload | ORU^R01 with MSH-16 `0`, then PID, OBR and one or more OBX. The sample ID is OBR-2, the tube barcode, kept as written with case and leading zeros. OBR-10 gives rack and position. OBR-9 keeps the manual dilution factor, with its application unknown. OBR-6 is the collection time. OBR-15 is retained as specimen text. The source of the barcode entry is unknown. | LIS V1.1 §§2.2.1, 2.3.4.1 |
| Observation | OBX-3 is the Channel No., kept as sent. OBX-5 is the value as written. OBX-6 keeps the unit, with no conversion. OBX-7 is the reference range and OBX-8 the flag (L, H, N). OBX-9 is the qualitative call with OBX-10 as its reference. BOTH requires both the OBX-5 number and the OBX-9 call and keeps each source value. An incomplete BOTH upload is held. The `\.br\` escape decodes as an in-field line break while the original spelling is retained. ST can carry only a call. Composite OBX-5 or OBX-13 values are held because the site-specific SI channel is unconfirmed. OBX-13 is the raw result and OBX-14 the observation time. | LIS V1.1 §2.3.5 |
| QC upload | ORU^R01 with MSH-16 `2`: OBR only. OBR-11 counts the controls. OBR-12 to OBR-15 and OBR-17 to OBR-20 list each control's number, name, lot, expiry, level, mean, SD and value. A row maps only when the count and every list agree. OBR-7 supplies the measurement time. OBR-14 is kept as lot text. Without a documented measurement identity, controls stay held. | LIS V1.1 §§2.2.1.4, 2.3.4.2, 2.4.1.2 |
| Calibration upload | MSH-16 `1` is kept raw and held. | LIS V1.1 §2.3.1 |
| Result acknowledgment | AA after durable storage of the raw upload and its accepted or held outcome. For categorized uploads the ACK echoes the numeric upload ID in MSH-10 and MSA-2, echoes the category in MSH-16, and writes the documented MSA-3 description and MSA-6 `0` for AA, including the illustrated trailing fields. An unsupported MSH-12 gets AR with ERR code 203 after storage. The manual says AE or AR can trigger up to two resends. | ADR 0010, LIS V1.1 §§2.3.2 and 2.4.1, pp. 12–14, 30–32 |
| Barcode query | The manual documents QRY^Q02, QCK^Q02, DSR^Q03 and page ACK^Q03. The checked build sends QCK^Q02 with MSA AR/200, ERR 200 and QAK AR for a readable record query. DSR is disabled in the shipped profile. | LIS V1.1 §§2.2.2, 2.3.6–2.3.11, 2.4.2 |
| Repeats | The exact barcode (OBR-2) and channel code form the key. An eligible first result can go to the lab app. Later results for the same key and results without a barcode wait in Needs review. | LIS V1.1 §2.3.4.1, p. 17, ADR 0035 |

LIS V1.1 §2.3.4.1 describes OBR-3 as the sample serial number and OBR-8
as observation end time. The resend rules in §2.3.2 leave the behavior
of those fields across resends and reruns open. They stay as source
evidence. The sample-and-test key uses OBR-2 and OBX-3.

Incomplete patient reports and QC results without measurement identity
remain in Needs review. A recording from the installed 1200 is still
needed to establish final report status and any run identifier.

## Departures

The rules below are ADR 0015 declarations for model `yhlo/iflash-1200`,
build V1.01.10.01.10 and HL7 2.3.1, at level documented.
Each communication type selects its declarations through
`[[choice_departures]]`. This coverage comes from the shared installer and
the 3000-series LIS manual. The unchecked version choice enables none of
these rules.

| Rule | Modes | What it allows | Source |
| --- | --- | --- | --- |
| `hl7_msh16_message_category` | one-way, two-way | MSH-16 of an ORU^R01 carries the upload category: 0 patient, 1 calibration, 2 QC | LIS V1.1 §§2.2.1, 2.3.1, 2.4.1 |
| `hl7_categorized_oru_results` | one-way, two-way | The documented patient scalar and OBR-only QC layouts | LIS V1.1 §§2.3.4.1, 2.3.4.2, 2.3.5, 2.4.1 |
| `hl7_categorized_result_ack` | one-way, two-way | Correlated ACK^R01 with category echo, MSA text and outcome | LIS V1.1 §§2.3.2, 2.4.1 |
| `hl7_record_display_query` | one-way, two-way | Correlated QCK^Q02 refusal for a readable record query | LIS V1.1 §§2.2.2, 2.3.2, 2.3.8–2.3.9, 2.4.2.1 |

No rule reads a blank OBR-25 as a final report. The manual lists OBR-25 but
never says what a blank one means, and only F is documented for OBX-11.
Patient results with a blank OBR-25 therefore stay held for an operator. No
`hl7_absent_obr25_means_final` rule is declared.

### Upload limits

LIS V1.1 §§2.2.1.3 and 2.3.5 give OBX-5 a length of 65,536 and describe
grouping uploads when a sample has more than 50 items. Analyte maps up to
16,384 bytes per OBX-5 text value in this ASCII profile. A larger value
inside a readable frame is held with the original receipt. The tests
exercise 16 KiB, a 64 KiB value held at mapping, and synthetic groups of
50 and one observation.

The frame and parser each allow up to 1 MiB per message. The parser also
allows up to 4,096 segments, 256 fields per segment and 256 repetitions per
field. Its record-byte and component settings do not impose independent HL7
limits. Fifty 64 KiB values alone total 3,276,800 bytes, before headers and
other fields. An over-limit frame is refused, with the bounded bytes received
through the stop and a reason retained for review. Analyte cannot recover
bytes the PC has yet to send. No accepted value is truncated.

### Gaps

| Gap | What closes it |
| --- | --- |
| PC build, communication mode, encoding, listener and peer IP | Setup collects these. Read the installer build and LIS screen, verify the actual byte repertoire and use the installed TCP addresses. |
| Protocol, transmission and automatic upload settings | Setup asks staff to confirm TCP/IP, HL7 and the two real-time transmit options. Record the PC's connect timeout, reconnect interval, startup connection and auto-reconnection settings at the site (service §§6.4.1–6.4.2.1). |
| SI and assay channels and specimen vocabulary | Read each assay's Channel No. on the PC (service §6.4.2.2) and confirm the lab app's specimen codes. Hold composite readings until the SI channel and layout are established. |
| Serial | If the lab uses RS-232, record port, baud, data bits, stop bits and parity from LIS settings and confirm cable and flow control. Determine capacity and deadlines from the installed baud, bit format and upload grouping. This definition supports TCP. |
| 1200 build and ACK acceptance (LIS V1.1 §2.4.1) | Synthetic Record-only replays match the patient and QC replies apart from the host timestamp. Confirm the installed PC accepts both uploads without retries or alarms. Record accepted, held and rejected replies during normal commissioning. |
| Barcode entry, reports, QC, dilution and identity | Capture scanned, typed and unlabeled samples, completed and uncompleted reports, resends, reruns and edits. Confirm OBR-2/3/8/9/25, OBX-4/11, QC channels and columns, and any wire counterpart of the service alarm marks. A blank OBR-25 and unsupported QC identities stay held. |
| Byte repertoire and transaction limits | Capture non-ASCII text and its MSH-18 in each installed encoding. Record maximum upload sizes and timing at which the PC retries or abandons the exchange. |
| Barcode query and paging | Capture QRF-1, QCK and DSR routing and IDs, and the page ACK trigger and correlation on retries for found, empty and failure cases. LIS V1.1 §2.4.2.1 uses an `iFlash3000` token, reuses IDs and shows ACK^Q03. Service §6.4.3.1 Figure 6-51 labels it ACK^R03. Confirm whether blank DSP-22 is allowed and which priority and specimen rows the PC accepts. |
| Other order workflows and ASTM | Confirm whether the installed build offers sample-number or time-range queries, unsolicited DSR, or ASTM. Capture each workflow before enabling it. |
| Calibration and ambiguous wire rules | Obtain the 1200-A HL7 interface manual for build V1.01.10.01.10 referenced in service §6.4.1, including calibration layout and any build-specific status or serial-link tables. Calibration stays held with its original receipt. |

## Evidence

Level: documented

The [synthetic recordings](recordings/) use invented identifiers and values.
Result ACKs compare every byte except MSH-7, which the host supplies. Held
uploads cover incomplete reports, a missing assay code and QC without
measurement identity. A two-way replay delivers a final patient report once
and checks that a later upload for the same sample and channel stays in Needs
review (ADR 0035). Both communication modes exercise the checked build's QCK
refusal.

The Record-only tests replay `quantitative` and `quality-control` using the
shipped definition and compare the same acknowledgment bytes in both modes.

The [synthetic order profile](replay-orders.toml) uses the manual's iFlash
3000 example scope. It exercises two display pages with a durable ACK per
page, and AR for an unavailable cache or mismatched QRF-1. QCK echoes the
query ID. Synthetic DSR pages use distinct IDs so a delayed page ACK cannot
settle the next page. Installed ID behavior remains open. Synthetic data
confers no installed-analyzer evidence.

## Open questions

- What are the full PC build, LIS screen settings, connection timings and
  maximum upload size at the site?
- Which Channel No. values identify each assay and SI, and which specimen
  codes does the lab app use?
- What do the protected LIS log under `D:\iFlash3000\SystemLog` and
  de-identified TCP captures show for report completion, QC, barcode entry,
  encoding and the query exchanges in the gap table?
- Does the installed PC keep sending patient and QC uploads in Record only
  without retries or alarms after receiving the categorized ACK?
- Can YHLO supply the build-specific interface manual and calibration layout?

## Sources

- YHLO LIS Protocol Manual V1.1 (2018), §§1.1–1.3 and 2.1–2.4. The model list
  in §1.1 names iFlash 3000 variants. §3 (ASTM) is not used.
- YHLO Service Manual AF-14-iF10-001/A0 (2020), scope and §§6.3–6.4. It
  covers the iFlash 1200-A and iFlash 3000-M, installs the 1200 with the
  iFlash 3000 PC software and gives the LIS settings screen.
- [Repository research](../../../docs/research/machines/iflash-1200.md)
  and [HL7 protocol notes](../../../docs/protocols/hl7/README.md).
