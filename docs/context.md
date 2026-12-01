# Context for new sessions

Read this first, then [plan.md](plan.md) and [../AGENTS.md](../AGENTS.md).
Last updated 2026-11-21.

## How this project started

The idea came from one lab that wanted its analyzers connected to a lab app.
Research into the lab's six machines and the existing OpenELIS Analyzer Bridge
(see [research/](research/README.md)) showed the Bridge could not cover them
well: it cannot poll a machine, send orders over a serial cable or answer host
queries with real orders, and it drops the sample position. Other options were
app-specific, closed or too general. The decision was to build **Analyte**: an
open, app-independent bridge in Rust.

**Analyte is its own product.** It is designed for any lab app, from best
practice and the research. No app is its first user, its target or a design
input, including the owner's own lab app (Echo Med, a separate project), which
is just one app that might integrate someday. The research files still say
"our app" for Echo Med because they were written before this decision.

## Working with the owner

- Answer briefly, in plain language; prefer one small table over long reports.
- The owner has no Rust experience. The goal is a clean, high-quality product
  built with current best practices and a codebase that is easy to follow.
  Explain decisions in plain words, and prove behavior with tests and
  recordings.
- Check current versions and practices before choosing a library or approach;
  do not rely on memory. Say when something is unverified.
- Research before deciding. Research subagents (for example Codex) are fine
  when the owner asks for research.
- Go with the recommended option and report what was chosen and why; do not
  ask the owner to pick. Ask only before something public or hard to undo
  outside the repository (force-pushing, spending money).

## Decisions so far

| Decision                                                                   | Date       |
| -------------------------------------------------------------------------- | ---------- |
| Build our own bridge instead of forking the OpenELIS Bridge                | 2026-11-14 |
| Rust; one program for Windows and Linux; library crates usable on their own | 2026-11-15 |
| Name **Analyte**; Apache-2.0; public repository                             | 2026-11-15 |
| Contributions: DCO sign-off on every commit; AI help allowed with human review and disclosure ([CONTRIBUTING.md](../CONTRIBUTING.md)) | 2026-11-15 |
| Layers + config per machine; code only where config cannot express it     | 2026-11-15 |
| Core supports all four standards: ASTM, HL7 v2 (+ MLLP), IHE LAW, POCT1-A  | 2026-11-15 |
| Machine configs can come from the community; each states its evidence level | 2026-11-15 |
| A bridge only: no auto-verification, QC or clinical decisions              | 2026-11-15 |
| Three identities (receipt, delivery, result + revision) instead of byte-hash duplicate detection | 2026-11-15 |
| Dialogs as per-connection state machines instead of a Mirth-style channel engine | 2026-11-15 |
| No plugin system until a real outside driver needs one                     | 2026-11-15 |
| Few agent skills; core rules live in AGENTS.md                             | 2026-11-15 |
| Analyte is its own product; the contract is designed for any lab app, not from one app | 2026-11-15 |
| Build and test against a reference receiver inside this repository         | 2026-11-15 |
| The first lab's six machines are the hardware test bed for the drivers     | 2026-11-15 |
| Standards first, machines after: each standard is complete and conformant before machine configs | 2026-11-15 |
| The lab app owns test names and lists; Analyte passes machine codes through (ADR 0029) | 2026-11-22 |
| Orders carry the machine's own specimen codes; priorities, units, QC and identity tables stay as machine facts (ADR 0030) | 2026-11-22 |
| A machine definition declares the lab's choices (analyzer modes, software version bands) from existing settings; Setup asks exactly those (ADR 0032) | 2026-11-22 |

## The first machines (hardware test bed)

These six machines from the first lab are the first real machines Analyte
supports and proves.

| Machine                  | Connection                                        | Tube scanner                          | How the sample ID reaches the machine                                 |
| ------------------------ | ------------------------------------------------- | ------------------------------------- | --------------------------------------------------------------------- |
| Roche cobas e 411        | Serial RS-232, ASTM, 9600 8N1                     | Built in                              | Scans the barcode, asks the host for tests (answer within ~15 s)      |
| YHLO iFlash 1200         | Network, HL7 2.3.1 over MLLP; analyzer PC is the client | Built in                        | Scans, asks with QRY^Q02; host answers QCK^Q02 + DSR^Q03              |
| Boule Swelab (likely Lumi) | Network, HL7; analyzer connects to the host (default port 5600) | None; USB handheld possible | Typed or scanned; looks up tests when analysis starts (10 s default) |
| BioCARE Biolyte 2000     | Serial RS-232 (DB25), ASTM, 9600 8N1, send only   | None; external scanner possible       | Typed or scanned (ID up to 12 characters)                             |
| bioMérieux VIDAS (original, five sections) | Serial from the VIDAS PC, vendor "Literal" protocol | None                     | Work list sent ahead; staff assign positions on the VIDAS PC          |
| Dialab Autolyser (REF 20010D, 2020) | Serial from its PC; a TCP option exists but is undocumented | None (this model has no reader) | Work list sent ahead with ID and cup position; staff follow it |

