# Orders in the program

Evidence level: **documented**. Tests use synthetic TCP peers and the repository's
reference app receiver. No real analyzer has qualified this implementation.

## Enable a machine explicitly

Append an optional `[orders]` section to the machine definition. The synthetic
[orders section](../core/config/examples/orders.toml) shows every required table.
It is separate from incoming result mappings. Without this section the host
answers no order queries and sends no work lists. `send_ahead` is explicit;
the presence of `query` enables queries and requires both a deadline and an
untrusted-cache policy.

Order tests arrive in the machine's own codes ([ADR 0029](../../docs/adr/0029-lab-app-owns-test-names.md)):
a test is sent only when its namespace is exactly the machine's `test_system`,
and its code goes out as written in the `[orders.astm] test` component
(`test_components` keeps empty components after it). A test in another code
system is rejected with an app event before reservation; nothing is
translated. Specimen types follow the same rule
([ADR 0030](../../docs/adr/0030-lab-app-owns-specimen-codes.md)): sent only
in the machine's `[orders] specimen_system`, as written; another system is
rejected as `foreign-specimen-type`. Priorities still require explicit
translations of the contract's three values.
Specimen IDs retain their spelling. A required position missing from the app
order causes rejection; neither the sample ID nor a made-up slot substitutes
for it. Contract v1 position and specimen type are forwarded only to explicit
outbound destinations.

The first outbound repertoire uses standard ASTM delimiters and ASCII without
reserved delimiter characters in data. Unrepresentable input is rejected,
never trimmed or changed. ASTM field destinations are restricted to their
standard O-record roles; optional instrument ID/position uses O field 4.

## Query scope

The supported LIS02 §11 subset requests orders with information status `O`,
an explicit specimen ID in the second starting-ID component, optional repeated
specimen IDs, and an empty or `ALL` test selector. Ranges, patient/vendor IDs,
historical/date filters and other request types follow the error/no-answer
policy. Status `A` cancels the pending lookup. One query is outstanding per
connection; a new transfer supersedes its pending answer.

The query deadline starts at the transfer's ENQ, before storage admission and
frame journaling. Answers use only a complete cache younger than the destination
`freshness_seconds` setting (default 30), shared with the app poller. Trusted empty answers use
no-information termination. Untrusted or late lookups produce query error or
silence according to the explicit policy. Mapping failures never produce a
partial order answer; the rejected order also gets a protected lifecycle event.

## Send-ahead and recovery

The host maps an order, then atomically reserves the current version in the
store immediately before starting its ASTM sender. The transaction rechecks
cache trust, version, withdrawal, expiry, requested state and analyzer targets.
It writes the internal `Sending` state and append-only history, with no app event.
Mapping rejections write `Rejected`, history and an event without claiming a
send occurred. App events use the existing immutable delivery outbox.

A reservation prevents another automatic send for that app order and machine,
including after a version change or restart. A link timeout, interrupted transfer
or disconnect before transfer confirmation becomes `Uncertain`. ASTM, VIDAS
and Autolyser send-ahead and ASTM query replies track each order key under a
connection owner before requesting its reservation. If the request times out,
disconnect cleanup settles any reservation that committed as `Uncertain`,
even if the host never received the store reply. Cleanup sends no commands.
On restart, remaining `Sending` and admitted `CancelRequested` entries become `Uncertain`
with an app event; confirmed `Sent` entries remain `Sent`.

LIS01 frame acknowledgments establish transfer completion, not application
acceptance of a work order. Successful transfers advance from `Sending` to `Sent` with one app event; they do not
invent an `Accepted` event. The lifecycle transition API supports explicit
machine acceptance/rejection evidence and operator reconciliation.

Orders with an explicit per-test dilution are rejected before transmission on
generic ASTM, Autolyser, HL7 order send and display replies, and LAW work orders.
The rejection event includes `unsupported-dilution`. VIDAS and structured ASTM
encode requested dilutions supported by their configured format. Cancellation
does not request a dilution.

