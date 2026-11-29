# Roche cobas e 411

## Machine

The disk and rack versions use the same serial host interface. The analyzer
offers two ASTM protocol types. Elecsys sends at most one record per frame
and provides a per-test completion time. cobas can pack records and sends
site-assigned host test codes. This definition is for result reception.

## Connection

Use the analyzer's RS-232C HOST port with a cable no longer than 15 m.
Roche recommends 9600 baud, eight data bits, no parity and one stop bit.
The cable drawing loops the analyzer's handshake pins locally. Confirm the
host flow-control setting against the installed cable and host
configuration. See HIM v2.3 §3,
Tables 1–3 and the cable drawing, and HIM v2.2 §B.

The stack uses LIS01 framing and link dialog and LIS02 records for the
analyzer's E1381-91 and E1394-era interface. It accepts up to 240 text bytes
per frame, uses uppercase checksum digits and yields to the analyzer on
simultaneous ENQ. The host uses the standard 15-second send bound and
30-second receive bound. In normal and record-only operation, the 15-second
analyzer reply window covers storage and the ACK or NAK write together.
Serial I/O also has a 15-second operation bound
(`transport.operation_timeout_ms`).
See HIM v2.3 §5, pp. 14–20, and LIS01-A2 §§6.5.2.3–4.

The syntax parser's 1 MiB message, 4,096-record, 65,536-byte record and
128-field, repetition and component ceilings are Analyte limits. A full
247-byte frame takes about 257 ms to transmit at 9600 8N1, before the
receiver replies. At 11 bits per character it takes about 566 ms at 4800,
283 ms at 9600 or 142 ms at 19200. When the host is busy, the analyzer's
six 10-second retry intervals can take about a minute (HIM v2.3 §5, p. 18).

## Settings on the machine

### Setup questions

| Setup setting | Where to read it |
| --- | --- |
| Protocol type and QC additional information | On the analyzer, open Utility > System > Host Communication Setting > Condition. Read Protocol type. For cobas, also read QC additional information and choose Control name or Lot No. |
| Installed analyzer software version | Confirm the applicable Host Interface Manual for the installed software. Choose Documented interface (HIM v2.2 or v2.3) if that coverage has been confirmed, or Other version (not checked). |
| Serial speed, data bits, parity and stop bits | In the same Condition window, match RS232C Speed and Frame. Setup validates the three speeds (4800, 9600 and 19200) and the eight documented character formats (HIM v2.3 §3, Tables 1–3). |
| Repeated results | Always ask me. HIM v2.3 §6 Table 18 supplies no stable run field. |
| Serial flow control | Confirm from the installed HOST cable and host serial configuration. The analyzer's documented menu has no flow-control field. |

HIM v2.3 §3 recommends Elecsys and leaves the protocol selection to the
installation. The definition requires an answer. Confirm automatic upload,
STAT upload and communication trace on the same screen. For STAT uploads,
By Sample waits for all results for the sample. By Test sends each result
as it becomes available (HIM v2.3 §3, Table 3).
Automatic session recovery, QC additional information and Send result
only are cobas-only settings (HIM v2.3 §3, Table 3, p. 8). In cobas mode,
set Send result only to Yes while orders are disabled. This suppresses
real-time inquiries and still allows batch transfers. Elecsys mode has no
equivalent setting. With no tests registered, allow for the analyzer to
wait for a host reply before cancelling. The documented wait is 15 seconds
on disk models and approximately 40 seconds per rack on rack models
(HIM v2.3 §7, pp. 48–50).

Enter the host code for every assay in use, including newly added assays,
under Utility > Host Communication Setting > Host Test Code in both
protocol types (HIM v2.3 §3, pp. 7–8).

In cobas mode, Review by Exception can suppress automatic uploads of tests
with the configured exception alarms. For batch uploads in Send to Host,
turn on With Review by Exception Results to include these tests. The Not
Send Host filter limits the batch to samples the analyzer has yet to send
(HIM v2.3 §6, pp. 41–42, and HIM v2.2 §E, p. E-17).

Both HIM revisions mention analyzer software 02-04 in the change history
for duplicate orders. The manuals give no analyzer software range for the
inbound link rules. Setup records the lab's interface choice without a wire
software check. In cobas mode H.5.2 is the fixed communication-program
version `1`. Analyte retains it in the raw upload. Elecsys omits the field.

### Record-only checklist

| Confirm or capture | Manual |
| --- | --- |
| Protocol type and automatic upload on the Condition screen. For cobas protocol type, confirm Send result only is Yes for routine recording. | HIM v2.3 Figure 1 and Table 3 |
| A diluted sample, and a supervised barcode order request if the lab uses that workflow. | HIM v2.3 Tables 17–18 and pp. 48–50 |

Open evidence: whether the result already includes the dilution and how the
installed analyzer behaves when Record only cannot return tests.

