# VIDAS PC Literal

Evidence level: **documented**. The implementation was built from
[research notes](../../research/machines/vidas.md), whose sources were BCI Link
161150-486 revisions A/B and VIDAS PC User Manual F. Synthetic property tests
are not simulator evidence.

`analyte-vidas` owns tagged syntax; `analyte-framing` owns packet envelopes and
`analyte-dialog` owns one-transfer conversations. These layers perform no I/O or
clock reads. Only the VIDAS PC Literal family is supported, not ASTM, XML/FTP, mini
VIDAS or VIDAS 3 extensions. A work-list download can send multiple requests in one bounded session.

## Required installed settings

There are no configuration defaults. Supply every framing setting explicitly:

- Literal versus Alternate ACK boundary.
- Maximum RS chunk length (1–80) and payload length (1–1920). Documented ceilings
  are enforced; installed chunking remains an explicit choice.
- Checksum span (`include_stx`, normally false according to the notes), outgoing
  hex letter case and whether incoming case is flexible.
- Set every control CR/LF switch to off. The guide's optional endings have
  independent switches and different checksum boundaries (guide C pp. 3-6–3-7).
  Use `suffix = []` and `include_suffix = false` for installed links.
- Sample ID limit: exactly the installed 12 or 17 character policy. Printable
  ASCII is preserved, never trimmed, folded or truncated. Additional installed
  punctuation restrictions belong to the host's order policy.
- Explicit ACK, interbyte, whole-session and durable-commit deadlines.
  An idle upload listener has no transfer deadline. ENQ starts the transfer.
  A transfer timeout, collision, peer refusal, disconnect or unexpected input
  ends the conversation and retains the affected work for reconciliation.
  Analyte never retries or replays orders.

The checksum span/case, suffix treatment, chunking, timers and retry behavior
must be confirmed against installed settings even where the notes state a
vendor rule. There are no imported ASTM timing constants.

## Host contract and unresolved research

Journal **all** transport bytes before decoding, including rejected/oversize
input and ETX/EOT after Literal's commit boundary. Keep the protected journal,
driver version and effective configuration together. Decoder errors stop that
instance. Feed one byte at a time and consume each emitted packet immediately.
EOT completes one upload. The host starts a fresh dialog on the same link and
keeps feeding the remainder of the current read.

Check storage admission before replying to upload ENQ. Refuse with NAK when
the upload cannot be admitted (guide C pp. 3-1–3-4). This check is a snapshot.
`Store` is a request, and only a matching durable commit may produce `Stored`. A commit failure never
emits packet ACK. Normal Literal then waits for ETX and EOT; Alternate already
consumed ETX. For a bad checksum, retain the rejected packet at the same reply
point and send NAK (BCI Link LIS guide 161150-486 C pp. 3-1 to 3-4). The receiver
then waits for a fresh STX under the existing interbyte and whole-session
deadlines. The guide gives no numeric retry schedule. Preserve incomplete
durable receipts across disconnects and restarts. A timeout leaves peer receipt
uncertain. The host owns bounded shutdown and suffix validation of control
events. The dialog owns all timers,
reports its next absolute deadline and expires it before accepting new input.
Journaled byte activity refreshes only the byte-gap timer; the whole-session
and durable-commit deadlines remain independent of progress.

Unknown tags survive. Required fields, known-tag order, documented field length
limits and direction are checked. Analyte preserves the exact completion
text and also interprets unambiguous four-digit slash dates with colon
times at minute precision. `qn` is mapped to a model text value, `ql` to
a separate structured call,
`nc` to a source flag and `y3` to a separate original unit. This intentionally
avoids the notes' ql/qn contradiction, comma/dot differences, omitted units and
integer/ratio dilution ambiguity. No numeric conversion or dilution multiplication
occurs. Dates, operator, serial and instrument identifiers remain in the message.
No section/slot is invented. Sample ID alone is never a result identity.

Other UNVERIFIED research points remain outside this pure crate: software/BCI
version and licensing/activation, full cable pinout/genders/modem wiring, flow
control and COM settings, handheld-ID workflow, patient versus QC classification,
location extensions, ID reuse/repeats/components, enabled assay codes and language,
release/rejected-order workflows, installed assay revisions, and XML/FTP
availability/schema/paths/retention. Host configuration must provide confirmed
transport and assay mappings; this crate ships no assay catalog or guessed codes.
Missing identity/classification/mapping evidence requires parking under ADR 0003.
The interpretation of `valid` is never clinical acceptance. Unknown order codes
can be rejected by the PC after transport ACK; `Complete` promises transport only.

Synthetic automated checks do not establish interoperability with an installed
VIDAS PC. No hardware recording or official simulator qualifies this capability;
evidence remains documented and site validation is still required.


## Program receive integration

The host retains raw receipts and parks unresolved identities; see
[program receive behavior](../../../crates/analyte/README.md).

## Program work-list download

The runtime uses the shared reservation and recovery rules in
[program orders](../../../crates/analyte/ORDERS.md). Protocol limits follow below.

The host accepts at most 100 assays per app order (also subject to configured
bounds), one explicit 1-4 byte assay code per request. Patient IDs must match the
configured namespace and fit 17 printable ASCII bytes; sample IDs must fit the
installed 12- or 17-byte ceiling. Values retain case and leading zeros; missing
patient context, tests outside the machine's code system or over 4 bytes, and
over-long IDs are rejected before sending.
Literal has no specimen-type or physical-position tag. Supplied specimen type
is rejected as unmapped; it is never placed in origin `so` or structural `si`.
No name, demographics, position or dilution is invented. Framing, suffix,
checksum and deadline settings remain explicit as listed above. The analyzer
acknowledges each request packet. Those acknowledgments confirm link receipt.
Acceptance by the analyzer application still needs installed-link evidence.

Program/reference-receiver download tests are in
[`tests/orders/vidas.rs`](../../../crates/analyte/tests/orders/vidas.rs); the
[coverage table](../../../crates/analyte/ORDERS.md#vendor-end-to-end-coverage) maps each
required case to its test. These synthetic conversations leave evidence at
**documented**. Raw transport and order evidence stay in protected storage;
ordinary logs contain no patient data.

Synthetic TCP tests in `crates/analyte/tests/chunk_receive/custody.rs` exercise custody,
parking, operator visibility, zero reference-receiver result deliveries and storage
failure. They do not raise the documented evidence level. The VIDAS receive
path does not supply a resolved result identity for a delivery test; POCT has a
separate configured identity path and delivery coverage.

Conversation state and deadline policy live in `analyte-dialog`, in `src/vidas.rs`.
Conversation tests live in `crates/steps/dialog/tests/vidas.rs`.

Checksum envelopes live in `crates/steps/framing/src/vidas.rs`.

## Protocol notes

[Decisions](decisions.md) · [Checklist](checklist.md) · [Versions](versions.md)
