# Roche cobas e 411

## Machine

The disk and rack versions use the same serial host interface. The analyzer
offers two ASTM protocol types. Elecsys sends at most one record per frame
and provides a per-test completion time. cobas can pack records and sends
site-assigned host test codes. This definition is for result reception.

## Connection

Use the analyzer's RS-232C HOST port. Roche recommends 9600 baud, eight
data bits, no parity and one stop bit. The cable drawing loops the
analyzer's handshake pins locally. Confirm the host flow-control setting
against the installed cable and host configuration. See HIM v2.3 §3,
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

## Settings on the machine

### Setup questions

| Setup setting | Where to read it |
| --- | --- |
| Protocol type and QC additional information | On the analyzer, open Utility > System > Host Communication Setting > Condition. Read Protocol type. For cobas, also read QC additional information and choose Control name or Lot No. |
| Installed analyzer software version | Confirm the applicable Host Interface Manual for the installed software. Choose Documented interface (HIM v2.2 or v2.3) if that coverage has been confirmed, or Other version (not checked). |
| Serial speed, data bits, parity and stop bits | In the same Condition window, match RS232C Speed and Frame. |
| Repeated results | Always ask me. HIM v2.3 §6 Table 18 supplies no stable run field. |
| Serial flow control | Confirm from the installed HOST cable and host serial configuration. The analyzer's documented menu has no flow-control field. |

HIM v2.3 §3 recommends Elecsys and leaves the protocol selection to the
installation. The definition requires an answer. Confirm automatic upload,
STAT upload by sample or test, and communication trace on the same screen.
Automatic session recovery, QC additional information and Send result
only are cobas-only settings (HIM v2.3 §3, Table 3, p. 8). In cobas mode,
set Send result only to Yes while orders are disabled. This suppresses
real-time inquiries and still allows batch transfers. Elecsys mode has no
equivalent setting. With no tests registered, allow for the analyzer to
wait for a host reply before cancelling. The documented wait is 15 seconds
on disk models and approximately 40 seconds per rack on rack models
(HIM v2.3 §7, pp. 48–50).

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

### Gaps closed by this definition

Field positions count the record identifier as position 1. See HIM v2.3 §6.

| Manual locator | What the definition handles |
| --- | --- |
| §5, pp. 14–20, §6, p. 25 and §7, pp. 49–50 | Both protocol types use the documented frame size and the standard host receive bound. Both cobas QC settings allow packed inbound uploads and inquiries. |
| §5, pp. 18–20 | One host deadline covers storage and the ENQ or frame reply write. |
| Tables 16 and 18 | Sample ID is O.3.1. O.4.5 retains the source specimen code and marks SAMPLE/CONTROL or cobas patient/control types. Order action O.12 also marks QC. QC labels and generated IDs are held without making them patient IDs. |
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

| Manual locator | What still needs evidence |
| --- | --- |
| §3, Table 3 and §6, Tables 16 and 18 | Confirm the lab's exact host code table and which assays report quantitative or qualitative data. An ambiguous cobas value with a second component is kept for review without a confirmed test kind. The manuals describe the lot-mode QC label inconsistently, so the full label is retained unsplit. |
| §5, pp. 17–20 | Capture installed reply timing, retry delays and counts, and automatic session recovery. The shared link bounds do not model every Roche timer. |
| §6, Table 18 | cobas omits R.13. O.23 and the module ID cannot establish separate runs. The manual gives no cobas correction code. |
| §6, Tables 16 and 19 and §7 | Confirm Elecsys O.7 versus O.8 request time, the version that changes cobas query specimen types to S0, and alarm text encoding. |
| §4, Tables 4–5, §6, Tables 11–17, and §7 | Confirm analyzer acceptance of host replies, exact query deadlines, handling of LIS02 query errors, and Elecsys batch download. The documented structured real-time order layouts have synthetic replay coverage only. |

## Departures

The definition declares `astm_frame_limit` (247 bytes, HIM v2.3 §5 Table
6 and HIM v2.2 §D p. D-3) in every mode. The two cobas profiles also declare
`astm_packed_records_in_frame` (HIM v2.3 §5 p. 14 and HIM v2.2 §D.1
p. D-2). Both rules cover the inbound ASTM link, including result uploads
and test inquiries, and the manuals describe them for the model with no
firmware qualifier. A bad checksum still receives NAK.

## Evidence

Level: documented

Synthetic replays through the normal stack check Elecsys upload and
delivery, cobas packed uploads, held control readings in both QC modes,
held rerun readings, bad-checksum
rejection and retransmission, and query silence with orders disabled. The
two structured-query recordings replay exact replies and cancellation
with test-only order overrides. There are no hardware or vendor-simulator
recordings.

## Open questions

- Confirm the installed analyzer software and applicable manual, host-code
  and specimen settings, and alarm text encoding. The parser uses strict
  ASCII and holds uploads that contain non-ASCII alarm text.
- Collect de-identified conversations for barcode failures, barcode-free
  orders, both QC label settings, manual resends and reruns, and order
  exchanges. Confirm whether cobas provides any separate run evidence.
- Confirm whether published values already include dilution and whether the
  Elecsys completion time distinguishes successive runs on the installed unit.

## Sources

- Roche cobas e 411 Host Interface Manual v2.3 (March 2016), §§3–7.
- Roche cobas e 411 Host Interface Manual v2.2 (November 2013), §§B–F.
- CLSI LIS01-A2 §§3, 6 and LIS02-A2 §§5–12 for the Analyte baseline.
- [Background research](../../../docs/research/machines/cobas-e411.md) and
  [ASTM policy](../../../docs/protocols/astm/decisions.md).
