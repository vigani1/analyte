//! Serves Machine orders (GET /orders): the All, Unknown and Cancelled filters with their counts, then one row per order Analyte sent to a machine with its four separate states.
use super::next_href;
use super::page::{List, Look, OrderRow, Orders};
use crate::admin::command::{
    self,
    live::Lines,
    pages::{audit, with_store},
};
use crate::admin::error::CommandError;
use crate::admin::server::sessions::Session;
use crate::admin::view::list::{Empty, PAGE, cursor_value, one_page};
use crate::admin::view::{Tab, format, frame::Frame, report::Chip};
use crate::admin::{Error, server::Context};
use crate::deadline;
use crate::installation::config::Program;
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{Identifier, OrderState};
use analyte_store::{CachedOrder, Handle, MachineOrder, MachineOrderFilter};
use askama::Template as _;
use axum::{
    Extension,
    extract::{Query, State},
    response::Response,
};
use jiff::Timestamp;
use serde::Deserialize;
use std::sync::Arc;

/// Which orders the list shows; the sidebar's link opens them all.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OrderShow {
    /// Every machine order.
    #[default]
    #[value(help = tr("admin-all"))]
    All,
    /// Orders whose outcome is unknown: check the machine.
    #[value(help = tr("admin-unknown"))]
    Unknown,
    /// Orders the lab app cancelled and the machine confirmed.
    #[value(help = tr("admin-cancelled"))]
    Cancelled,
}

impl OrderShow {
    const fn state(self) -> Option<OrderState> {
        match self {
            Self::All => None,
            Self::Unknown => Some(OrderState::Uncertain),
            Self::Cancelled => Some(OrderState::CancelConfirmed),
        }
    }

    const fn href(self) -> &'static str {
        match self {
            Self::All => "/orders",
            Self::Unknown => "/orders?show=unknown",
            Self::Cancelled => "/orders?show=cancelled",
        }
    }
}

/// GET /orders's query: the filter and the cursor of the page.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::admin) struct OrdersQuery {
    #[serde(default)]
    show: OrderShow,
    #[serde(default, deserialize_with = "cursor_value")]
    after: u64,
}

/// What GET /orders reads in one store request.
struct Read {
    paused: bool,
    counts: Vec<(OrderState, u64)>,
    orders: Vec<(MachineOrder, Option<CachedOrder>)>,
    more: bool,
}

pub(in crate::admin) async fn orders(
    State(state): State<Arc<Context>>,
    Query(query): Query<OrdersQuery>,
    session: Option<Extension<Arc<Session>>>,
) -> Response {
    let show = query.show;
    super::show(
        &state,
        session.as_ref(),
        Tab::MachineOrders,
        read(&state.store, show, query.after, None),
        |read, session, now| {
            Orders {
                frame: Frame::new(
                    &state,
                    Tab::MachineOrders,
                    Tab::MachineOrders.label(),
                    None,
                    session,
                    now,
                ),
                paused: read.paused,
                list: list(show, &read, now, |machine| {
                    state.machine_model(machine).map(str::to_owned)
                }),
            }
            .render()
        },
    )
    .await
}

/// Prints the bounded order list and records the local operator before revealing sample IDs.
/// # Errors
/// Reports store, audit, cursor and output failures.
pub async fn print_orders(
    program: &Program,
    actor: Identifier,
    after: u64,
    machine: Option<Identifier>,
    show: OrderShow,
) -> Result<(), Error> {
    order_lines(program, actor, after, machine, show)
        .await?
        .print()
}

pub(in crate::admin) async fn order_lines(
    program: &Program,
    actor: Identifier,
    after: u64,
    machine: Option<Identifier>,
    show: OrderShow,
) -> Result<Lines, Error> {
    let read = with_store(program, async |store| {
        let rows = read(store, show, after, machine).await?;
        audit(
            store,
            actor,
            "orders-list",
            "operator inspected machine orders",
        )
        .await?;
        Ok(rows)
    })
    .await?;
    let models = command::models(program);
    let list = list(show, &read, Timestamp::now(), |id| models.get(id).cloned());
    Ok(super::printed::orders(list, read.paused))
}

async fn read(
    store: &Handle,
    show: OrderShow,
    after: u64,
    machine: Option<Identifier>,
) -> Result<Read, Error> {
    let after = i64::try_from(after)?;
    Ok(store
        .read::<_, CommandError>(deadline()?, move |s| {
            let filter = |after| MachineOrderFilter {
                after,
                machine: machine.clone(),
                state: show.state(),
            };
            let (orders, more) = one_page::<_, CommandError>(
                s.machine_orders_up_to(&filter(after), PAGE + 1)?,
                PAGE,
                |last| Ok(!s.machine_orders_up_to(&filter(last.id), 1)?.is_empty()),
            )?;
            let orders = orders
                .into_iter()
                .map(|order| {
                    let cached = s.cached_order(&order.key.destination, &order.key.order)?;
                    Ok::<_, CommandError>((order, cached))
                })
                .collect::<Result<_, _>>()?;
            Ok(Read {
                paused: s.restore_unreconciled()?,
                counts: s.machine_order_counts_for(machine.as_ref())?,
                orders,
                more,
            })
        })
        .await?)
}

