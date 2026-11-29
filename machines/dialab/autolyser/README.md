# Dialab Autolyser

## Machine

The first lab reports REF 20010D and January 2020 from the installed unit's
label, and operation from its own PC without a sample barcode reader. Confirm
the installed hardware on site. The lab must verify that the patient code on
the analyzer identifies the tube in its lab app and that the operator loads
the correct cup.

This is a full [machine definition](machine.toml) written from the Operator's
Manual Rev18 under the 2026-11-26 amendment to ADR 0034. An eligible first
result from software 21.18 or 21.18M can reach the lab app when the lab
confirms patient-only use. Reports from an unchecked version, results
without that confirmation, controls and repeat results stay in Needs review.
The definition's evidence remains `documented` pending an installed-analyzer run.

## Connection

Use RS-232 from the analyzer's PC. Follow the crossed 9-pin
pinout in Rev18 §23.4 p.179, including the handshake lines. Pins 1 and 9
are unconnected. Verify the host port and cable on site. The
definition suggests no COM port, baud, data bits, parity, stop bits or flow
control. Check COM, baud and handshake on the analyzer's Serial screen
(Rev18 p.119). Confirm data bits, parity and stop bits separately before
entering the cable settings in Setup (ADR 0031). The serial utility settings
in §23.6 apply to the utilities. Figure 15-7 shows a TCP/IP option with no
host interface details. Setup offers serial.

## Settings on the machine

In Utility > Setup Analyzer > Serial, confirm **Present**, the **internal**
protocol and transmission of **`<NC>`** results. Use only the internal
protocol. Analyte cannot reliably identify a variable protocol script from
its bytes (Rev18 §23.5).

