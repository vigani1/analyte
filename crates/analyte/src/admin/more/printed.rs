//! Renders the page's order and delivery list facts in the terminal.
use super::page::{DeliveryRow, List, OrderRow};
use crate::admin::command::live::Lines;
use crate::admin::view::{Tab, format};
use analyte_i18n::{message as tr_args, text as tr};

pub(super) fn orders(page: List<OrderRow>, paused: bool) -> Lines {
    let mut lines = header(Tab::MachineOrders, &page);
    if paused {
        lines.push(format::restore_paused());
        lines.push(format::restore_advice());
    }
    for row in page.rows {
        lines.hover(&row.order, &row.order_exact);
        lines.pair(
            tr("admin-last-change"),
            format!("{} ({})", row.when.shown, row.when.exact),
        );
        if let Some(sample) = row.sample {
            lines.pair(tr("admin-sample"), sample);
        }
        lines.pair(format::machine(), row.machine);
        lines.extend(row.model);
        if let Some(tests) = row.tests {
            lines.pair(tr("admin-tests"), tests);
        } else {
            lines.pair(tr("admin-tests"), format::not_recorded());
        }
        lines.hover(row.status.word, &row.status.exact);
        lines.extend(row.status.note);
    }
    cursor(&mut lines, page.next.as_ref());
    lines
}

pub(super) fn deliveries(page: List<DeliveryRow>) -> Lines {
    let mut lines = header(Tab::Deliveries, &page);
    for row in page.rows {
        lines.hover(row.outcome.word, &row.outcome.exact);
        lines.push(row.position);
        if let Some(queued) = row.queued {
            lines.pair(
                tr("admin-queued"),
                format!("{} ({})", queued.shown, queued.exact),
            );
        } else {
            lines.pair(tr("admin-queued"), format::not_recorded());
        }
        if let Some((_, all)) = row.sample {
            lines.pair(tr("admin-sample"), all);
        }
        if let Some(kind) = row.kind {
            lines.push(kind);
        }
        if let Some(machine) = row.from {
            lines.pair(tr("admin-from"), machine);
        }
        lines.pair(tr("admin-to"), row.to);
        if let Some(results) = row.results {
            lines.pair(tr("admin-results"), results);
        }
    }
    cursor(&mut lines, page.next.as_ref());
    lines
}

fn header<Row>(tab: Tab, page: &List<Row>) -> Lines {
    let mut lines = Lines::default();
    lines.push(tab.label());
    for chip in &page.chips {
        let label = if chip.current {
            format!("[{}]", chip.label)
        } else {
            chip.label.to_owned()
        };
        lines.pair(&label, chip.count);
    }
    if let Some(empty) = &page.empty {
        lines.push(empty.title);
        lines.push(empty.text);
    }
    lines
}

fn cursor(lines: &mut Lines, next: Option<&(i64, String)>) {
    if let Some((after, _)) = next {
        lines.push(tr_args(
            "cli-next-list-after",
            [("after", after.to_string().into())],
        ));
    }
}