## Operator commands

```text
analyte --config analyte.toml --actor operator-name orders list
analyte --config analyte.toml --actor operator-name orders list --after 100 --machine analyzer-id
analyte --config analyte.toml --actor operator-name orders reconcile 101 --as accepted --reason "Verified in the machine work list"
```

Reconciliation accepts `accepted`, `rejected` or `cancelled` for an uncertain
entry. `cancelled` means cancellation was confirmed, not merely requested.
The local ID comes from `orders list`. Listing is bounded and audited;
reconciliation commits its state, history, operator audit and app event in one
transaction. Neither command sends or retries machine work.

## Deferred

Additional machine-specific order profiles and live qualification are deferred.
Live-machine validation, vendor-specific acceptance evidence and wider ASTM
query selectors are not claimed by these synthetic tests.

## Allowed lifecycle transitions

| From | Allowed next states |
| --- | --- |
| Requested | Sending, CancelRequested, Rejected |
| Sending (internal only) | Sent, Accepted, Rejected, Uncertain |
| Sent | Accepted, Rejected, CancelRequested, Uncertain |
| Accepted | Done, Rejected, CancelRequested, Uncertain |
| CancelRequested | CancelConfirmed, Done, Rejected, Uncertain |
| Uncertain | Accepted, Done, Rejected, CancelRequested, CancelConfirmed |
| Done, Rejected, CancelConfirmed | None |

Correlated HL7/LAW application replies may move a reserved Sending exchange
directly to Accepted or Rejected. Explicit cancellation refusal restores only
the retained per-item `cancel_from` state (Sent or Accepted). Orders and items
use the same model transition function, including operator reconciliation;
a terminal item cannot be overwritten by reconciling its uncertain aggregate.
All other transitions, including every attempt to return to Sending, are refused.
Contract conversion explicitly rejects Sending; only real transfer outcomes become
app events. The same reservation and completion rules apply to query answers.


## Durable command items

Every new machine-order reservation retains items atomically in schema v6.
ASTM and vendor records cover all tests in one item; HL7 send-ahead reserves
one item per test. Store-owned placer identities are `<machine-order-id>-<index>`;
the HL7 configuration must supply their namespace. App order IDs belong in
ORC-4, independently of these identities. Neither identity may be truncated.

Application evidence is recorded per item. All Accepted, all Rejected, all Sent
or all CancelConfirmed produce that aggregate state; mixed or missing answers
produce Uncertain with per-item reasons. Cancellation covers all items. Explicit
refusal restores the preceding order state with a CancelRefused event/history;
missing evidence remains Uncertain. Orders list shows item identities, test
coverage and reasons. Reconciliation stays per order, audited, and never resends.

The store API, legacy HL7 queries, and ORM/OML send-ahead and cancellation are
implemented at documented evidence level.

## VIDAS Literal work lists

Evidence remains **documented** (BCI Guide C pp. 3-2 to 3-4 and 4-4 to 4-6,
VIDAS PC Manual F pp. 10-7 to 10-9).
Enable both `[vidas] download = true` and `[orders] send_ahead = true`, with
`patient_namespace` naming the accepted patient assigning system. A definition
can instead specify `orders.vidas_patient_namespace_from_site = true`; Setup
collects `vidas_patient_namespace` for the lab, and the selected orders-off
workflow needs no value. Order tests
use the machine's `codes.test_system`; each code must be 1-4 printable bytes
without a pipe, or the order is rejected. Omit `[orders.astm]`. The priority table admits only
explicitly listed app priorities; Literal has no priority tag to transmit.

The shared candidate/mapping/reservation path maps every assay before reserving
one app order as Sending. VIDAS transmits one packet per assay in one
bounded ENQ/EOT session with a separate ACK for each packet. Completion produces one Sent
event (`VIDAS-transfer-confirmed`), never Accepted. A failed assay stops the
entire reserved order as Uncertain, including any already transferred assays;
it is never automatically retried. Restart recovery uses the shared Sending
recovery path; Sent stays Sent.

