# 0015. Typed, evidenced departures for individual machines

Status: accepted, 2026-11-16; delivery scope set by the project lead the same
day

## Context

Strict HL7 report checks and LIS01 record boundaries correctly refuse input
that some real analyzers send. [Research](../research/machines/machine-departures.md)
found documented packed-frame modes and a vendor example that omits report
status, but no general license to treat a missing status as final. Loosening
the shared standard code would hide which rules a lab actually enabled.

## Decision

- A machine's departures from a standard live in its config as variants of one
  closed list (`MachineDeparture`). No free field path, pattern, script or
  user-defined status mapping can select behavior.
- The list holds two missing-status rules for generic HL7 patient result
  uploads (absent OBR-25, absent OBX-11 means final), the documented
  categorized ORU patient and QC result layout, packed ASTM records in one
  frame, the documented meaning of MSH-16 in HL7 2.3.1 ORU^R01 uploads, the
  existing HL7 and ASTM compatibility settings, and an ASTM rule for one
  repeated ENQ before any frame arrives, within the original receive deadline
  (see the dated amendment for what happens after the retry ACK).
  An empty H.12 can supply production mode only under a declaration backed by
  vendor evidence for that meaning. Biolyte's Appendix VI describes H.12 as
  unused. Its measurement-marker layout keeps those readings with unknown
  processing for review.
- Each declaration names its exact scope (model, firmware, mode, edition,
  direction, message kind), its evidence and its evidence level. Config loading
  refuses anything missing, unresolved or contradictory. Nothing is enabled by
  default.
- Every other check stays strict. A departure never changes a source status,
  never weakens a clinical safety rule and never infers release, normality, QC
  acceptance or completion.
- Every interpretation records which departures were enabled and which actually
  applied. The admin page shows both and labels a final-from-documentation
  status apart from a received final.
- **Delivery (project lead, 2026-11-16):** packed ASTM records deliver on
  contract v1 unchanged. A status derived from an HL7 departure parks with
  `departure-derived status requires a contract version that carries departure evidence`
  until a future contract can carry that evidence.

### Amendment (2026-11-29)

The first establishment ACK opens the normal receive window. The one allowed
retry must arrive within that window, before a frame. A successful retry ACK
starts a fresh first-frame window of the configured receive duration. Another
ENQ or a refused retry cannot restart that window. The Biolyte 2000 Service
Manual V4.2A, Appendix VI §§2.1–2.2, p. 80, gives the analyzer 30 seconds to
send its first frame once it receives the ACK.

The variant table and load rules are in
[adding a machine](../develop/adding-a-machine.md#declare-departures-do-not-program-around-them);
the protocol behavior is in the [HL7](../protocols/hl7/decisions.md#named-missing-status-interpretations-and-contract-v1-parking)
and [ASTM](../protocols/astm/decisions.md#evidenced-inbound-record-packing)
decisions.

## Why

A closed, typed list with evidence per declaration lets labs support documented
differences without weakening the standard defaults for everyone else.

## Consequences

- Some machines stay parked until a document establishes what their omission
  means; a recording alone cannot.
- Standard tests stay unchanged; each rule has paired strict and departure
  tests. Synthetic tests raise no evidence level.
- No plugin system, new protocol family or transformation language is added.