If Record only cannot confirm custody of an ENQ or complete frame, it sends
NAK within the original ASTM reply window when the link can still write and
ends the session (HIM v2.3 §5, pp. 18–20; LIS01-A2 §6.5.2).

## Supported workflows

Normal connections interpret patient and QC uploads and retain the raw
wire data. Outbound orders and query replies are disabled. When an inquiry
arrives, Analyte journals and acknowledges the frames and sends no
application reply. Roche also documents real-time and batch patient and QC
uploads, real-time patient inquiries and batch order downloads. Calibration
results and QC order queries are outside these workflows. See HIM v2.3
§4, Tables 4–5.

A record-only connection (ADR 0034, note of 2026-11-27) uses the shared
ASTM capture profile and stores every chunk before any reply. It asks the
protocol type and keeps this definition's packing departure for the two
cobas types, so a verified packed frame is acknowledged there and refused
with NAK in Elecsys. A frame failing its checksum is refused and kept.

After a completed transfer containing a Q record, including cancellation,
record-only capture attempts a generic LIS02 query-error transfer. The host
sends ENQ (05 hex), then, with link ACKs, the two records below in frames 1
and 2 and EOT (04 hex). `<time>` is the host timestamp in YYYYMMDDHHMMSS±hhmm
format. Each CR shown below is the byte 0D hex.

~~~text
H|\^&|||Analyte|||||||P|LIS2-A2|<time>\r
L|1|Q\r
~~~

For each record the frame bytes are STX, ASCII frame number, the record
including CR, ETX, two uppercase ASCII checksum digits, CR and LF. This
generic header differs from the cobas reply's TSDWN^REPLY and H.13 value
1. Roche acceptance of the generic reply and its behavior on cancellation
remain open (LIS02-A2 §12.3, HIM v2.3 §6 Tables 11–14 and §7 pp. 48–50).

### Gaps closed by this definition

Field positions count the record identifier as position 1. See HIM v2.3 §6.

| Manual locator | What the definition handles |
| --- | --- |
| §5, pp. 14–20, §6, p. 25 and §7, pp. 49–50 | Both protocol types use the documented frame size and the standard host receive bound. Both cobas QC settings allow packed inbound uploads and inquiries. |
| §5, pp. 18–20 | One host deadline covers storage and the ENQ or frame reply write. |
| Tables 12–13 and §7 pp. 51–53 | A completed Elecsys upload has blank L.3, and a completed cobas upload has L.3 N. Analyte retains the terminator code and holds the entire upload for review when its application completion is unsupported or signals an error. |
| Table 16, including note 2 | Sample ID is O.3.1. O.4.5 marks SAMPLE/CONTROL or cobas patient/control types. In cobas, the model keeps O.4.5 as instrument specimen type and O.16 as the specimen descriptor. For non-QC specimens, O.16 takes precedence on disagreement. O.4.5 and order action O.12 still identify controls. QC labels and generated IDs are held without making them patient IDs. |
| Table 18 | Elecsys uses the application number in R.3.4, including any generation digits sent. cobas uses the first slash part of R.3.4, which can identify a calculated result. The respective code systems are `roche.cobas-e411.elecsys-application` and `roche.cobas-e411.host-test-code`. The lab app owns assay and specimen names. |
| Tables 17–18 | Elecsys reads dilution and predilution in R.3.5–6. cobas reads the remaining slash parts of R.3.4. Whether the analyzer already applied dilution remains unknown. |
| Table 18 | The exact R.4 value, R.5 unit, R.6 range where present, R.7 flags and R.9 status are kept. No unit conversion is configured. Elecsys R.12–13 and cobas O.23 are retained as source times. O.23 describes sample-level reporting. |
| Table 18 and ADR 0035 | Repeats use the exact sample ID and test code in all three protocol settings. The Elecsys R.13 time stays as source evidence. Cobas R.9 C stays visible as a rerun marker. |
| Tables 19–20 | C.4 carries the alarm number and Elecsys can include transmitted text. The raw comment is kept. |
| Table 11 | cobas H.5.2 is the fixed communication-program version. H.13 is the wire-format version. |

**Repeats.** A first eligible result for a sample and test can go to the lab
app. Later receipts for that key wait in Needs review. HIM v2.2/v2.3 §6
Table 18 describes Elecsys R.13 as completion time and omits it in cobas
format. Installed resend and rerun behavior still needs recordings.

#### Elecsys result status

Analyte retains the exact R.9 code alongside the status summary below
(HIM v2.3 §6, Table 18, p. 41 and HIM v2.2 §E).

| R.9 | Analyzer meaning | Analyte summary or handling |
| --- | --- | --- |
| `F` | Latest result | Unknown |
| `X` | Test could not be performed | Not performed |
| `R` | Result already sent | Unknown. If this changes content under the same measurement key, the receipt goes to Needs review. |
| `V` | User released the result on the analyzer | Unknown. The code records the user's action on the analyzer. |
| `Y` | Analyzer blocked the result | Unknown |
| `+` | User blocked the result on the analyzer | Unknown |