Missing patient, mismatched patient namespace, and patient/sample IDs exceeding
17 bytes or the installed sample limit respectively are rejected before any
transmission. IDs are copied exactly. Literal has no specimen-type tag: every
supplied specimen type is rejected as `unsupported-specimen-type`, rather than
being silently lost or placed in `so` (origin) or `si` (empty structural marker).
The app can supply `patient.name`, `patient.birth_date` (ISO calendar date),
`patient.sex_code` (the installed analyzer language), and `sample_origin`.
Configure the matching fields in the PC link. Configure
`vidas.dilution_required_assays` with the installed assay codes that require
dilution. Those assays require an explicit `tests[].dilution_ratio` from
1 to 999. A supplied dilution for any other assay is refused because the
PC can ignore the value. The lab app owns installed main and sub-assay codes.
Without a trusted order cache, Analyte starts no download.

Uncertain transfer codes distinguish acknowledgment/interbyte/session deadlines,
disconnection, shutdown cancellation, write/input failures, framing/suffix
failures and refusal/unexpected input. Raw incoming bytes are still journaled
before the dialog receives them. Patient identifiers occur only in protected
order evidence and wire data, not ordinary logs.

`tests/orders/vidas.rs` drives the program with a temporary store and the
reference receiver: multi-assay completion, timeout, mid-send disconnect,
restart during Sending, Sent surviving restart, no replay, a test in another
code system, a supplied specimen type, wrong/missing patient context, over-long IDs and cancellation
before sending. Autolyser insertion follows the same shared lifecycle below.


## Autolyser internal work lists

Evidence remains **documented** (Rev18 chapter 23, pages 175-179; synthetic
local peers, no hardware qualification). The host initiates R polling and
work-list insertion through the existing vendor dialog. A completed, stored
poll response opens the next idle interval for an insertion. An unanswered
initial poll never reserves an app order. Poll-custody guards remain separate
from order reservations: uncertain R cursor movement still blocks a new R
connection until reconciled; insertion recovery never advances that cursor.

Enable `[autolyser] download = true` and `[orders] send_ahead = true`, with
required `patient_namespace` and explicit `clone = true` or `false`. Order
tests use the machine's `codes.test_system`; each code must be exactly four
printable bytes as the lab app wrote it, padding included, or the order is
rejected; Analyte never pads or trims it.
Priority mappings explicitly select `T` (routine list) or `R` (STAT list).
A separate urgent list has no internal code and is refused. ADR 0032 choices
can select both download modes, controls and recovery, and the definition can
require the lab's poll interval. An unavailable order cache suppresses
insertion and leaves result polling active.
Declare the machine's specimen code system, for example:

```toml
specimen_system = "synthetic"
```

The lab app then sends the medium as `S` or `U` in that system; only these
two are supported by this internal format. A missing specimen type, another
system (`foreign-specimen-type`) or another code
(`unrepresentable-specimen-type`) is rejected, never defaulted. Patient values
must match the configured namespace, use printable ASCII and fit fifteen bytes;
the documented fixed-width space padding is applied without truncation. The
original ID is retained in protected order evidence. This format has one
patient-code field and no separate sample-ID field; the bridge never substitutes
the app sample ID for a missing patient. Incoming results still have unresolved
specimen/run identity, as before.

An order must supply its cup slot, numeric 1-99. The analyzer can autoassign
with `00`, but physical placement on this model has no barcode reader to
verify it. The shared position type retains kind, carrier
and exact slot in protected order evidence; only the addressed slot is encoded
by this protocol. ASTM uses the same position type, with independent explicit destinations.

