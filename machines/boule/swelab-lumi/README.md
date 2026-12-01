# Boule Swelab Lumi

## Machine

The distributor's BM500 LIS protocol names the Swelab Lumi and Medonic M51.
This definition applies to the **Swelab Lumi**. Confirm the nameplate and the
software shown on the lab's analyzer against the manual before use.

## Connection

Connect the Lumi's LAN port to the lab network. The Lumi opens and maintains
a TCP connection to Analyte. Match the listen address and port to the Lumi's
LIS destination. The Lumi user manual gives 5600 as the default destination
port. The BM500 manual describes HL7 2.3.1 with MLLP, CR-ended segments and
UTF-8 (§§1.2–1.4).

## Settings on the machine

- In Setup → Communication, check the analyzer's network settings and LIS
  destination. Enable automatic result upload and ACK synchronization for
  verification. Check the installed ACK wait; the user manual gives 10 s
  as the default.
- Disable bidirectional lookup and graph transmission for this setup.
  Confirm results using the lab's real Sample ID workflow. Report source is
  unknown because the wire field does not establish whether the ID was
  entered, scanned or assigned by the analyzer.
- Record the nameplate, software version, and manual coverage. Record
  automated CBC/CBC+DIFF results, a QC result, a resend, a rerun and a
  flagged report. If the lab uses Predilute mode, capture that separately.

## Supported workflows

Setup offers normal and Record only connections. An existing Record only
entry with the old `record.toml` path can load the replacement definition
when the old file is absent.

In normal mode Analyte stores completed MLLP messages and reads scalar
counting results. The sample ID comes from OBR-3. The test code and system,
value, unit, range and flags stay as sent. On QC uploads OBR-3 is a file ID,
and Analyte keeps QC measurements out of patient delivery. Record only
retains the conversation and acknowledges results without interpreting or
delivering them. The de-identified download replaces BM500 age and remark
values and refuses exports with embedded images.

A patient report needs an explicit final report and final measurements
before delivery. The manual's result example omits the report status, so
that shape stays in Needs review. Separate alarm entries and image
attachments also keep the report in review. Age, known instrument modes,
and histogram bounds stay in the original message as supporting data.
Prediluted results need evidence of whether the machine applied the factor.
The manual supplies no stable run identity. Repeated sample/test pairs can
be held for confirmation.

The manual describes sample lookup using ORM^O01 and ORR^O02 (§3.3.3).
Lookup replies and worklist transmission are outside this result receiver.

## Departures

`hl7_bm500_result_envelope` applies the BM500 HL7 2.3.1 result exchange
to this definition. It accepts the `UNICODE` UTF-8 label and bounds message
IDs at 32 bytes, as exercised by the manual's complete examples. It
recognizes the exact QC processing marker `Q` and carries it into the
ACK^R01. The receipt is stored before the positive reply. MSA-2 echoes the
incoming MSH-10 per the textual rule in §§3.2.2 and 3.3.1. The manual's
illustrative ACK shows a different ID.

## Evidence

Level: documented

Original synthetic replays exercise a report with explicit final status,
a repeat, an upload with missing report status, a standalone alarm, and
QC with a 32-byte control ID. The QC exchange also runs through Record only.
No installed analyzer or official simulator has verified this definition.

## Open questions

- Confirm the installed version and the ACK accepted for both patient and
  QC uploads. Verify retry/reconnect behavior and message IDs on resend.
- Capture actual report completion, stable measurement identity, flags,
  graph settings, and the sample ID across the lab's entry modes. Confirm
  what the analyzer sends for predilution before delivering those values.
- Obtain complete successful, not-found and error lookup traces before
  enabling lookup replies. The appendix and examples disagree on some
  metadata codes and the lookup section mixes the MSA status and ID fields.

## Sources

- Distributor-supplied *Description of LIS Communication Protocol for BM500
  Analyzers* (PDF dated 2019-05-10), §§1.1–1.4, 3.1–3.3 and Appendix II.
- Boule Lumi User Manual 1504529, §2.6.5 and Table 5-5, for site controls.
- [Earlier research](../../../docs/research/machines/swelab.md) and the
  [shared HL7 protocol](../../../docs/protocols/hl7/README.md).