### Gaps still open

| Gap | What closes it |
| --- | --- |
| Protocol, QC and cable settings (§3 Tables 1–3) | Setup asks for the protocol and cobas QC choice and all five cable settings. Read the choices from Condition and confirm flow control from the installed cable and host configuration. |
| Installed assay kinds (§3 pp. 7–8, §6 Table 18) | Collect the lab's host-code table with quantitative or qualitative kind per assay. Setup does not ask for this. An ambiguous second R.4 component stays held until its kind is confirmed. Assay names belong to the lab app. |
| Upload and recovery settings (§3 Table 3, §6 pp. 41–42) | Confirm automatic upload, STAT grouping, communication trace, and cobas automatic recovery and Send result only. Check the Review by Exception and batch filters. Setup does not ask for these settings. |
| Installed release and applicable manual (revision history, §6 Tables 11 and 14) | Setup asks for documented coverage or Other. Confirm the release installed at the lab and its applicable HIM. Obtain Roche compatibility or change notes establishing firmware coverage. |
| Reruns, resends and corrections (§6 Table 18) | Record consecutive same-assay runs and Data Review resends in both dialects. Compare Elecsys R.13 and look for independent cobas run or correction evidence. |
| QC label, Elecsys request time and cobas inquiry specimen type (§3 Table 3, §6 Tables 14 and 16) | Capture both QC label modes, Elecsys uploads carrying request time in O.7 or O.8, and an inquiry with the analyzer release recorded. Verify the lot-mode layout before splitting the retained label. |
| Barcode failure and carrier coordinates (§6 Table 14, §7 pp. 48–50) | Capture missing and unreadable barcodes with identified and generated rack numbers. Confirm what response the analyzer will accept. |
| Link timing, contention, and query errors (§5 pp. 17–21, §6 Tables 11–14, §7 pp. 48–50) | Record busy NAK, simultaneous ENQ, retries and session recovery. Confirm Roche's immediate contention response, the disk and rack query cancellation timing, cancellation during lookup, and acceptance or rejection of the generic record-only and synthetic structured error replies. |
| Order downloads (§4 Tables 4–5, §6 Tables 11–17, §7 pp. 48–54) | Before enabling orders, capture real-time replies and batch downloads in both dialects, including replacement and receiver rejection after frame ACK. Verify Elecsys batch bytes and the cobas batch O.5 separator, the exact query coordinates, the 18-test selection limit, and overwrite at the 2,000-test batch capacity. |
| Character set and escapes (§6 pp. 26, 43, appendix pp. 58–59) | Obtain Roche's alarm character set for the installed release and capture a documented escaped delimiter in a specimen label or alarm. Strict ASCII retains undecodable uploads for review. An unsupported escape or a specimen ID whose decoded spelling differs from its source also goes to review. |
| Dilution (§6 Tables 17–18) | Obtain the Roche assay instructions establishing whether the transmitted result already includes dilution for the installed assays. |

## Departures

The definition declares `astm_frame_limit` (247 bytes, HIM v2.3 §5 Table
6 and HIM v2.2 §D p. D-3) in every mode. The two cobas profiles also declare
`astm_packed_records_in_frame` (HIM v2.3 §5 p. 14 and HIM v2.2 §D.1
p. D-2). Both rules cover the inbound ASTM link, including result uploads
and test inquiries. The manuals describe them for the model, so both
software choices use them. A bad checksum still receives NAK.

## Evidence

Level: documented

Synthetic replays through the normal stack check successful Elecsys and
cobas completion, held error and unknown terminators, conflicting cobas
specimen codes, held control readings in both QC modes, held rerun readings,
bad-checksum rejection and retransmission, and query silence with orders
disabled. Two structured-query recordings replay exact replies and cancellation
with test-only order overrides. There are no hardware or vendor-simulator
recordings.

## Open questions

- Which manual covers the installed analyzer, and which host codes, assay
  kinds, cable settings and upload filters does the lab use?
- Do de-identified onsite recordings settle the remaining questions about
  QC labels, repeated results, barcode failures and query and batch replies?
- What alarm character set and reported-value dilution behavior does Roche
  document for the installed release and assays?

## Sources

- Roche cobas e 411 Host Interface Manual v2.3 (March 2016), §§3–7.
- Roche cobas e 411 Host Interface Manual v2.2 (November 2013), §§B–F.
- CLSI LIS01-A2 §§3, 6 and LIS02-A2 §§5–12 for the Analyte baseline.
- [Background research](../../../docs/research/machines/cobas-e411.md) and
  [ASTM policy](../../../docs/protocols/astm/decisions.md).