fn list(
    show: OrderShow,
    read: &Read,
    now: Timestamp,
    model: impl Fn(&str) -> Option<String>,
) -> List<OrderRow> {
    let count = |wanted: Option<OrderState>| -> u64 {
        read.counts
            .iter()
            .filter(|(state, _)| wanted.is_none_or(|wanted| *state == wanted))
            .map(|&(_, count)| count)
            .sum()
    };
    let chips = [
        (OrderShow::All, tr("admin-all")),
        (OrderShow::Unknown, tr("admin-unknown")),
        (OrderShow::Cancelled, tr("admin-cancelled")),
    ]
    .into_iter()
    .map(|(filter, label)| Chip {
        href: filter.href(),
        label,
        count: count(filter.state()),
        current: filter == show,
    })
    .collect();
    let next = read
        .orders
        .last()
        .filter(|_| read.more)
        .map(|(last, _)| (last.id, next_href(show.href(), last.id)));
    let empty = read
        .orders
        .is_empty()
        .then(|| empty(show, count(show.state())));
    List {
        chips,
        rows: read
            .orders
            .iter()
            .map(|(order, cached)| {
                row(
                    order,
                    cached.as_ref(),
                    now,
                    model(order.key.machine.as_str()),
                )
            })
            .collect(),
        empty,
        next,
    }
}

/// What a filter with nothing on this page says.
fn empty(show: OrderShow, shown: u64) -> Empty {
    if shown > 0 {
        return Empty {
            good: false,
            title: tr("admin-no-more-orders"),
            text: tr("admin-this-page-is-past-the-last-order"),
            link: Some((OrderShow::All.href(), format::first_page().into())),
        };
    }
    match show {
        OrderShow::All => Empty {
            good: false,
            title: tr("admin-no-orders-yet"),
            text: tr("admin-orders-analyte-sends-from-a-lab-app-to-a"),
            link: None,
        },
        OrderShow::Unknown => Empty {
            good: false,
            title: tr("admin-no-order-with-an-unknown-outcome"),
            text: tr("admin-every-order-sent-to-a-machine-has-a-known"),
            link: Some((OrderShow::All.href(), tr("admin-show-all-orders").into())),
        },
        OrderShow::Cancelled => Empty {
            good: false,
            title: tr("admin-no-cancelled-order"),
            text: tr("admin-no-order-was-cancelled-by-the-lab-app-and"),
            link: Some((OrderShow::All.href(), tr("admin-show-all-orders").into())),
        },
    }
}

/// One order's row: Analyte's own number, its lab app and the version sent
/// stay on hover; test codes never leave the store.
fn row(
    order: &MachineOrder,
    cached: Option<&CachedOrder>,
    now: Timestamp,
    model: Option<String>,
) -> OrderRow {
    let first = order.items.first();
    let machine_cancelled = order
        .items
        .iter()
        .any(analyte_store::MachineOrderItem::analyzer_cancelled);
    let link = if machine_cancelled {
        Some((
            Tab::CancelledByMachine.href().to_owned(),
            tr("admin-review"),
        ))
    } else {
        first.map(|item| {
            (
                format::order_item_href(order.id, item.index),
                tr("admin-details"),
            )
        })
    };
    let mut status = look(order.state, &order.source_code);
    // The order's own state can read "Accepted" while the machine later
    // cancelled part of it; say so beside the Review link.
    if machine_cancelled && status.note.is_none() {
        status.note = Some(tr("admin-the-machine-cancelled-part-of-this-order").to_owned());
    }
    OrderRow {
        when: format::moment_unix(order.updated_at, now),
        order: order.key.order.as_str().to_owned(),
        order_exact: tr_args(
            "admin-lab-app-order-version-sent-machine-order",
            [
                (
                    "destination",
                    (order.key.destination.as_str()).to_string().into(),
                ),
                ("version", (order.version).to_string().into()),
                ("id", (order.id).to_string().into()),
            ],
        ),
        sample: cached.map(|cached| cached.sample.as_str().to_owned()),
        machine: order.key.machine.as_str().to_owned(),
        model,
        tests: tests(order),
        status,
        link,
    }
}

/// How many tests an order sent, counted over its items; none when an older
/// version did not record which tests an item covered. Never the tests.
pub(super) fn tests(order: &MachineOrder) -> Option<usize> {
    if order.items.is_empty() {
        return None;
    }
    order.items.iter().try_fold(0_usize, |sum, item| {
        item.coverage_known
            .then(|| sum.saturating_add(item.tests.len()))
    })
}

/// An order or item state as a status, as every page shows it
/// ([`format::order_look`]): the stored state on hover and, when the outcome
/// is unknown or the machine rejected it, what was recorded.
pub(super) fn look(state: OrderState, recorded: &analyte_model::SourceText) -> Look {
    let look = format::order_look(state);
    Look {
        tone: look.tone,
        icon: look.icon,
        word: look.word,
        exact: state.to_string(),
        note: matches!(state, OrderState::Uncertain | OrderState::Rejected).then(|| {
            tr_args(
                "admin-order-recorded",
                [("recorded", recorded.as_str().into())],
            )
        }),
    }
}