What this means:

- Matching by slot alone is unsafe. Every machine must return the lab's tube
  ID: scanned by the machine, sent ahead in a work list, or typed or scanned
  by staff.
- Recommended tube ID for this lab: at most 12 characters, digits only,
  printed as Code 128.
- Lab PC: one always-on PC near the machines, about four USB-to-serial
  adapters, serial cables under about 15 m (or serial-to-network converters).
- The cobas e 411 keeps its own host trace log, a good source of real
  recordings.

## Still needed from outside

| From                   | What                                                                                     |
| ---------------------- | ---------------------------------------------------------------------------------------- |
| The lab                | Software versions; cobas host test code screen and trace log copy; VIDAS PC version (decides a 12 or 17 character ID); which tests run on which machine (the lab app keeps its own code table per machine, ADR 0029); one de-identified recording per machine before its config moves past documented |
| Dialab service         | Whether a sample barcode reader can be fitted to REF 20010D, its cost, and the TCP/IP settings |
| The lab (machine settings) | Biolyte 2000 serial flow control; iFlash 1200 response deadlines; Swelab Lumi software version and LIS settings |
| The owner (local copies) | Copies in the git-ignored `references/vendors/` of documents read during research: cobas e 411 Host Interface Manual v2.3 and v2.2 and Operator's Manual v3.3.1; YHLO LIS Protocol Manual V1.1 and iFlash 1200 Operation Manual V3.0; Swelab Lumi User Manual 1504529; Biolyte 2000 Service Manual 4.2A; VIDAS BCI Link guide 161150-486 revisions A and B and VIDAS PC User Manual F |

Each machine's own missing documents, settings and recordings are listed under
Open questions in its README in `machines/`.

### Machine configs (phase 7)

No machine config is qualified yet. Since the ADR 0034 amendment
(2026-11-26), cobas e 411, iFlash 1200, Biolyte 2000, VIDAS and Autolyser
have full definitions written from their manuals at level documented. The
Swelab Lumi result definition uses the distributor-supplied BM500 LIS manual. The config
already offers what the cobas mapping needs (selectors, QC rules, correction
codes in `crates/core/config/src/schema/mod.rs`) and the legacy HL7 query
exchange (`crates/core/config/src/orders/mod.rs`).

- cobas e 411, Biolyte 2000, VIDAS and Autolyser: shipped at documented;
  the lab's settings and recordings are still needed to confirm them.
- iFlash 1200: shipped at documented; the categorized ORU departure reads
  documented patient and QC layouts. Installed behavior, report completion
  and measurement identity still need evidence.
- Swelab Lumi: documented result reception and Record only. The installed
  version, result completion, ACK behavior and sample lookup need recordings.

Machine-specific behavior needs evidence before it becomes a named departure.
No default sample IDs or guessed protocol settings.

## Reference receiver

Analyte is built and tested against a small reference receiver inside this
repository, not against any real app. It implements the whole contract
(receiving results, serving orders "changes since", checking signatures) and
shows app developers how to implement it. Lessons that carry over to any app:
the lab PC only makes outbound connections, orders are polled, receivers store
before answering and treat a repeated delivery ID as done, Analyte never
answers "no orders" when unsure, and every result keeps the three identities.

## Guides

- [Pilot operations](operations/README.md): installation, daily operation,
  recovery and the lab sign-off record.
- [Adding a machine](develop/adding-a-machine.md): settings, configuration, recordings and evidence.

## Where things stand (2026-11-21)

Every standard (ASTM, HL7, IHE LAW, POCT1-A) and both vendor formats (VIDAS,
Autolyser) are built at the documented level. The LAW Gazelle run was
recorded, but the simulator's own reply broke the standard, so LAW stays at
documented. Since 2026-11-18 the admin pages were restyled
([ADR 0018](adr/0018-server-rendered-pages-and-one-stylesheet.md)), the
Windows desktop app was added ([ADR 0019](adr/0019-desktop-app.md)) and it
signs people in with Windows ([ADR 0021](adr/0021-windows-sign-in-pipe.md)).
Details are in the [plan](plan.md) status.

## Next steps

1. From the lab: the settings and recordings listed under "Still needed from
   outside". At the first visit, connect each machine to record only
   ([ADR 0034](adr/0034-record-only-connections.md),
   [First visit: record only](operations/connect.md#first-visit-record-only));
   then write the machine configs at the documented level from the
   de-identified recordings (see [adding a machine](develop/adding-a-machine.md)).
2. LAW: repeat the Gazelle run with the site `time_zone` setting, which now
   reads the simulator's zoneless MSH-7 as a noted tolerance
   ([run report](conformance/gazelle/law-run/README.md)).
3. Before a pilot: choose the alert relay and named responders, and write down
   the supported outage length, disk reserve, retention, and backup and
   restore targets.
4. Lab pilot: install as a service, rehearse a restore and use the recordings
   to qualify each machine before switching it to normal mode.