Every mapping is complete before `reserve_send` commits Sending, with no app
event. The host sends STX, waits for ACK and then sends the fixed-width work
list plus checksum and EOT. Only a complete, durably stored `Y` plus position
reply becomes Sent, with one event retaining the exact binary position in its
source code. It never becomes Accepted automatically. A partial reply, deadline,
disconnect, bad ACK, negative reply or unknown reply becomes Uncertain with a
specific code and closes the insertion connection for reconciliation. Park
finalizes the active order in the same run; pending store/interpretation effects
are consumed before Close. Restart recovers only Sending and never replays.

`tests/orders/autolyser.rs` exercises both clone settings on the wire, confirmed
and partial replies, same-round Park, timeout, disconnect, restart, no replay,
foreign codes, foreign or unsupported medium, missing/invalid cup slot, wrong/missing patient context,
over-long patient ID and cancellation before insertion. VIDAS also has an
explicit mid-send Park test asserting Uncertain and one app event before any
restart. Both suites use the program, temporary storage and reference receiver.


## ASTM optional order context (LIS02 section 8)

Send-ahead and query replies use the same outbound mapper. `[orders.astm]`
may name `position` in O field 4 (instrument specimen ID, section 8.4.4), with
an explicit component, and `specimen_type` in O field 16 component 1 (specimen
descriptor/type, section 8.4.16.1). The position slot keeps its exact spelling,
including leading zeros. Kind and carrier remain protected order evidence;
this selector sends only the slot, never substitutes a sample ID or another
position component.

A specimen destination goes together with `[orders] specimen_system`, the
machine's own specimen code system (ADR 0030); the order's code goes out as
written. The destination cannot point to specimen source (component 2), a user
field or another record.

No destination means no wire value: supplied specimen context does not
trigger a guessed code or an extra destination. A configured destination requires
its app context; missing position/specimen type is rejected specifically. With
a specimen destination, a specimen type in another system produces
`foreign-specimen-type`, and a code with a delimiter the ASTM text-repertoire
refusal, both before reservation. A query mapping failure returns
only the configured query-error reply, never a partial order or no-orders answer;
the rejected order gets its app event through the shared lifecycle outbox.

For example, append these selectors inside an existing `[orders.astm]` table:

```toml
position = {group="order",record="O",field=4,component=2,repetition=1}
specimen_type = {group="order",record="O",field=16,component=1,repetition=1}
```

Declare the specimen code system inside `[orders]`, separately from those
selectors:

```toml
specimen_system = "synthetic"
```

LIS02 section 8 tests in the mapper and `tests/orders/cases.rs` assert exact
O-record and complete H/P/O/L payload bytes for both send-ahead and query
answers, including configured context, absent destinations, foreign,
unrepresentable and missing specimen context. Existing minimal O records stay byte-for-byte unchanged when
these destinations are absent. Evidence remains documented, not machine-proven.


## Vendor end-to-end coverage

The required vendor regression matrix is covered below. These tests run the
program, a temporary protected store and the reference receiver. Shared assertions check
exact wire data, no app event for `Sending`, and one delivered event with the
specific final state/code. Startup validation rejects absent namespace settings;
missing or mismatched patient context is rejected at the order boundary.

