# VIDAS checklist

Checked rows are synthetic regression coverage only, not machine qualification.

- [x] Put checksum before ETX; select Literal or Alternate packet boundary explicitly. Test: `checksum_precedes_etx`.
- [x] Require CR/LF off in an installation; enforce 80-byte chunks and a 1,920-byte payload ceiling. Tests: `vidas_rejects_crlf_until_selective_endings_are_supported`, `every_suffix_and_boundary_round_trips`.
- [x] Stop a decoder after malformed checksum or excessive input. Test: `bad_checksum_or_oversize_is_refused`.
- [x] Preserve sample IDs, unknown tags and exact values; select 12 or 17 characters explicitly. Test: `keeps_exact_identity_unknown_tags_and_values`.
- [x] Wait for durable storage before packet ACK; preserve incomplete transfer evidence. Test: `ack_waits_for_store_and_keeps_incomplete_transfer`.
- [x] Refuse an upload ENQ with NAK when storage cannot admit it. Tests: `unavailable_storage_naks_enq`, `vidas_naks_enq_when_storage_cannot_accept_an_upload`.
- [x] Never resend a work list after a lost ACK; park the uncertain outcome. Test: `download_never_resends_after_lost_ack`.
- [x] Keep qn, ql, nc, y3 and dilution as exact source text, without numeric conversion. Test: `keeps_exact_identity_unknown_tags_and_values`.
- [x] Treat EOT as transfer completion and keep the link ready for another upload. Tests: `store_failure_parks_and_eot_completes_the_upload`, `every_machine_validates_and_replays`.
- [x] Start upload deadlines at ENQ. Test: `upload_after_long_idle_starts_deadlines_at_enq`.
- [x] Leave result identity unresolved and park it; do not manufacture a run identity from sample ID. Test: `vidas_stores_before_ack_and_parks_unresolved`.
- [ ] Support one request per download session; exclude XML/FTP and other VIDAS families. Test: none yet.

- [x] Keep Cx labels and separate strip lots, QCx identifiers and reported traceability fields without creating a patient sample. Tests: `vidas_control_labels_keep_composite_and_enforce_qc_width`, `vidas_rejects_ambiguous_control_labels`.
- [x] Hold VIDAS PC linearity labels for review. Test: `linearity_labels_are_held_without_classifying_them_as_samples`.
- [x] Carry documented completion precision and use only eligible evidence for a configured identity recipe. Tests: `vidas_control_labels_keep_composite_and_enforce_qc_width`, `vidas_completion_evidence_distinguishes_measurements`.
- [x] Keep localized invalid calls and exact reported measurements. Test: `localized_invalid_call_preserves_original_measurement_and_call`.
- [x] Hold the two CMVA doses independently when no component key is transmitted. Test: `vidas_cmva_doses_remain_separate_even_with_completion_recipe`.

- [ ] Qualify installed settings against a de-identified real conversation. Test: none yet.
