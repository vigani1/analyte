# HL7 decisions

## Keep the modern receiving profile bounded without losing source distinctions

- **what**: Receive the same ORU/R01 core as the 2.6 profile for 2.8.2 and 2.9.1,
  using their actual CWE/DTM, withdrawal and acknowledgment rules. Refuse
  withdrawn fields visibly, including OBR-14; it no longer supplies a specimen
  receipt time. Leave unselected participation, device and specimen groups
  outside this profile. Legacy query is refused; LAW remains separate.
- **coding**: Accept all 22 CWE components under the explicit 16,384-byte
  operational composite bound. Treat conformance lengths as receiver capacities,
  not universal maxima; enforce the normative coding-system name bound. Retain
  OID, value-set and alternate-tuple metadata raw, without registry lookup or
  inventing a named namespace. Do not reject a coded value merely because value-set
  metadata is present or absent. The named primary tuple is the current mapping
  contract; OID-only or alternate-only identities stay unresolved for an operator.
  Named coding systems retain the explicit-version policy selected for 2.6.
- **time**: For 2.9.1 `-0000`, retain the full original time and precision but
  leave the optional parsed local time and civil offset empty. The source
  establishes UTC without establishing the sender's civil offset; the current
  common model must not claim one. `+0000` keeps its known-zero interpretation.
  2.8.2 treats both spellings as zero-offset times. No data-model field is added.