| Required case | VIDAS | Autolyser |
| --- | --- | --- |
| Normal send; Sent survives restart | [all_assays_confirm_once_and_survive_restart](tests/orders/vidas.rs) | [confirmed_insertion_sends_clone_and_survives_restart](tests/orders/autolyser.rs) |
| Timeout | [ack_timeout_is_uncertain_never_resent](tests/orders/vidas.rs) | [unanswered_insertion_is_uncertain](tests/orders/autolyser.rs); [partial_reply_is_parked_and_uncertain](tests/orders/autolyser.rs) |
| Disconnect mid-send | [disconnect_mid_send_is_uncertain](tests/orders/vidas.rs) | [disconnect_mid_send_keeps_partial_reply](tests/orders/autolyser.rs) |
| Restart during Sending; no replay | [restart_during_send_never_replays](tests/orders/vidas.rs) | [restart_recovers_only_sending_never_replays](tests/orders/autolyser.rs) |
| Test in another code system | [foreign_test_is_rejected_before_send](tests/orders/vidas.rs) | [foreign_test_rejects_whole_order](tests/orders/autolyser.rs) |
| Code the format cannot carry | Mapper test `vidas_assay_codes_are_checked_when_ordered` | [short_analysis_code_rejects_whole_order](tests/orders/autolyser.rs) |
| Specimen type not carried (VIDAS) or in another system (Autolyser) | [specimen_type_is_rejected](tests/orders/vidas.rs) | [foreign_specimen_type_rejects_before_insertion](tests/orders/autolyser.rs) |
| Specimen code the format cannot carry | Not applicable: Literal has no specimen tag | [medium_other_than_s_or_u_rejects_before_insertion](tests/orders/autolyser.rs) |
| Missing required position | Not applicable: Literal has no position field | [missing_cup_position_never_becomes_zero](tests/orders/autolyser.rs) |
| Wrong patient namespace | [wrong_patient_namespace_is_rejected](tests/orders/vidas.rs) | [wrong_patient_namespace_rejects_before_insertion](tests/orders/autolyser.rs) |
| Missing namespace configuration | [missing_patient_namespace_prevents_startup](tests/orders/vidas.rs) | [missing_patient_namespace_blocks_startup](tests/orders/autolyser.rs) |
| Missing patient | [missing_patient_is_rejected_before_send](tests/orders/vidas.rs) | [missing_patient_never_uses_sample_id](tests/orders/autolyser.rs) |
| Over-long ID | [overlong_sample_id_is_rejected_not_truncated](tests/orders/vidas.rs); [overlong_patient_id_is_rejected_not_truncated](tests/orders/vidas.rs) | [overlong_patient_id_is_never_truncated](tests/orders/autolyser.rs) |
| Cancelled before send | [cancelled_before_send_sends_nothing](tests/orders/vidas.rs) | [cancelled_before_send_never_inserts](tests/orders/autolyser.rs) |
| Park mid-send: same-round Uncertain and event | [park_mid_send_commits_uncertain_then_closes](tests/orders/vidas.rs) | [bad_ack_is_parked_and_uncertain](tests/orders/autolyser.rs) |
| Unanswered result poll cannot send an order | Not applicable: Literal does not poll for results | [unanswered_poll_never_reserves_or_sends](tests/orders/autolyser.rs) |

The suites also cover Autolyser's
invalid cup slots, missing specimen medium and negative/unknown insertion replies.
Evidence remains **documented**; the table is synthetic regression coverage,
not qualification against hardware or an official simulator.


## HL7 legacy display queries

Evidence remains **documented** (HL7 2.3.1 section 2.18 and 2.5.1 section 5.10).
The synthetic [HL7 orders example](../core/config/examples/hl7_orders.toml) explicitly
selects which QRD field carries the sample, its exact trailing components, and
all supported nonempty selectors. Config validation checks a synthetic query
against the selected edition. No QRF filter, continuation, range, wildcard or
undeclared selector is ignored; unsupported queries are retained for review.
The query interface uses original acknowledgment mode. Send-ahead is a separate,
explicit capability.

A complete QRY MLLP block, with driver/config provenance, is durable before any
QCK. Query time starts with the first block byte, including split reads, raw
storage and lookup. Trusted empty yields QAK NF; unavailable, stale, late or
untrusted answers yield AE. HL7 requires `when_untrusted = "error"`. Lookup uses
the same cache freshness and requested/target rules as ASTM and vendor orders.

`orders.hl7.lines` gives the exact DSP-3 layout for each requested test. The
ordered lines repeat per test and per app order, without an implicit header or
vendor positions. Supported sources are sample_id, order_id, test_code,
priority, position (the supplied slot), specimen_type, patient_id and explicit
literal text (including blank padding). test_code is the order's code as
written, in the machine's `test_system`; specimen_type is the order's code
as written, in the machine's `specimen_system`; priority translations are
explicit; patient_id also needs a matching patient_namespace. Absent optional
context produces an empty line, never a substitute. Plain ASCII DSP values are
bounded to 300 bytes and cannot inject HL7 delimiters. Foreign, unmapped or
unrepresentable orders are rejected with an app event; no partial display is transmitted.