Decide whether staff release reports through Utility / RS232 ("Accept
result to be sent") or whether "All results must be sent automatically" is
on. Release makes results eligible for polling; Analyte cannot tell an
unreleased queue from an empty one. Turn on "Send the results with <NC>
instead of the value" so non-calculable results reach the host. With that
option off, the analyzer deletes NC results from the outgoing queue (Rev18
p.119 and §23.2 p.177).

### Setup questions

Setup step 2 requires the lab's answers. There are no suggested answers.

| Setup question | Values | Where staff find the answer |
| --- | --- | --- |
| Software version (`software_version`) | 21.18 (`v21-18`), 21.18M (`v21-18m`), Other version (`other`, holds reports for review) | Autolyser PC main screen (Rev18 title page and Figure 21-1, p.160). |
| Confirm serial Present, Internal protocol and `<NC>` transmission, then record how reports are sent (`serial_reports`, normal and record only) | Controls off or on, each with manual or automatic release | Utility > Setup Analyzer > Serial has the controls and automatic release switches. For manual release, use Utility > RS232 after each run or group of runs (Rev18 p.119 and §23.2). |
| Seconds between polls (`autolyser_poll_seconds`) | whole seconds, 1–300 | Analyte policy. The delay follows the completed exchange. Rev18 §23.2 gives no interval. |
| Record-only seconds between polls (`recording.poll_seconds`) | whole seconds, 1–3600 | Analyte policy. Record only asks for the next report. |
| Last report after a complete invalid reply on an open connection (`recovery`) | `ask-last`, `stop` | Analyte policy. Rev18 §23.2 offers `L` and sets no retry rule. |
| `patient_work` | `yes`: yes, patient work only. `no-or-not-sure`: no or not sure. | Confirm with the lab that test, training and demonstration runs never use this connection (Rev18 §23.2; [ADR 0040](../../../docs/adr/0040-lab-confirmed-patient-work-connections.md)). |
| Repeated results | Always ask me | Rev18 §23.2 has no stable run field. |
| Serial cable (`[serial]`) | the five standard settings | Autolyser PC: Utility > Setup Analyzer > Serial has Baud-Rate and Hand-Shake (Rev18 p.119). Confirm data bits, parity and stop bits with Dialab. |

For an existing site configuration, replace the previous `controls` answer
with `serial_reports` after checking the release workflow, and select the
installed software version. Answer the patient-work question explicitly.
For an existing record-only site using `[recording].controls`, rerun Setup
to record the confirmed layout and release workflow in `[recording].serial_reports`.

Rev18 covers both named versions. The `M` suffix marks the open-parameters
build (Rev18 §7.3 p.38). The internal protocol has no software version
field. Setup shows a persistent warning for the unchecked choice. The
bridge retains those reports for review with an unchecked-version reason. The
revision history mentions external PC communication changes in 21.9 and
does not establish compatibility with older versions.

### Record-only checklist

| Confirm or capture | Manual |
| --- | --- |
| Serial Present, Internal protocol, `<NC>` transmission and how finished results are released. | Operators Manual Rev18 p. 119 and §23.2 |
| Reports with Send also the controls enabled and disabled. Match the Record only controls answer to the analyzer before each run. | Operators Manual Rev18 p. 119 and §23.2 |
| A sample with external dilution if the lab uses it. | Operators Manual Rev18 pp. 62 and 167 |

Open evidence: the installed reports in both controls modes and what a
report preserves about external dilution.

## Supported workflows

**Repeats.** The exact sample code and analysis code form the key for
ordinary reports (Rev18 §23.2). Later receipts for the same key wait for
staff to compare. If the lab confirms patient-only use, an eligible first
result can reach the lab app. Otherwise it waits for review because the
internal report has no processing mode. A blank sample code still holds, as does a report with
the analyzer's empty-code marker.

**Result polling.** The host sends STX, waits for ACK, then sends `R` and
EOT. The analyzer replies with a report ending in EOT, or a single NAK for
an empty queue. Analyte stores the reply before it reads it. There is no
receipt ACK from the host. Before each `R` Analyte stores a poll guard. A
restart with an unresolved guard needs an operator to reconcile it before
polling resumes.

With `recovery = "ask-last"`, a complete reply that fails checksum or
layout validation triggers `L` at the next poll on the open connection.
`R` stays blocked until a valid `L` reply arrives or staff reconcile the
guard. An empty or invalid `L` reply leaves the guard unresolved and
`ask-last` can issue repeated `L` polls at the selected interval.
A timeout, disconnect or incomplete reply that closes the connection
requires reconciliation, as
does `recovery = "stop"` after a damaged reply. Analyte never asks for the
archive (`A`) and offers no manual `L` or `A` operation (Rev18 §23.2).

**Internal report layout (Rev18 §§23.2–23.3, pp.177–179).** Widths are
in ASCII bytes. The basic header is patient code (15), list (1, `T`
routine or `R` STAT), sample medium (1, `S` serum or `U` urine), and
decimal result count (3). With controls enabled, insert the following
before the result count: control indicator (1, `Y` or `N`), known/unknown
(1, `K` or `U`), level (3) and lot (20). An ordinary sample in that
layout carries `N`, `K`, `001` and twenty spaces. Each result is an
exact four-byte analysis code and a seven-byte value.

The implementation uses one three-digit decimal checksum after the last
pair and before EOT. It sums the payload's ASCII byte values modulo 256,
excluding the handshake, checksum and EOT. This span follows the consistent
examples and needs field verification. A report with `n` observations is
`24 + 11n` bytes, or `49 + 11n` with controls. The three-digit count
implies an envelope ceiling of 11,038 bytes, with controls, checksum and
EOT included, which is the definition's frame limit.

At the 9,600 baud used by the manual's utilities (§23.6), assuming 8N1
(10 bits per byte), the full envelope takes about 11.5 s on the wire.
In both connection modes Analyte computes the 11,038-byte wire time using
the selected baud, start bit, data bits, parity and stop bits, then adds
5 s for turnaround and pauses. The 9,600 baud 8N1 example gets 16.498 s.
Setup refuses a serial combination that needs more than 20 s. Separate
5 s bounds apply to acknowledgment, silence before or between response
bytes, and storage. Rev18 gives no exchange deadlines. Qualify Analyte's
bounds with the installed baud, framing and flow control and the largest
observed report before use.

**Mapping.**

- The 15-byte patient code becomes the sample ID exactly as sent: case,
  leading zeros and trailing padding are kept. A blank code, the analyzer's
  `{0}` empty-code marker, or a control report leaves the sample absent.
- Analysis codes are the machine's own four bytes, padding included, in the
  code system `dialab-autolyser` (ADR 0029). The lab app owns the test
  names; the definition ships no test list.
- Values stay as written, including comparators and NC text. The report
  carries no units. An entered external dilution factor can already be
  reflected in the value (§22.4 p.167). The internal report provides neither
  the factor nor whether it was applied, so dilution remains unknown.
- Each result keeps the list (`T`/`R`) and the sample medium (`S`/`U`). A
  control report also keeps known/unknown, the exact level and the lot.
  Control levels outside `001`–`003` are held with the original bytes
  and a reason (§§22.3–22.4, §23.2). In ordinary reports the control
  placeholders stay only in the raw receipt.
- The original response is kept with the driver and definition version
  that read it.

**Work lists (Rev18 §23.1, pp.175–176).** Off. The definition sets
`download = false` and has no `[orders]`. The protocol and mapping code
can map Routine to `T` and STAT to `R`, accept 1–99 tests, and refuse the
lab app's separate Urgent priority. Analyte requires an explicit cup and
refuses `00`, even though Rev18 permits analyzer-assigned placement.
Analyte admits explicit cups 01–62, the shared Routine and STAT tray range
(Rev18 p.120). `Y` confirms insertion and must name the requested cup.
A different cup leaves the order uncertain with both positions for staff
to reconcile. `N` records rejection with its error detail. Analyte keeps the
original reply bytes. A lost or unrecognized reply stays uncertain. Before
enabling work lists, confirm the lab app's patient namespace, clone policy,
and installed list-specific positions and extra-list workflow.

## Departures

No typed departures are declared (`deviations = []`).

### Gaps closed by this definition

| Rev18 source | Was | Now |
| --- | --- | --- |
| Title page, Figure 21-1, p.119, §§23.1–23.2 | Setup lacked the software version and report release confirmations. | Setup records the version and release workflow and asks staff to confirm Internal serial and `<NC>` transmission. It also asks the poll interval, controls setting and recovery policy. |
| Rev18 title page, §23 introduction p.175, §23.2 | Reports were stored without being decoded. | For 21.18 and 21.18M, Analyte maps the patient code, analysis codes, values, list, medium and QC details. The interpretation attributes production mode to the lab's confirmation when it applies. Controls and unchecked-version reports stay in review. |
| §§22.3–22.4, §23.2 | The decoder accepted any three-digit QC level. | Levels outside `001`–`003` park the report with a specific reason. |
| §§23.2–23.3 | The normal dialog's `L` recovery could not be enabled from a shipped model. | `ask-last` requests `L` after a complete invalid reply on the same connection. `stop` requires operator reconciliation. |
| p.119, §§23.2–23.3 | Record only omitted the analyzer confirmations, and the response deadline could expire before the full envelope arrived. | Both Setup modes ask the same serial report question and size the response budget from the cable settings. |
| p.120, §23.1 | Work-list replies did not record acceptance or refusal explicitly, and cups could exceed the tray range. | The host records confirmed outcomes, retains the reply and checks the cup against the configured request. |

### Gaps still open

| Rev18 source | Gap and consequence | Layer |
| --- | --- | --- |
| §§22.6, 23.2 pp.177–178 and §23.5 p.183 | The analyzer can recalculate or rerun results, but the internal report and the documented variable fields have no stable run or revision ID. The fixed-width sample code and analysis code support repeat review. The internal format has no field for production mode. The lab's confirmation governs eligible first results (ADRs 0035 and 0040). | Mapping / result custody |
| p.119, §23.2 | Release and NC sending are analyzer settings. The bridge cannot inspect or set them on the wire or tell an unreleased queue from an empty one. Suppressed NC never reaches the bridge. | Analyzer / operations |
| §22.4 p.167, chapter 23 introduction p.175, §23.2 | The manual describes short patient codes and an empty-code marker without resolving their framing against the 15-byte field. Analyte recognizes a padded `{0}` and parks a width mismatch. Staff must verify tube association because cloned samples can share a patient code. | Syntax / identity |
| §23.2 pp.177–178 | Parsing follows the stated field widths because the printed controls example disagrees with the widths and checksum. Both report modes still need qualification on the installed analyzer. | Syntax / mapping |
| §§23.2–23.3 pp.177–179 | The manual gives no retry policy, timing or cursor persistence for `L`. Manual `L` and archive `A` would need explicit, audited operations that preserve the poll guard. | Dialog / operator controls |
| §23.5 pp.180–187 | The variable protocol is unsupported. Scripts can change widths, field order, delimiters, repeated fields, checksums and list codes. A script can mimic the internal layout, so Setup relies on staff confirming the analyzer's selected protocol. | Framing / syntax / mapping |
| pp.119–120, §23.2 | Confirm on the installed PC the cable and release settings already asked by Setup, and choose the site poll cadence. Normal Setup also asks the software version and recovery policy. Verify the REF, label date, scanner fitment and host connector on site. | Setup / installed machine |
| §22.4, §23.1 | Establish how staff match tube, patient code and cup during cloning and autobatch. Before enabling work lists, confirm the patient namespace, clone policy, list-specific positions and extra-list workflow. Setup does not ask for those decisions. | Site workflow |
| §§23.2–23.3 | Capture de-identified patient reports in both layouts, known and unknown QC, `<NC>`, short and empty patient codes and the largest practical report. Measure widths, checksums, turnaround and stalls. Compare `L` after corruption, disconnect and restart, and observe repeated or empty replies. | Installed machine |
| pp.119–120, §§23.2, 23.6, software revision history | Ask Dialab for the controls example erratum, the allowed vessel at position 62, the application's supported serial settings and timing, the Ethernet role, port and framing, and version-matched documentation outside 21.18 and 21.18M. | Vendor |

The [protocol decisions](../../../docs/protocols/autolyser/decisions.md)
explain the checksum boundaries, the controls layout and the recovery rules.

## Evidence

Level: documented

The [synthetic recordings](recordings/) replay through this definition with
the answers in [replay.toml](replay.toml). The ordinary report with controls
enabled delivers for both Rev18 versions and stays in review for `other`.
They cover a split next report, an empty poll, a control report with synthetic
NC padding, an out-of-range control level, a patient report with the controls
layout enabled, and a corrupt reply followed by last-report recovery.
Timing, split reads, comparator values and NC padding are synthetic.
The work-list recording replays against
the order-enabled synthetic Autolyser example, because this definition keeps
work lists off. There has been no analyzer or official simulator run.
Shared recordings from an installed analyzer can raise the level to `proven`.

## Open questions

- Confirm with the lab whether this connection carries only patient work. Test,
  training or demonstration results sent over a confirmed connection can reach
  the lab app as patient results.
- Confirm the exact software version and whether it is the `M` build.
  Obtain version-matched documentation for any unchecked version before
  qualifying its reports. Verify the installed unit's label and barcode
  reader fitment.
  Confirm the internal protocol, every serial setting, and which PC
  connector is the host port.
- Confirm the controls setting, release workflow, NC transmission and
  polling interval. Measure response timing under installed serial settings
  and qualify the bounds with the largest observed report.
- Confirm patient-code entry, case/padding, and who checks the patient
  code against the tube and cup. Capture the empty-code marker and any short
  code after trimming. For future work lists, confirm the lab app's patient
  namespace, clone policy, valid tray positions and extra-list use.
- Capture de-identified internal exchanges for release, an empty queue,
  both report layouts, known and unknown QC and NC. Check `L` across empty
  replies and restart. Ask Dialab for the controls example erratum, the
  valid vessel at cup 62, application serial limits, and any available
  run/revision identity. Obtain the host interface specification before
  qualifying TCP/IP or additional software versions.

## Sources

- Autolyser / Autolyser ISE Operator's Manual Rev18, software 21.18/21.18M.
  See the title and revision history pp.2–3, §7.3 p.38, Serial setup p.119,
  Figure 21-1 p.160, §§22.3–22.6 and chapter 23 pp.175–188.
- Autolyser Service Manual Rev01, software 14. Older background for the
  PC and host interface. Rev18 supplies the internal wire details here.
- [Machine research](../../../docs/research/machines/autolyser.md) and
  [protocol notes](../../../docs/protocols/autolyser/README.md).