- **control**: 2.9.1 requires paired MSH-15/16 requests; this profile refuses
  explicit nulls rather than treating them as an empty pair. Control identifiers
  retain the existing delimiter-free contract, extended to the declared truncation
  marker. Generic data text supports literal `\P\`; a sender truncation marker
  still parks the receipt. Outgoing values are never shortened.
- **source**: 2.8.2 §§2.A.13/.22/.88 pp.24–32, 38–39, 89–94;
  §§2.5.5.3–4 pp.13–14; §§2.14.8–9 pp.57–62; §7.4.1 pp.36–47.
  2.9.1 §§2A.2.13/.22/.88 pp.25–33, 39–40, 92–96;
  §§2.4.5.3–4 pp.15–16; §§2.13.8–9 pp.67–72; §7.4.1 pp.49–57.
- **tests**: The source-named rows in versions.md link protocol `modern.rs`,
  mapping `mapping/modern.rs`, config edition tests and the dialog custody test.
  Evidence remains documented. Order sending is qualified for 2.6/2.8.2 below;
  2.9.1 remains blocked at its source gate.

## Receive results without reviving withdrawn original queries

- **what**: Both modern profiles receive results and refuse legacy queries. Order
  sending is qualified separately below for 2.8.2; 2.9.1 stays blocked.
  A legacy-query configuration fails before activation with `WithdrawnHl7Query`;
  the diagnostic names the edition and its withdrawing section. This rule does
  not depend on whether the result profile has finished qualification.
  In 2.6, keep the bounded original-query exchange: chapter 5 retains it for
  backward compatibility and does not withdraw it.
- **why**: The newer editions withdraw the original query messages from 2.7.
  No replacement contract is selected or needed. LAW's QBP contract remains
  a separate modern-query path and does not pass through this legacy gate.
- **source**: 2.6 §5.10.2 pp.95–96; 2.8.2 §5.10.2 p.104;
  2.9.1 §5.9.2 p.80.
  Result-only scope and no replacement query design were selected by the owner.
- **tests**: config `v282_withdrawn_original_query_is_refused`,
  `v291_withdrawn_original_query_is_refused`, and
  `v26_keeps_original_queries`.

## Bound the 2.6 receiving profile and refuse ambiguous intent

- **what**: Qualify the existing ORU/R01 core and deferred display-query
  exchange for 2.6. Interpret selected CWE and DTM fields and retain exact
  lexical values. Refuse nonempty XCN-17 and QRF-9, specimen/container groups
  and unselected ORU segments. Keep backward-compatibility OBR fields,
  deprecated MSA information and OBX-21 raw. Refuse nonempty OBX-22.
- **why**: Nested deprecated DR cannot be represented fully. Ignoring a TQ
  qualifier could answer a different query. OBX-21 has no established laboratory
  identity contract here, while mood can change whether an observation is an
  event or an intention. These fields must not silently change clinical meaning
  or start scheduling work. Coding-system versions come from the sender.
  For this bounded 2.6 profile, any populated CWE coding-system component
  requires its version component, even without an identifier. The standard
  permits omission for HL7-defined tables but requires versions for user-defined
  tables; Analyte does not infer table ownership from an `HL7` prefix. Requiring
  an explicit version is a stricter profile choice, not an HL7-wide requirement.
- **source**: HL7 2.6 §§2.A.13/.20/.86, pp.2-115–119, 2-128–129, 2-190–193;
  §5.10.4.2.9, p.102; §§7.3.1, 7.4.2.21–22, pp.7-12–14, 7-50–51.
  Bounded scope is Analyte's selection under ADR 0007, rather than a claim
  that the standard forbids all optional structures.
- **tests**: protocol `receiving.rs`; mapping
  `receiving_keeps_values_times_and_raw_identity`
  and `unsafe_results_never_map`.
- **remaining**: 2.8.2/2.9.1 now have bounded result profiles. Their original queries are withdrawn
  (2.8.2 §5.10.2; 2.9.1 §5.9.2); a modern query contract is not implicitly
  selected. The 2.6 and 2.8.2 bounded order writers are qualified below;
  2.9.1 stays blocked. Evidence: documented.

## Bound compatibility to the established legacy receiving prefix

- **what**: Receive ORU/R01 and the selected legacy query exchange in 2.3,
  2.4 and 2.5 under the later receiver contract. Preserve the exact edition and
  original bytes. Use the common datatype/query prefix; apply the explicitly
  dated MSH-7, MSG and ERR changes. Enable receiving/query config only with
  tested typed paths and replies; keep command sending gated until implemented.
- **why**: Compatibility guarantees existing meanings, not a chronology of
  every addition. Unknown extensions must not gain later clinical meanings.
  Keep OBR interpreter composites and OBX-19 raw; park unsupported CWE values;
  refuse unverified URI/UTF-8 codes, extended query filters and specimen groups.
  The exact limitations and per-edition sources are in `versions.md`.
- **source**: HL7 2.5.1 §§2.8–2.8.2 pp.2-20–22, §2.15.9.7 p.2-76,
  §2.A.44 pp.2-180–181, §2.15.5.1 p.2-67; 2002-04-08 2.3.1/2.4 errata,
  TS, sequencing, XCN-17 and OBR-32–35 items (unpaginated).
- **test**: protocol `tests/syntax/compatibility.rs`, mapping
  `tests/mapping/compatibility.rs`, the errata sequencing datatype test,
  `config/tests/hl7_editions.rs` and dialog `tests/hl7/compatibility.rs`.

## Edition recognition precedes typed qualification

- **what**: Recognize the eight explicit edition IDs in one registry. Keep each
  typed field profile optional until its actual rules have been implemented;
  a missing profile returns `EditionRules` with the edition's static name.
  Do not fill a new row by copying 2.5.1's interpretation.
  Configuration validation refuses a recognized edition without typed support
  using `UnsupportedHl7Edition`; such a machine must not start and park all input.
  Enabling an edition in config is part of implementing its typed support.
- **why**: An exhaustive enum is infrastructure, not conformance evidence.
  This lets registry and configuration work remain buildable while later
  commits add compatibility, message/datatype rules and writer support.
- **source**: ADR 0007 and ADR 0012 §3; HL7 2.5.1 §2.8, pp.2-20–22.
- **test**: the eight edition cases in `version/tests.rs`; existing 2.3.1 and
  2.5.1 conformance tests continue to guard their implemented field rules.
  `supported_editions_keep_exact_wire_identity`
  now checks all eight qualified receiving editions. The earlier unsupported-profile
  regression was replaced as the final two received their typed paths; modern
  legacy-query and unqualified-writer refusal tests remain active.

## Sender-marked truncation

- **what**: Preserve the complete received spelling and expose whether a primitive
  ends in the declared truncation character. Park messages containing such a
  marker before clinical mapping; never reconstruct the omitted suffix. A literal
  character escaped with `\P\` is not a truncation marker. Analyte never truncates
  outgoing values and escapes literal occurrences when declaring the character.
- **why**: The standards describe both rejection and limited use of truncated
  information, but do not establish that a truncated laboratory value or identity
  is safe to deliver. Parking preserves the evidence for an operator.
- **source**: HL7 2.8.2 §§2.5.5.2–3, pp.12–13, §§2.7.1–2, pp.20–21;
  HL7 2.9.1 §§2.4.5.2–3, pp.14–15, §§2.6.1–2, pp.22–23;
  project safety rules 2 and 5. The 2.8.2 text's ambiguous unescaped-literal
  example does not override its escape requirement or justify guessing.
- **evidence**: documented. `tests/syntax/truncation.rs` checks declarations, exact
  retention, marker flags, escaping and size refusal; mapping regression
  `truncated_input_never_reaches_mapping` checks that
  marked input produces a located error before results can be mapped.

The [checklist](checklist.md) owns conformance requirements; the
[version page](versions.md) owns edition support. These entries explain
choices within that scope, not additional promises of conformance.

## 1. Declare laboratory transactions rather than claim all of HL7

- **what**: Implement the laboratory transaction set declared in the scope;
  do not infer support for other transactions from a working segment parser.
- **why**: Parsing a segment does not implement its workflow or response.
  An explicit transaction boundary prevents a machine from being credited
  with support that has only been tested at the grammar level.
- **source**: [ADR 0007](../../adr/0007-standards-first.md), scope definition.
- **test**: none yet.

## 2. Act as the receiving application for store-and-forward

- **what**: Original-mode AA means Analyte durably retained the message and
  its interpretation outcome; it does not wait for the destination lab app to
  receive it. Each HL7 connection declares that Analyte takes on
  store-and-forward responsibility. Since 2026-11-26 an outcome held for an
  operator (missing identity, a mapping problem, a conflict) is also answered
  AA, because the message is in custody and its reason waits in Needs review.
  Only an HL7 syntax error found while reading, or a message type the
  connection does not read, keeps AE. Raw storage,
  interpretation and the app's acceptance are separate events.
- **why**: Waiting for an external app would tie the analyzer's response
  deadline to an unrelated network outage. Analyte instead accepts custody
  at its own durable boundary and owns subsequent delivery.
- **source**: HL7 2.5.1 §2.9.2.2, pp.2-26–2-27;
  [ADR 0003](../../adr/0003-clinical-safety-rules.md), receiving responsibility;
  [ADR 0010](../../adr/0010-acknowledgment-boundaries.md), amendment 2026-11-26.
- **test**: `aa_only_after_store_and_interpret`,
  `held_interpretation_is_accepted_after_store`,
  `held_interpretation_gets_ca_then_aa_in_enhanced_mode`,
  `failed_store_is_refused_even_when_held_follows`,
  `hl7_held_uploads_get_aa_and_stay_parked`, `hl7_unparseable_and_unsupported_refusals_are_unchanged`,
  `only_syntax_and_unsupported_transactions_keep_ae`.

## 3. Separate enhanced custody from semantic acceptance

- **what**: Use raw durable storage for the accept phase and interpretation
  for the application phase; do not treat CA as permission to send AA.
- **why**: Stored but uninterpretable input is recoverable evidence, not a
  successfully processed result. Combining the phases would erase that
  distinction precisely when the sender has already released responsibility.
  A held interpretation is recorded as its own custody state
  (`Responsibility::StoredAndHeld`), so the application AA never claims a
  successful reading.
- **source**: HL7 2.5.1 §2.9.3–2.9.3.3, pp.2-27–2-28;
  [ADR 0010](../../adr/0010-acknowledgment-boundaries.md), HL7 row.
- **test**: `accept_and_application_conditions_independent`.

## 4. Agree on encoding instead of guessing it from payload bytes

- **what**: Support configured ASCII, Latin-1 or UTF-8 and check the declared
  character set against the connection setting.
- **why**: Byte sequences can be valid under several encodings with different
  meanings. A successful heuristic decode is insufficient evidence for
  changing a patient's identifier or a textual result.
- **source**: HL7 2.3.1 §2.24.1.18, pp.2-108–2-109;
  HL7 2.5.1 §2.15.9.18, pp.2-78–2-80.
- **test**: `charset_is_lossless_and_connection_checked`.
- **deliberate tolerance** (owner decision, 2026-11-18): an empty MSH-18 with
  non-ASCII bytes is decoded with the machine definition's `syntax.encoding`
  instead of being refused. This is still the agreed encoding, not a guess, so
  it is always on rather than a named departure; each use adds an
  `hl7_charset_from_definition` note (`CharsetFromDefinition`) to the receipt's
  departure evidence, shown on the admin receipt page. Contract v1 has no notes
  field, so the delivered document is unchanged. A definition that names only
  `ascii` still refuses with `UndeclaredCharset`. LAW keeps refusing an empty
  MSH-18, which its profile requires. Tests:
  `empty_msh18_uses_definition_charset`,
  `empty_msh18_uses_definition_charset_with_note`.

## 5. Require a named departure for legacy UTF-8

- **what**: Accept the later UTF-8 character-set code in 2.3.1 only when the
  explicit compatibility flag has a matching named vendor departure.
- **why**: The older table does not define that specific code. A global
  tolerance would make one vendor's extension indistinguishable from standard
  behavior and hide which installation relies on it.
- **source**: HL7 2.3.1 §2.24.1.18, pp.2-108–2-109;
  HL7 2.5.1 §2.15.9.18, pp.2-79–2-80;
  [ADR 0002](../../adr/0002-config-first.md), machine configuration ownership.
- **test**: `hl7_utf8_requires_named_vendor_departure`.

## 6. Keep vendor extensions out of the base grammar's meaning

- **what**: Put repurposed fields and other vendor departures in the machine
  definition, rather than changing the common interpretation of a field.
- **why**: HL7 allows local extensions, but their agreement is local. Giving
  one installation's convention a global meaning could silently remap another
  analyzer's standard data.
- **source**: HL7 2.5.1 §2.11–2.11.1, p.2-37;
  [ADR 0002](../../adr/0002-config-first.md), Decision.
- **test**: none yet.

## 7. Bound custody and interpretation separately

- **what**: Give pending storage, interpretation and application-reply waits
  bounded lifetimes, and reject a late completion after its deadline.
- **why**: A disk or interpreter stall must not hold the connection forever.
  A late success also cannot retroactively justify a positive reply after the
  dialog already reported failure.
- **source**: [ADR 0003](../../adr/0003-clinical-safety-rules.md), bounded waits;
  [ADR 0001](../../adr/0001-rust-and-layered-architecture.md), dialog deadlines.
- **test**: `deadline_precedes_late_commit`.

## 8. Do not automatically resend an uncertain machine order

- **what**: Keep acceptance and application-response phases distinct; a lost
  response after sending an order leaves an uncertain outcome without resend.
- **why**: HL7 leaves some retry decisions to the application. For a machine
  order, repeating bytes could schedule another test even though the first
  command succeeded, so delivery-style retries are inappropriate.
- **source**: HL7 2.5.1 §2.9.2.2, p.2-26;
  [ADR 0003](../../adr/0003-clinical-safety-rules.md), order lifecycle rule.
- **test**: `sender_application_wait_never_resends`.

## 9. Retain malformed input before parking

- **what**: Preserve the raw message even when a usable semantic message or
  successful acknowledgment cannot be constructed.
- **why**: Rejecting a parse must not destroy the bytes needed to diagnose a
  wrong encoding, repair a mapping or demonstrate what the machine sent.
- **source**: [ADR 0003](../../adr/0003-clinical-safety-rules.md), Never drop data
  and Keep the original.
- **test**: `malformed_message_committed_before_parking`.

## 10. Assign revisions from trusted identity and history

- **what**: Use the common store's revision policy instead of treating a
  transmission identifier, segment position or changed value as a new result.
- **why**: A correction can arrive before its original, and a normal status
  progression can change content without being a correction. Only the retained
  identity and history can distinguish those cases from a retransmission.
- **source**: [ADR 0003](../../adr/0003-clinical-safety-rules.md), Three identities;
  [ADR 0011](../../adr/0011-result-status-progression.md), Decision.
- **test**: `revisions_tell_new_retransmission_correction_and_runs`.

## Report order-writer qualification separately from receiving

Config obtains the edition-specific sending blocker from the protocol registry.
Receiving support and receiving compatibility do not imply writing support
(ADR 0012 section 3; HL7 2.5.1 section 2.8). Unavailable historical definitions
and unfinished modern implementation are different blockers. The modern source
material remains available for follow-up; no source absence is claimed there.
The version audit lists the remaining work without enabling any edition.
Evidence: `config_reports_registry_writer_blocker`.

## Qualify 2.6 laboratory sending with explicit coding revisions

The selected transaction is OML/O21 with ORL/O22, not legacy ORM. Preserve the
existing bounded order model and conservative identity/code caps, but use CWE
for OBR-4 and scalar DTM for timing. A test revision is carried in component 7;
priority table 0485 and specimen coding revisions are supplied separately.
Requiring revisions for all named systems avoids guessing table ownership from
an HL7 prefix. Sources and the field matrix are in versions.md; protocol
`order/editions.rs`, config edition tests and program `send_ahead_accepted_rejected_and_mixed_items` establish
the bounded behavior. Evidence remains documented; no retransmission is added.

## Keep the 2.8.2 writer on the patient-required O22 response

Select section 4.4.7.1 ORL_O22, not section 4.4.7.2 ORL_O41. Order decisions
without that response group are refused. ORC-4 uses EIP with the placer authority
as EI subcomponents (4.5.1.4). Caller-supplied patient content needs an explicit
CX.5 identifier type (2.A.14.5); no type is inferred from a namespace. The
contract-v1 mapper still omits the optional request PID when no name is supplied.
The shared writer keeps conservative caps and explicit coding revisions.
Evidence: edition order and host send/recovery tests listed in versions.md.

## Stop 2.9.1 sending at the ORC-4 source conflict

Keep 2.9.1 blocked rather than choosing separators for its group authority.
Chapter 4 (September 2024) 4.5.1 and 4.5.1.4 declare EI while the field's
component description uses subcomponent separators. The exact conflict and
required clarification are in versions.md. This is a source gate, not a claim
that 2.9.1 lacks laboratory ordering. The existing O22/O53 distinction remains
separate. Evidence: the source-named config refusal test and registry blocker.

## Supported timezone offsets

HL7 2.5.1 section 2.A.22 (inherited by TS section 2.A.77.1) restricts offsets to legally defined timezones. Our explicit support policy accepts -1200 through +1400, with minutes 00, 30 or 45 only. LAW MSH-7 (TF-2b C.4-6) uses the same check. Exact spelling, including signed zero, remains unchanged; no zone is inferred and no conversion is performed. Unsupported offsets are located failures and the raw receipt remains available.

LAW universal IDs currently support ISO OIDs only (section 2.A.33.2); other schemes are refused until their lexical rules are implemented. Local-only identities remain supported.

## Park reports until required context is established

- **what**: Park results with missing OBR-4/25 or OBX-3/11, an unsupported
  report or observation status, or a populated value without its value type.
  Require OBR-22 report time in the selected 2.8.2/2.9.1 report profile.
  Keep original fields and any mapped evidence; do not supply a final status.
  A real machine that omits OBR-25 or OBX-11 will have its results parked until
  a named machine departure allows that omission.
- **why**: Successful value decoding or identity selection does not establish
  report completion. The generic profile must not infer omitted context or
  silently apply a machine-specific default.
- **source**: HL7 2.3.1 section 7.3.2; 2.5.1/2.6/2.8.2/2.9.1 sections
  7.4.1 and 7.4.2, especially 7.4.1.25 and 7.4.2.11; modern 7.4.1.22;
  ADR 0003, retaining and parking unqualified input.
- **tests**: `missing_or_unknown_report_context_parks`,
  `unsafe_reports_are_parked`.

## Refuse continuation and sequence protocols that are not negotiated

- **what**: Refuse populated MSH-14 and DSC fragments independently, including
  a final fragment received alone after reconnect. Refuse populated MSH-13;
  the generic receiver does not negotiate sequence-number processing. Retain
  exact receipts with specific reasons instead of delivering partial reports.
- **why**: Fragment-local message identities do not establish a complete logical
  report. A header option cannot activate assembly, sequencing or correlation
  state that Analyte has not implemented and selected.
- **source**: HL7 2.5.1 sections 2.10.1 and 2.10.2.2; 2.6/2.8.2 section
  2.10.2; 2.9.1 section 2.9.2; ADR 0003, original evidence and result identity.
- **tests**: `msh14_fragment_is_never_a_complete_result`,
  `unnegotiated_sequence_number_is_refused`,
  `unsafe_reports_are_parked`.

## Refuse enhanced 2.9.1 application exchanges without a separate channel

- **what**: Refuse configuration that enables enhanced 2.9.1 application
  acknowledgments. Commit and park incoming requests for that exchange without
  interpreting them or writing an application response on the receiving channel.
  Keep original-mode and enhanced accept-only exchanges in the selected scope.
- **why**: The required separate application-response channel has no owner in
  the generic receiver. Sending the response on the initiating channel would
  claim support for a different exchange.
- **source**: HL7 2.9.1 section 2.8.3.2 and its channel note; ADR 0007,
  explicit supported scope.
- **tests**: `separate_application_channel_cannot_be_enabled`,
  `enhanced_application_ack_needs_separate_channel`.

## Refuse enhanced observation grouping until its identity contract is selected

- **what**: In 2.8.2/2.9.1, accept legacy OG.1 but refuse populated enhanced
  OBX-4 grouping components before selector-based identity mapping.
- **why**: Selecting only a group, or no sub-ID, could collapse distinct
  group/sequence observations into one replacement identity. The bounded
  profile does not select the full enhanced grouping contract.
- **source**: HL7 2.8.2 sections 2.A.50 and 7.4.2.4; 2.9.1 sections
  2A.2.50 and 7.4.2.4; ADR 0003, result identity.
- **test**: `enhanced_observation_group_needs_full_contract`.

## Keep native 2.3.1 interpretation within its own field inventory

- **what**: Refuse native 2.3.1 specimen/container extensions and leave OBX-19
  raw rather than assigning later analysis-time meaning. LAW retains its
  separately selected compatible-VID analysis-time contract.
- **why**: An unknown tail field or familiar segment cannot acquire clinical
  meaning from a later edition without an evidenced, named machine departure.
- **source**: HL7 2.3.1 sections 7.2.1 and 7.3.2; compare 2.5.1 section
  7.4.2.19; ADR 0007, standards before machine departures.
- **tests**: `later_edition_fields_gain_no_meaning`,
  `compatible_law_versions_keep_analysis_time`.

## Refuse new patient-related ORM when mandatory PID cannot be supplied

- **what**: For native 2.3.1 new patient work, require PID regardless of the
  optional config flag. Contract-v1 lacks the mandatory name, so reject before
  reservation or Sending. The pure writer also refuses identifier-only new
  patient work. Keep nonpatient work and cancellations separate.
- **why**: A known patient cannot become unspecified merely because required
  patient content is unavailable. Inventing a name or omitting PID would hide
  the missing contract information.
- **source**: HL7 2.3.1 sections 4.2.1.1(d) and 3.3.2; ADR 0003,
  order lifecycle and no invented data.
- **tests**: `required_pid_rejects_without_inventing_name`,
  `patient_required_for_new_order_not_cancel`,
  `explicit_group_and_identifier_invent_no_context`.

## Validate patient content whenever an order reply includes PID

- **what**: Require a present reply PID to contain a non-null identifier and
  surname independently of modern identifier-type requiredness. Modern CX.5 is
  an additional check, not the switch for all patient validation. A malformed
  reply does not establish machine acceptance.
- **why**: An optional group does not make its required fields optional when
  present. Order correlation cannot substitute for patient content, and the
  receiver must not infer demographics to complete a reply.
- **source**: HL7 2.5.1/2.6 sections 3.4.2 and 4.4.7; 2.8.2 sections
  3.3.2 and 4.4.7.1; ADR 0003, uncertain order outcomes.
- **tests**: `reply_pid_needs_identifier_and_name`,
  `reply_pid_requires_identifier_and_name`.

## Refuse collection intervals the selected time mapping cannot represent

- **what**: Preserve point-collection handling, but specifically refuse SPM-17
  ranges or nested endpoint precision before scalar time interpretation.
- **why**: A DR endpoint is not a scalar TS precision indicator. The current
  mapping cannot faithfully represent those interval forms; keeping and parking
  the receipt avoids assigning the end time as the start time's precision.
- **source**: HL7 2.5.1 sections 7.4.3.17-19; ADR 0003, exact source values.
- **tests**: `collection_range_is_not_ts_precision`,
  `hl7_source_path_keeps_statuses_and_times`.

## Validate the selected bounded result grammar before assigning ownership

- **what**: Check group order, selected cardinality and unfinished groups before
  constructing ORU/OUL ownership. Refuse unselected or misplaced segments,
  including an ORU header NTE; preserve OUL's separately defined header note.
- **why**: A whitelist and most-recent-parent pointers can assign valid-looking
  observations to malformed groups. A bounded grammar is sufficient for the
  selected profile and does not imply a general HL7 schema engine.
- **source**: HL7 2.3.1 section 7.2.1; 2.5.1 sections 7.3.1 and 7.3.7;
  later ORU section 7.3.1; ADR 0007, explicit supported scope.
- **tests**: `invalid_known_groups_are_refused`,
  `notes_keep_parent_paths_without_a_result`.

## Control boundary regressions (standards pass 2)

Response timestamps use the calendar and precision parser in every edition,
including TS editions (2.5.1 §2.15.9.7 and §2.A.77). The selected ACK output
profile writes the time component only; it does not emit a TS precision component.

ERR-3 uses table 0357; zero requires informational severity (2.5.1 §2.15.5.3–4).
The error-only ACK renderer refuses zero. Fatal severity starts with the selected
2.6 profile; code 104 starts with the selected 2.8.2 profile. Unknown codes are
refused, with local application codes carried separately. Tests are in
[control/boundaries.rs](../../../crates/protocols/hl7/tests/control/boundaries.rs).

The strict modern withdrawal profile refuses explicit null as well as other
nonempty encodings in withdrawn MSA/ERR fields (2.8.2 §2.14.8 and 2.9.1 §2.13.8).
This is the declared profile's refusal policy, not a claim that explicit null
carries clinical content. View regressions and the O22 response regressions in
[order/editions.rs](../../../crates/protocols/hl7/tests/order/editions.rs) cover it.

## Named missing-status interpretations and contract-v1 parking

- **what**: Keep the strict report diagnostics above. Under
  [ADR 0015](../../adr/0015-named-machine-departures.md), validated
  `Hl7AbsentObr25MeansFinal` and `Hl7AbsentObx11MeansFinal` declarations can
  discharge only their own absent/empty field diagnostics for generic ORU^R01
  patient uploads in the declared model, firmware, installed mode and edition.
  Mapping requires explicit patient classification; control, calibration and
  unknown classifications do not inherit this interpretation. Null, malformed
  and populated statuses are never replaced. Both guarantees are needed for
  both omissions. Populated non-final statuses in a final-only scope park as a
  `departure-conflict`; partial/failed observation evidence cannot substantiate
  a final consolidated report. No observation count establishes completion.
- **why**: Documented omission meaning is distinct from received status and from
  clinical release. OBR interpretation does not assign observation status; OBX
  interpretation does not establish panel completion. Identity, OBR-4, OBX-3,
  value type, edition-specific report time, units and dilution stay strict.
- **delivery decision, project lead, 2026-11-16**: No contract v2 is introduced
  here. Any departure-derived final status must park with the specific reason
  `departure-derived status requires a contract version that carries departure evidence`.
  The outbox remains empty; original bytes, source absence and derived meaning
  remain protected interpretation evidence. A future contract is a separate
  decision under [ADR 0008](../../adr/0008-app-contract.md). Contract
  v1's unknown-field behavior must not hide this clinically meaningful origin.
- **evidence and admin**: Each new interpretation stores enabled declaration
  snapshots and its applied list, including empty lists and parked outcomes.
  The machine page shows the active digest, scope, references, level and fixed
  meaning. Receipt interpretation pages distinguish source status from a
  conspicuous final-from-documentation label. Legacy missing ledgers are
  labelled unrecorded. An incomplete bounded ledger stops delivery visibly.
- **source**: HL7 2.3.1 §7.3.2; later supported editions §§7.4.1.25 and
  7.4.2.11; modern §7.4.1.22; ADRs 0003, 0005, 0008 and 0015.
- **tests**: [paired mapping cases](../../../crates/steps/mapping/tests/mapping/departures.rs),
  [durable v1 refusal](../../../crates/analyte/src/machine/interpretation/departure_evidence/tests.rs),
  [admin origin labels](../../../crates/analyte/src/admin/machines/departures.rs).
  These are synthetic tests; no real analyzer gains an evidence level.

## MSH-16 result category and capture acknowledgments

HL7 2.3.1 section 2.24.1.16 uses MSH-16 for application acknowledgment
negotiation. YHLO LIS Protocol Manual V1.1 sections 2.3.1-2.3.2 and 2.4.1 uses it
in ORU^R01 to distinguish patient (`0`), calibration (`1`) and QC (`2`)
uploads. A machine may declare the ADR 0015 rule
`hl7_msh16_message_category` for inbound HL7 2.3.1 ORU^R01. It requires
one of those codes and no MSH-15 negotiation. Normal interpretation
records when the rule applies. Calibration uploads are held as raw evidence.

Record-only capture uses an original-mode ACK after the bytes are
durably kept (ADR 0034 and HL7 2.3.1 section 2.12.1.2.1). It does not use
MSH-16 to decide whether to acknowledge an ORU or OUL. MSA-2 echoes the
incoming MSH-10. The reply uses a new MSH-10, and does not echo the
category or add the vendor's MSA-6 status code. The installed iFlash
software's tolerance for these differences still needs a recorded exchange.


## Categorized ORU result fields

ADR 0015 rule `hl7_categorized_oru_results` requires a scoped HL7 2.3.1
ORU^R01 declaration, the MSH-16 departure and a manual citation for the
layout. YHLO LIS V1.1 sections 2.3.4 and 2.3.5 give the field semantics.
Use the existing OBR-2 sample selector for the barcode and keep OBR-3
in the receipt. An undocumented measurement identity stays unresolved.

- Patient observations preserve OBX-5 and the OBX-9 call together when
  both are present. OBX-10 is the call's own reference. An empty OBX-5
  can accompany a call. OBX-7 remains the report's quantitative range.
- YHLO LIS V1.1 §2.3.5 defines paired OBX-5 and OBX-13 components
  for the SI assay. The iFlash 1200 PC configures its channel per site
  (service manual §6.4.2.2). With no confirmed SI channel, a composite
  reading stays held with the original message.
- Patient OBR-6 supplies the collection time and OBR-15 the original
  specimen descriptor. OBR-10 supplies rack and slot. The factor in OBR-9 is retained
  with unknown application. OBX-11 F is final for that observation.
  Incomplete states and missing report completion remain held.
- For QC, OBR-11 declares the row count. OBR-12 through OBR-15 and
  OBR-17 through OBR-20 must each supply that many nonempty components.
  The OBR-2 and OBR-3 channel fields must agree, as in section 2.4.1.2.
  Every part carries the metadata and measurement at the same index.
  OBR-7 supplies the measurement time. OBR-14 is exclusively lot text.
  QC rows without a trusted measurement identity remain held.
- The original receipt and applied declaration are retained. A future
  definition still needs installed-machine evidence and explicit
  identity and completion rules before automatic delivery is qualified.

Each rule has a named synthetic test in the
[categorized result tests](../../../crates/steps/mapping/tests/mapping/categorized/mod.rs).

The scoped `hl7_categorized_result_ack` rule also requires the MSH-16
departure. For a categorized result, ACK^R01 echoes the numeric control ID
in MSH-10 and MSA-2 and echoes the category in MSH-16. AA includes the
documented MSA-3 description, MSA-6 and trailing fields (YHLO LIS V1.1
§§2.3.2 and 2.4.1). ADR 0010 governs when AA may be sent. An unrecognized
MSH-12 gets the standard AR with ERR code 203.

## Positional record query replies

The `hl7_record_display_query` departure uses the HL7 2.3.1 Q02/Q03
exchange with the YHLO LIS V1.1 sections 2.3.6 to 2.3.11 and 2.4.2 field
agreement. QRD-2 R, bare RD and empty QRD-10 are accepted only with that
profile. The configured QRF-1 and documented barcode qualifiers must match.
Absent barcode, range and time filters yield AR because the app cache lacks
authoritative sample-number and collection-time lookup fields.

QCK echoes the query ID. QCK and DSR use QAK tag SR and include the outcome
in MSA-6 and ERR-1. DSR clears QRD-8, places the barcode in DSP-21,
leaves DSP-22 empty and writes assay components from DSP-29 onward. DSC is
empty on the last page. Each page has its own MSH-10 and only a matching
durable ACK advances the exchange. Section 2.4.2 examples reuse IDs, while
section 2.3.1 defines MSH-10 as unique. Confirm the installed PC's behavior.
ACK establishes Sent. For the checked build, the shipped iFlash 1200
definition refuses readable record queries with QCK and AR/200. DSR awaits
confirmation of QRF-1, page correlation and DSP-22. Its synthetic
query profile uses a 15-second host policy. The service manual's 15-second
default in §6.4.2.1 covers connecting to the LIS.

See [outbound order handling](../../../crates/analyte/ORDERS.md#hl7-231-positional-record-replies)
and the [machine gap report](../../../machines/yhlo/iflash-1200/README.md).