The shared reservation path rechecks every candidate before QCK/DSR issuance.
Each app order has one durable item covering all its tests, still Sending with
no app event. QCK and DSR have distinct control IDs; the DSR is rendered before
reservation so a quantity/size failure cannot transmit partial work. ACK^Q03 AA
for the actual DSR ID becomes Sent (one app event), never Accepted. AE, AR,
invalid/wrong-edition ACK, lost ACK and disconnect become Uncertain with distinct
codes. Incoming ACK bytes are durable before the lifecycle changes. The
acknowledgment_ms timer starts at DSR issuance. Neither query replay nor restart
can reserve the same order again. In-flight reservation keys survive a cancelled
host wait so connection cleanup can find any reservation that committed.

Program tests in `tests/orders/hl7/query.rs` use the temporary store and reference
receiver for both editions, exact DSP text, store-before-reply, no event while
Sending, trusted empty/untrusted/stale answers, unknown filters, missed query
deadlines, AA/AE/AR/lost/wrong ACKs, disconnect and ordinary result delivery with
queries enabled. Synthetic peers do not raise the evidence level.

### HL7 2.3.1 positional record replies

An evidenced machine definition can select the `hl7_record_display_query`
departure and set `orders.hl7.record_location` to its exact QRF-1 value.
This selects QRD-8 and an explicit list of QRD qualifiers, and requires
`lines = []` because the positional layout is fixed.

The query accepts QRD-2 R, QRD-7 RD and an empty QRD-10. The only lookup
uses the barcode and the declared barcode QRF qualifiers. Sample-number
and collection-time filters yield QCK with AR and code 207 because the cache
has no trusted keys for them. QCK echoes the query ID and uses QAK tag SR.
The departure on an upload-only link selects a QCK refusal with AR and code
200. Each matching eligible app
order is one DSR page. DSP-21 carries the exact barcode, DSP-22 is blank
because the app has no analyzer-assigned sample number, and DSP-29 onward
carry machine assay codes with three empty components. DSP-24 uses the app
priority translation and DSP-26 uses the app's machine specimen code if supplied.

The dialog sends each page once within the query deadline, with DSC marking
whether another page follows. A correlated AA must be durably recorded before
the next page is issued. Each AA gives only that page's order a Sent outcome.
Each continuation is rechecked and reserved just before its first write.
An interrupted exchange leaves the in-flight reservation uncertain and never
replays it. The installed PC must confirm the actual deadlines and its
handling of distinct reply IDs. Unsolicited DSR send-ahead is open.

## Restore and reconciliation

