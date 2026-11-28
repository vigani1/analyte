//! Renders the Needs review explanations with the same wording as the admin pages.
use analyte_i18n::text as tr;

/// The page's disclosure in terminal form, with CLI names next to each action.
pub(super) fn choices() -> String {
    [
        tr("admin-help-what-each-choice-means").to_owned(),
        tr("admin-help-three-cases").to_owned(),
        pair(
            tr("admin-help-case-resend"),
            tr("admin-help-case-resend-text"),
        ),
        pair(
            tr("admin-help-case-rerun"),
            tr("admin-help-case-rerun-text"),
        ),
        pair(
            tr("admin-help-case-correction"),
            tr("admin-help-case-correction-text"),
        ),
        tr("admin-help-correction-note").to_owned(),
        action(
            "parked decide … resend",
            tr("admin-this-is-a-resend"),
            tr("admin-help-resend-does"),
        ),
        action(
            "parked decide … rerun",
            tr("admin-this-is-a-rerun"),
            tr("admin-help-rerun-does"),
        ),
        action(
            "parked decide … correction",
            tr("admin-this-is-a-correction"),
            tr("admin-help-correction-does"),
        ),
        action(
            "parked decide … supersede",
            tr("admin-resolve-held-item"),
            tr("admin-help-resolve-held-does"),
        ),
        pair("parked reprocess", tr("admin-help-process-again-does")),
        pair("deliveries resend", tr("admin-help-send-again-does")),
        pair("parked resolve", tr("admin-help-mark-resolved-does")),
        tr("admin-help-audited").to_owned(),
        tr("admin-help-left-alone").to_owned(),
        tr("admin-help-notices").to_owned(),
    ]
    .join("\n\n")
}

fn pair(label: &str, explanation: &str) -> String {
    format!("{label}\n  {explanation}")
}

fn action(command: &str, label: &str, explanation: &str) -> String {
    pair(&format!("{command} ({label})"), explanation)
}
