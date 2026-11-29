//! Formats the machine detail's shared facts for the terminal.
use super::page::{Detail, Message};
use crate::admin::command::live::Lines;
use crate::admin::view::{Tab, format};
use crate::operator::captures::checklist;
use analyte_i18n::{message as tr_args, text as tr};

pub(super) fn detail(page: Detail) -> Lines {
    let mut lines = Lines::default();
    lines.push(page.head.title);
    if let Some(status) = page.head.status {
        lines.hover(&status.word, &status.exact);
    }
    if let Some(lede) = page.head.lede {
        lines.push(lede.plain());
    }
    for notice in page.notices {
        lines.pair(&notice.title, notice.text);
    }
    if let Some(warning) = page.software.warning {
        lines.pair(
            tr("admin-check-the-machine-s-software-version"),
            warning.text,
        );
        lines.pair(tr("admin-first-seen"), warning.first_seen);
    }
    if let Some(todo) = page.todo {
        lines.push(todo.text);
    }
    if let Some(items) = page.recording_checklist {
        lines.push(checklist::title());
        lines.extend(items.into_iter().map(|item| format!("- {item}")));
    }
    lines.push(Tab::Setup.label());
    lines.facts(&page.facts);
    lines.facts(&page.software.facts);
    if !page.software.history.is_empty() {
        lines.push(tr("admin-software-confirmation-history"));
        lines.extend(page.software.history);
    }
    if page.software.older {
        lines.push(tr("admin-older-software-confirmations-kept"));
    }
    if let Some(rules) = page.rules {
        lines.push(tr("admin-accepted-differences-from-the-standard"));
        if rules.is_empty() {
            lines.push(tr(
                "admin-none-its-settings-switch-on-no-difference-from-the",
            ));
        }
        for rule in rules {
            lines.hover(rule.words, rule.meaning);
        }
        lines.extend(page.declarations);
    }
    lines.push(tr("admin-recent-messages-received"));
    lines.extend(page.recent_note);
    if page.recent.is_empty() {
        lines.push(format::nothing_received_yet());
    }
    for message in page.recent {
        recent(&mut lines, message);
    }
    lines.extend(page.support);
    lines
}

fn recent(lines: &mut Lines, message: Message) {
    lines.time(&message.when);
    if let Some((_, all)) = message.sample {
        lines.pair(tr("admin-sample"), all);
    }
    lines.hover(&message.reading.word, &message.reading.exact);
    if let Some(review) = message.review {
        lines.push(tr_args(
            "cli-command",
            [(
                "command",
                format!("analyte parked show {}", review.id).into(),
            )],
        ));
    }
    if let Some(delivery) = message.delivery {
        lines.hover(&delivery.words, &delivery.exact);
    } else {
        lines.push(message.no_delivery);
    }
}