Follow the [operator restore procedure](DETAILS.md#restore-and-reconciliation-plan-11-adr-0003-rules-2-4-8).

## HL7 send-ahead and cancellation

The synthetic [send-ahead example](../core/config/examples/hl7_send.toml) opts into
`send_ahead`, requires `placer_namespace`, and declares MSH applications,
processing mode, specimen placement and the application response deadline.
Edition 2.3.1 selects ORM/O01 and ORR/O02; 2.5.1 selects non-LAW OML/O21 and
ORL/O22. Outbound tests have three explicit CE components (code, text, system).
An absent patient mapping emits no PID; an identifier-only mapping transmits
only that identifier and namespace, never a guessed name. ORM allows an absent
specimen type; OML requires SPM-4, the order's specimen code in the machine's
`specimen_system`, with its coding-system version when the edition requires one. Optional ORM slot placement is explicitly OBR-18
or OBR-19, distinct from the configured sample field. OML position output is
not implemented and cannot be configured. Other optional, unmapped data is empty.

The shared store reservation transaction creates one item per test and assigns
EI.1 `<machine-order-id>-<index>` with the configured EI.2. ORC-4 carries the app
order ID. A pure preflight renders the complete message with these actual IDs
before Sending commits. Oversized group/placer identities and unrepresentable
fields produce specific Rejected evidence without a committed Sending state,
truncation or wire output. All reservation variants call the shared restore
pause helper inside the same transaction; restored stores cannot issue work
until audited reconciliation resumes them.

Incoming ORR/ORL blocks are stored before interpreting their correlated item
outcomes. Explicit OK/UA evidence and missing/unknown responses pass through
`finish_order_items`; MSA AA alone never establishes order acceptance. All OK
becomes Accepted, all UA becomes Rejected, and mixed or uncertain outcomes
become Uncertain. Reasons remain per item and in protected event/history.
Timeout, disconnect and restart never repeat an original command.

App cancellation uses a fresh, trusted feed version and a transaction that
rechecks the request before CancelRequested and its event commit. Cancel CA
uses the retained item identities without rebuilding sample/test/patient data.
CR for all items produces CancelConfirmed; UC restores the preceding order
state with a CancelRefused event and per-item reasons. Missing evidence produces
Uncertain. Each app cancellation version is admitted once, including after UC
or restart; a stable cancelled feed entry cannot trigger a polling retry.
An uncertain order still needs audited operator reconciliation.

Synthetic end-to-end cases cover both editions, accepted/rejected/mixed items,
no reply, disconnect, cancel accepted/refused through the reference app feed,
restart while Sending, no resend, actual placer-ID overflow, overlong ORC-4,
and paused restore admission. They do not qualify a physical analyzer.

## LAW orders

Queries, send-ahead and cancellation share durable per-AWOS reservations and
never replay machine work after uncertainty or restart. The current scope,
limitations and named tests are maintained in the
[LAW checklist](../../docs/protocols/law/README.md).

## Structured ASTM orders

A full definition can opt into `[orders.astm] profile = "elecsys"` or
`"cobas"`. The selected profile is documented against the cobas e 411 HIM
v2.3 Tables 8 and 11-17 and the real-time and batch traces (pp. 48-50, 54).
The shipped record-only definition still uses its separate capture contract.

Both profiles place the specimen, priority and action in component 1 and
the test code in O.5 component 4, with component 5 reserved for dilution.
Use action `N` for Elecsys and `A` for cobas. The cobas profile requires
the app's specimen system and O.16 component 1. The app supplies code 1, 2
or 5, which controls the sample type even when Q.3 names another type.
O.4 copies the sequence, carrier and position exactly. Barcode-free and
generated-ID queries cannot identify a tube, so they get LIS02 error Q.
An unknown-carrier marker can be echoed when a real barcode identifies the
tube. A trusted, identified empty lookup uses the documented empty order
shape, with O.26 Z in Elecsys. A cobas negative reply with an unknown
specimen type gets query error Q. Q.13 A ends only the outstanding inquiry.

The app supplies one complete test list per sample. A query with several
eligible app orders gets an error because each list could replace another.
Orders can carry at most 18 tests. Duplicate testing is refused for every
configured profile as a host constraint. The manual documents the analyzer
restriction from software 02-04. The host preserves supplied codes and
does not substitute assay generations. The lab must supply its installed
orderable codes, excluding calculated codes reserved for result upload.

The cobas profile supports explicit batch send-ahead using TSDWN/BATCH with
the analyzer-assigned sequence and coordinates empty. The definition must
provide `batch_container = "SC"` or `"MC"` for the intended workflow.
Elective Elecsys batch download is pending a wire example that defines its
report type and coordinates. An ACKed structured transfer records
`ASTM-transfer-confirmed-replacement-unverified` as Uncertain, pending
operator or application evidence. The same durable reservation prevents
retry and replay.

The machine recording suite replays synthetic exact-wire query replies in
both modes against a seeded reference receiver, including leading-zero
coordinates, an unknown carrier, per-test dilution, O.16 precedence and
uncertain lifecycle settlement. These tests keep the evidence documented.
