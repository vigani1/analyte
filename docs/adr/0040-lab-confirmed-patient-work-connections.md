# 0040. Lab-confirmed patient-work connections

Status: accepted, 2026-11-29 (owner decision). Extends
[ADR 0032](0032-machine-definitions-declare-lab-choices.md).

The VIDAS result uploads (BCI Link rev C pp. 4-5 to 4-7) and Autolyser
internal reports (Operator's Manual Rev18 section 23.2) carry no wire
processing mode. Their definitions require the lab to answer whether the
connection carries only patient work. There is no suggested answer.

- **Yes** supplies production mode for patient uploads whose format has no
  processing mode. The interpretation identifies the lab's Setup answer as
  its source and keeps the effective settings. Contract v1 carries production
  mode as it does for production derived from an ASTM header under ADR 0015.
- **No or not sure** keeps the mode unknown and sends the results to review.
- A wire mode always takes precedence. Controls, linearity, unconfirmed
  layouts, unresolved identity or completion, and repeated results still
  follow their existing review rules. Biolyte 2000 stays in review because
  it sends preliminary results and supplies no QC marker.

Setup, the site file's `[choices]` table and `analyte machines set` use the
same definition and validation. Setup and the CLI warn that test or
training results sent over a confirmed connection can reach the lab app as
patient results. Saving a changed answer changes the settings version and
writes the answer, actor and time through the existing Setup audit path.
The combination limit rises from 64 to 72 so all offered VIDAS stacks are
still checked when the definition loads.
