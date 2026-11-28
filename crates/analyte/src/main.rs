//! Runs the foreground service and protected operator command line.
#![forbid(unsafe_code)]
use analyte::runtime::Error;
use analyte::{
    installation::{config::Program, program_file},
    runtime::service,
};
use analyte_i18n::{message as tr_args, text as tr};
use analyte_model::{Identifier, Reason};
use analyte_store::{Audit, Handle, MeasurementDecision, ParkedFilter};
use clap::{Parser, Subcommand};
use std::{
    io::Write as _,
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};

use analyte::runtime::{DeliveryCommandError, ParkedCommandError};

#[cfg(test)]
mod cli_tests;
mod review_help;

/// Allows backup execution plus queue and response overhead.
const BACKUP_REQUEST_BUDGET: Duration = Duration::from_secs(30);
/// Leaves five seconds of the request budget for host overhead.
const BACKUP_WORK_BUDGET: Duration = Duration::from_secs(25);

#[derive(Parser)]
#[command(version, about = tr("cli-about"))]
struct Cli {
    /// Program file for operator commands. Without it: the file named by
    /// ANALYTE_CONFIG; else analyte.toml in the current folder, if there is
    /// one; else the installed program file (Windows:
    /// %ProgramData%\Analyte\config\analyte.toml; Linux:
    /// /etc/analyte/analyte.toml), if there is one. A file found this way is
    /// named on standard error.
    #[arg(help = tr("cli-help-main-cli-config"))]
    #[expect(
        clippy::doc_markdown,
        reason = "clap prints this comment as --help, where backticks would show"
    )]
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    /// Explicit local operator identity, recorded in the audit trail; it may
    /// not begin like an admin page sign-in's (`admin-session-`, `windows:`).
    #[arg(help = tr("cli-help-main-cli-actor"))]
    #[arg(long, global = true, value_parser = analyte::admin::command_line_actor)]
    actor: Option<Identifier>,
    #[arg(long, global = true, help = tr("cli-lang-help"))]
    lang: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Retries exhausted alert events with their original identities and bytes.
    #[command(about = tr("cli-help-main-command-retry-alerts"))]
    RetryAlerts {
        #[arg(value_parser = Identifier::new)]
        endpoint: Identifier,
        #[arg(long)]
        reason: String,
    },
    /// Recorded conversations (ADR 0009, ADR 0034): list them, or copy one to
    /// a folder. They contain patient data; both are audited.
    #[command(about = tr("cli-help-main-command-captures"))]
    Captures {
        #[command(subcommand)]
        command: analyte::operator::captures::Command,
    },
    /// Places or releases an indefinite retention hold.
    #[command(about = tr("cli-help-main-command-holds"))]
    Holds {
        #[command(subcommand)]
        command: analyte::operator::holds::Command,
    },
    /// The admin page's key.
    #[command(about = tr("cli-help-main-command-admin"))]
    Admin {
        #[command(subcommand)]
        command: Admin,
    },
    /// Lists, adds, sets up, tests and removes machines through the Setup
    /// page's own checks; changes apply after a restart.
    #[command(about = tr("cli-help-main-command-machines"))]
    Machines {
        // Boxed: its setup choices are much larger than every other command.
        #[command(subcommand)]
        command: Box<analyte::admin::Machines>,
    },
    /// Lists, adds, changes and removes lab apps and stores their keys
    /// through the Lab apps page's own checks; changes apply after a restart.
    #[command(about = tr("cli-help-main-command-lab-apps"))]
    LabApps {
        #[command(subcommand)]
        command: analyte::admin::LabApps,
    },
    /// Machine orders: list, cancelled by a machine, reconcile, resume after a restore.
    #[command(about = tr("cli-help-main-command-orders"))]
    Orders {
        #[command(subcommand)]
        command: analyte::orders::Command,
    },
    /// Checks a program file and lists each machine's settings version and evidence level.
    #[command(about = tr("cli-help-main-command-check-config"))]
    CheckConfig { file: PathBuf },
    /// Runs the engine in this window until Ctrl+C (the service uses `service run`).
    #[command(about = tr("cli-help-main-command-run"))]
    Run {
        file: Option<PathBuf>,
        /// Hard process deadline after shutdown begins.
        #[arg(help = tr("cli-help-main-command-run-shutdown-timeout-secs"))]
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(30..=300))]
        shutdown_timeout_secs: u64,
    },
    /// Entry point for the Windows service; start it with Start-Service Analyte.
    #[command(about = tr("cli-help-main-command-service"))]
    #[cfg(windows)]
    Service {
        #[command(subcommand)]
        command: ServiceCommand,
    },
    /// Technical health lines for support: alerts, queues, last data per machine.
    #[command(about = tr("cli-help-main-command-status"))]
    Status { file: PathBuf },
    /// Needs review: items Analyte kept but could not process. `review` and
    /// `parked` are the same command.
    #[command(about = tr("cli-help-main-command-parked"))]
    #[command(visible_alias = "review")]
    Parked {
        #[command(subcommand)]
        command: Parked,
    },
    /// Inspects stored readings or reprocesses one stored message.
    #[command(about = tr("cli-help-main-command-receipts"))]
    Receipts {
        #[command(subcommand)]
        command: Receipts,
    },
    /// Deliveries to lab apps: list, send again.
    #[command(about = tr("cli-help-main-command-deliveries"))]
    Deliveries {
        #[command(subcommand)]
        command: Deliveries,
    },
    /// Restores the store from a verified backup; order sending stays paused until reconciled.
    #[command(about = tr("cli-help-main-command-restore"))]
    Restore {
        #[arg(long)]
        from: PathBuf,
        #[arg(long)]
        reason: String,
    },
    /// Writes a verified backup of the store to a file.
    #[command(about = tr("cli-help-main-command-backup"))]
    Backup { target: PathBuf },
    #[command(flatten)]
    Pages(analyte::admin::command::Command),
    /// Prints a script that completes analyte's commands in `shell`.
    /// PowerShell: analyte completions powershell | Out-String | Invoke-Expression
    #[command(about = tr("cli-help-main-command-completions"))]
    Completions {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand)]
enum Admin {
    /// Replaces the protected admin credential and prints it once.
    #[command(about = tr("cli-help-main-admin-token"))]
    Token {
        #[arg(long, required = true)]
        rotate: bool,
    },
}

#[cfg(windows)]
#[derive(Subcommand)]
enum ServiceCommand {
    Run {
        #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(30..=300))]
        shutdown_timeout_secs: u64,
    },
}

#[derive(Subcommand)]
enum Parked {
    /// Show the protected result comparison and its confirmation snapshot.
    #[command(about = tr("cli-help-main-parked-compare"))]
    Compare {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
    },
    /// List missing-sample suggestions for one page of open items.
    #[command(about = tr("cli-help-main-parked-suggestions"))]
    Suggestions {
        #[arg(help = tr("cli-help-main-parked-list-after"))]
        #[arg(long, default_value_t = 0)]
        after: i64,
    },
    /// Confirm a displayed measurement comparison.
    #[command(about = tr("cli-help-main-parked-decide"), after_long_help = review_help::choices())]
    Decide {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
        #[arg(value_enum, help = tr("cli-help-main-parked-decision"))]
        decision: MeasurementChoice,
        #[arg(long, help = tr("cli-help-main-parked-snapshot"))]
        snapshot: String,
        #[arg(long, help = tr("cli-help-main-parked-reason"))]
        reason: String,
    },
    #[command(about = tr("cli-help-main-parked-explain"))]
    Explain,
    #[command(about = tr("cli-help-main-parked-list"))]
    List {
        /// Continue after the last ID of a previous bounded page.
        #[arg(help = tr("cli-help-main-parked-list-after"))]
        #[arg(long, default_value_t = 0)]
        after: i64,
        #[arg(long, conflicts_with = "resolved", help = tr("cli-help-main-parked-open"))]
        open: bool,
        #[arg(long, help = tr("cli-help-main-parked-resolved"))]
        resolved: bool,
    },
    #[command(about = tr("cli-help-main-parked-show"))]
    Show {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
        #[arg(long, default_value_t = 0, help = tr("cli-help-main-parked-show-after"))]
        after: u64,
    },
    #[command(about = tr("cli-help-main-parked-raw"))]
    Raw {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
        #[command(flatten)]
        request: analyte::admin::RawRequestArgs,
    },
    #[command(about = tr("cli-help-main-parked-reprocess"))]
    Reprocess {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
        #[arg(long, help = tr("cli-help-main-parked-reason"))]
        reason: String,
    },
    #[command(about = tr("cli-help-main-parked-resolve"))]
    Resolve {
        #[arg(help = tr("cli-help-main-parked-id"))]
        id: i64,
        #[arg(long, help = tr("cli-help-main-parked-reason"))]
        reason: String,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum MeasurementChoice {
    #[value(help = tr("admin-help-case-resend-text"))]
    Resend,
    #[value(help = tr("admin-help-case-rerun-text"))]
    Rerun,
    #[value(help = tr("admin-help-case-correction-text"))]
    Correction,
    #[value(help = tr("cli-help-main-parked-supersede"))]
    Supersede,
}

#[derive(Subcommand)]
enum Receipts {
    #[command(about = tr("cli-help-receipt-reading"))]
    Reading {
        #[arg(value_parser = receipt_id, help = tr("cli-help-receipt-reading-id"))]
        id: analyte_model::ReceiptId,
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(i64).range(1..), help = tr("cli-help-receipt-reading-version"))]
        version: i64,
    },
    Reprocess {
        #[arg(value_parser = receipt_id)]
        id: analyte_model::ReceiptId,
        #[arg(long)]
        reason: String,
    },
}
#[derive(Subcommand)]
enum Deliveries {
    List {
        #[arg(long, default_value_t = 0)]
        after: i64,
        #[arg(long)]
        reason: String,
    },
    Resend {
        #[arg(value_parser = delivery_id)]
        id: analyte_model::DeliveryId,
        #[arg(long)]
        reason: String,
    },
}
fn receipt_id(value: &str) -> Result<analyte_model::ReceiptId, String> {
    uuid::Uuid::parse_str(value)
        .map_err(|e| e.to_string())?
        .try_into()
        .map_err(|e: analyte_model::InvalidUuid| e.to_string())
}
fn delivery_id(value: &str) -> Result<analyte_model::DeliveryId, String> {
    uuid::Uuid::parse_str(value)
        .map_err(|e| e.to_string())?
        .try_into()
        .map_err(|e: analyte_model::InvalidUuid| e.to_string())
}
fn required_actor(actor: Option<Identifier>) -> Result<Identifier, Error> {
    actor.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            tr("cli-actor-is-required-for-recovery-commands"),
        )
        .into()
    })
}
/// Test builds only: `ANALYTE_TEST_ASTM_PAUSE_MARKER` makes the real program pause after
/// storing an ASTM frame and before its ACK, so a test can hard-kill it there.
#[cfg(feature = "test-hooks")]
fn astm_pause_for_test(
    mut program: Program,
) -> Result<(Program, Option<analyte::runtime::test_hooks::Control>), Error> {
    let pause = std::env::var_os("ANALYTE_TEST_ASTM_PAUSE_MARKER")
        .map(|marker| program.pause_astm_committed_with_marker(marker.into()))
        .transpose()?;
    Ok((program, pause))
}

async fn recover(
    config: &std::path::Path,
    actor: Identifier,
    target: analyte::operator::recovery::ReprocessTarget,
    reason: String,
) -> Result<(), Error> {
    let reason = Reason::new(&reason)?;
    let program = Program::load(config)?;
    let mut store = analyte::open_system_store(&program).await?;
    let result =
        analyte::operator::recovery::reprocess(&store, &program, target, actor, reason).await;
    store.shutdown(analyte::deadline()?).await?;
    let commit = result?;
    analyte::operator::display::line(&tr_args(
        "cli-interpretation-recorded-decisions-inspect-parked-items-for-failures",
        [
            ("version", (commit.version).to_string().into()),
            (
                "outcomes",
                (analyte::operator::display::list(&commit.outcomes))
                    .to_string()
                    .into(),
            ),
        ],
    ))?;
    Ok(())
}

fn main() -> Result<ExitCode, Error> {
    let arguments: Vec<_> = std::env::args_os().collect();
    let explicit = language_argument(&arguments);
    analyte_i18n::Language::command_line(explicit).sync_scope(|| run(Cli::parse_from(arguments)))
}

// Select the catalog before Clap renders help or a diagnostic. Clap still
// owns validation, including missing and duplicate option values.
fn language_argument(arguments: &[std::ffi::OsString]) -> Option<&str> {
    let mut arguments = arguments.iter().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("--") => break,
            Some("--lang") => return arguments.next().and_then(|value| value.to_str()),
            Some(argument) if argument.starts_with("--lang=") => {
                return argument.strip_prefix("--lang=");
            }
            Some(_) | None => {}
        }
    }
    None
}

fn run(cli: Cli) -> Result<ExitCode, Error> {
    let language = analyte_i18n::Language::command_line(cli.lang.as_deref());
    if let Command::Completions { shell } = cli.command {
        let mut command = <Cli as clap::CommandFactory>::command();
        clap_complete::generate(shell, &mut command, "analyte", &mut std::io::stdout());
        return Ok(ExitCode::SUCCESS);
    }
    #[cfg(windows)]
    if let Command::Service {
        command: ServiceCommand::Run {
            shutdown_timeout_secs,
        },
    } = &cli.command
    {
        return analyte::runtime::windows_service::run(
            program_file::locate(cli.config)?.path,
            Duration::from_secs(*shutdown_timeout_secs),
        )
        .map(|()| ExitCode::SUCCESS);
    }
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init()
        .map_err(Error::Tracing)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let Cli {
        config,
        actor,
        command,
        lang,
    } = cli;
    // `overview` and `doctor` say how things are in their exit code.
    if let Command::Pages(pages) = command {
        let actor = if matches!(
            pages,
            analyte::admin::command::Command::ConfirmSoftware { .. }
                | analyte::admin::command::Command::OrderItem { .. }
        ) {
            required_actor(actor)?
        } else {
            actor.map_or_else(|| Identifier::new("local-operator"), Ok)?
        };
        let config = program_file(config)?;
        let doctor = matches!(pages, analyte::admin::command::Command::Doctor { .. });
        let result =
            runtime.block_on(language.scope(analyte::admin::command::run(&config, actor, pages)));
        if doctor {
            // A timed-out read-only probe can still be in an OS call.
            // Return the reported exit code without joining it at process exit.
            runtime.shutdown_background();
        }
        return Ok(result?);
    }
    // The setup commands print their own "Fix this" line and end with their
    // own exit code (0 done, 1 refused, 3 partly done, 4 test saw no data).
    if let Command::Machines { command } = command {
        let config = program_file(config)?;
        let outcome = runtime
            .block_on(language.scope(analyte::admin::run_machines(&config, actor, *command)));
        return Ok(outcome.into());
    }
    if let Command::LabApps { command } = command {
        let config = program_file(config)?;
        let outcome =
            runtime.block_on(language.scope(analyte::admin::run_lab_apps(&config, actor, command)));
        return Ok(outcome.into());
    }
    runtime.block_on(language.scope(execute(Cli {
        config,
        actor,
        command,
        lang,
    })))
}

/// The program file this command reads: `--config`, or the one
/// [`program_file::locate`] finds, named on standard error so standard output
/// stays as the command writes it.
fn program_file(explicit: Option<PathBuf>) -> Result<PathBuf, Error> {
    let found = program_file::locate(explicit)?;
    if found.source != program_file::Source::Explicit {
        writeln!(
            std::io::stderr().lock(),
            "{}",
            tr_args(
                "cli-using",
                [
                    ("path", (found.path.display()).to_string().into()),
                    ("describe", (found.source.describe()).to_string().into())
                ]
            )
        )?;
    }
    Ok(found.path)
}

async fn execute(cli: Cli) -> Result<ExitCode, Error> {
    let actor = cli
        .actor
        .clone()
        .unwrap_or(Identifier::new("local-operator")?);
    let explicit = cli.config;
    let config = || program_file(explicit.clone());
    let done = match cli.command {
        Command::RetryAlerts { endpoint, reason } => analyte::operator::alert_recovery::retry(
            &Program::load(&config()?)?,
            required_actor(cli.actor)?,
            endpoint,
            Reason::new(&reason)?,
        )
        .await
        .map_err(Into::into),
        Command::Captures { command } => captures(&config()?, cli.actor, command).await,
        Command::Holds { command } => analyte::operator::holds::run(
            &Program::load(&config()?)?,
            required_actor(cli.actor)?,
            command,
        )
        .await
        .map_err(Into::into),
        Command::Admin {
            command: Admin::Token { rotate: _ },
        } => {
            let program = Program::load(&config()?)?;
            let directory = program.data_directory().to_owned();
            let token =
                tokio::task::spawn_blocking(move || analyte::admin::rotate_token(&directory))
                    .await??;
            analyte::operator::display::line(&token)?;
            Ok(())
        }
        #[cfg(windows)]
        Command::Service {
            command: ServiceCommand::Run {
                shutdown_timeout_secs,
            },
        } => Err(service_dispatch_error(shutdown_timeout_secs)),
        Command::Orders { command } => {
            analyte::orders::run(&Program::load(&config()?)?, actor, command)
                .await
                .map_err(Into::into)
        }
        Command::CheckConfig { file } => check_config(&file),
        Command::Run {
            file,
            shutdown_timeout_secs,
        } => {
            let program = Program::load(&file.map_or_else(config, Ok)?)?;
            #[cfg(feature = "test-hooks")]
            let (program, _pause) = astm_pause_for_test(program)?;
            service::run_bounded(program, Duration::from_secs(shutdown_timeout_secs)).await
        }
        Command::Status { file } => analyte::operator::status::print(&Program::load(&file)?)
            .await
            .map_err(Into::into),
        Command::Parked { command } => parked(explicit, actor, cli.actor, command).await,
        Command::Receipts {
            command: Receipts::Reading { id, version },
        } => analyte::admin::print_reading(&Program::load(&config()?)?, id, version)
            .await
            .map_err(Into::into),
        Command::Receipts {
            command: Receipts::Reprocess { id, reason },
        } => {
            recover(
                &config()?,
                required_actor(cli.actor)?,
                analyte::operator::recovery::ReprocessTarget::Receipt(id),
                reason,
            )
            .await
        }
        Command::Deliveries { command } => deliveries(&config()?, cli.actor, command).await,
        Command::Restore { from, reason } => restore(&config()?, actor, from, &reason).await,
        Command::Backup { target } => backup(&config()?, target).await,
        Command::Pages(_)
        | Command::Completions { .. }
        | Command::Machines { .. }
        | Command::LabApps { .. } => {
            Err(std::io::Error::other(tr("cli-dispatched-in-main")).into())
        }
    };
    done.map(|()| ExitCode::SUCCESS)
}

#[cfg(windows)]
fn service_dispatch_error(seconds: u64) -> Error {
    std::io::Error::other(tr_args(
        "cli-scm-dispatch-was-not-selected",
        [("shutdown-timeout-secs", seconds.to_string().into())],
    ))
    .into()
}

async fn parked(
    explicit: Option<PathBuf>,
    actor: Identifier,
    given_actor: Option<Identifier>,
    command: Parked,
) -> Result<(), Error> {
    use analyte::operator::recovery::{self, measurement};

    let load = || Program::load(&program_file(explicit.clone())?).map_err(Error::from);
    match command {
        Parked::Explain => Ok(analyte::operator::display::line(&review_help::choices())?),
        Parked::Show { id, after } => {
            Ok(analyte::admin::print_parked(&load()?, actor, id, after).await?)
        }
        Parked::Raw { id, request } => {
            Ok(
                analyte::admin::print_raw(&load()?, id, required_actor(given_actor)?, request)
                    .await?,
            )
        }
        Parked::Reprocess { id, reason } => {
            recover(
                &program_file(explicit)?,
                required_actor(given_actor)?,
                recovery::ReprocessTarget::Parked(id),
                reason,
            )
            .await
        }
        Parked::Resolve { id, reason } => {
            with_review_store(&load()?, async move |store| {
                Ok(recovery::resolve(store, id, actor, Reason::new(&reason)?).await?)
            })
            .await
        }
        Parked::List {
            after,
            open,
            resolved,
        } => {
            let filter = if open {
                Some(ParkedFilter::Open)
            } else if resolved {
                Some(ParkedFilter::Resolved)
            } else {
                None
            };
            with_review_store(&load()?, async move |store| {
                parked_list(store, actor, after, filter).await
            })
            .await
        }
        Parked::Compare { id } => {
            with_review_store(&load()?, async move |store| {
                print_measurement(id, measurement::review(store, id, actor).await?)
            })
            .await
        }
        Parked::Suggestions { after } => {
            with_review_store(&load()?, async move |store| {
                measurement_suggestions(store, after, &actor).await
            })
            .await
        }
        Parked::Decide {
            id,
            decision,
            snapshot,
            reason,
        } => {
            let program = load()?;
            let decision = match decision {
                MeasurementChoice::Resend => MeasurementDecision::Resend,
                MeasurementChoice::Rerun => MeasurementDecision::Rerun,
                MeasurementChoice::Correction => MeasurementDecision::Correction,
                MeasurementChoice::Supersede => MeasurementDecision::Supersede,
            };
            with_review_store(&program, async |store| {
                measurement::decide(
                    store,
                    Some(&program),
                    id,
                    snapshot,
                    decision,
                    actor,
                    &reason,
                )
                .await
                .map_err(Error::from)
            })
            .await
        }
    }
}

/// Owns the worker for the duration of one bounded Needs review operation.
async fn with_review_store(
    program: &Program,
    work: impl AsyncFnOnce(&Handle) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut store = analyte::open_system_store(program).await?;
    let result = work(&store).await;
    store.shutdown(analyte::deadline()?).await?;
    result
}

async fn parked_list(
    store: &Handle,
    actor: Identifier,
    after: i64,
    filter: Option<ParkedFilter>,
) -> Result<(), Error> {
    use analyte::operator::display::{line, optional_text};

    let audit = Audit {
        actor,
        action: Identifier::new("parked-list")?,
        targets: Vec::new(),
        time: jiff::Timestamp::now().as_second(),
        reason: Reason::new("operator inspected parked list")?,
    };
    let (rows, next) = store
        .request::<_, ParkedCommandError>(analyte::deadline()?, move |store| {
            store.audit(&audit)?;
            let list = |after| match filter {
                Some(filter) => store.parked_filtered(after, filter),
                None => store.parked(after),
            };
            let rows = list(after)?;
            let next = match rows.last() {
                Some(row) if !list(row.id)?.is_empty() => Some(row.id),
                Some(_) | None => None,
            };
            Ok((rows, next))
        })
        .await?;
    for row in rows {
        line(&tr_args(
            "cli-resolution",
            [
                ("id", row.id.to_string().into()),
                ("evidence", row.evidence.into()),
                ("as-deref", optional_text(row.resolution.as_deref()).into()),
            ],
        ))?;
    }
    if let Some(next) = next {
        let options = format!("--after {next}");
        line(&tr_args(
            "cli-continue-with-options",
            [("options", options.into())],
        ))?;
    }
    Ok(())
}

fn print_measurement(
    id: i64,
    review: Option<analyte_store::MeasurementReview>,
) -> Result<(), Error> {
    #[derive(serde::Serialize)]
    struct Output {
        item: i64,
        comparison: analyte_store::MeasurementReview,
    }
    let text = match review {
        Some(comparison) => serde_json::to_string_pretty(&Output {
            item: id,
            comparison,
        })
        .map_err(analyte::operator::Error::from)?,
        None => tr_args(
            "cli-item-has-no-eligible-measurement-comparison",
            [("id", (id).to_string().into())],
        ),
    };
    Ok(analyte::operator::display::line(&text)?)
}

async fn measurement_suggestions(
    store: &Handle,
    after: i64,
    actor: &Identifier,
) -> Result<(), Error> {
    let rows = store
        .request::<_, ParkedCommandError>(analyte::deadline()?, move |s| {
            Ok(s.parked_filtered(after, ParkedFilter::Open)?)
        })
        .await?;
    for item in &rows {
        if !item
            .details()
            .map_err(analyte::operator::Error::from)?
            .reason
            .as_str()
            .ends_with("}: MissingSample")
        {
            continue;
        }
        if let Some(review) =
            analyte::operator::recovery::measurement::review(store, item.id, actor.clone()).await?
        {
            print_measurement(item.id, Some(review))?;
        }
    }
    if let Some(last) = rows.last() {
        analyte::operator::display::line(&tr_args(
            "cli-continue-with-after",
            [("id", (last.id).to_string().into())],
        ))?;
    }
    Ok(())
}

/// Lists or exports recordings, audited under the required `--actor` (ADR 0034).
async fn captures(
    config: &std::path::Path,
    actor: Option<Identifier>,
    command: analyte::operator::captures::Command,
) -> Result<(), Error> {
    let program = Program::load(config)?;
    Ok(analyte::operator::captures::run(&program, required_actor(actor)?, command).await?)
}

fn check_config(file: &std::path::Path) -> Result<(), Error> {
    let program = Program::load(file)?;
    for machine in program.machines() {
        let digest = machine
            .snapshot()
            .digest()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let level = machine.snapshot().effective().machine().evidence.level;
        analyte::operator::display::line(&format!("{} {digest} {level}", machine.id().as_str()))?;
    }
    for id in program.awaiting_setup() {
        analyte::operator::display::line(&tr_args(
            "cli-not-set-up-choose-its-definition-on-the-setup",
            [("id", (id.as_str()).to_string().into())],
        ))?;
    }
    if program.machines().is_empty() && program.awaiting_setup().is_empty() {
        analyte::operator::display::line(tr("cli-no-machines-add-one-on-the-setup-page"))?;
    }
    Ok(())
}

async fn deliveries(
    config: &std::path::Path,
    actor: Option<Identifier>,
    command: Deliveries,
) -> Result<(), Error> {
    let actor = required_actor(actor)?;
    let program = Program::load(config)?;
    let mut store = analyte::open_system_store(&program).await?;
    let result = async {
        match command {
            Deliveries::List { after, reason } => {
                let audit = Audit {
                    actor,
                    action: Identifier::new("deliveries-list")?,
                    targets: Vec::new(),
                    time: jiff::Timestamp::now().as_second(),
                    reason: Reason::new(&reason)?,
                };
                let rows = store
                    .request::<_, DeliveryCommandError>(analyte::deadline()?, move |s| {
                        let rows = s.deliveries(after)?;
                        s.audit(&audit)?;
                        Ok(rows)
                    })
                    .await?;
                for row in rows {
                    analyte::operator::display::line(&format!(
                        "{} {} {} {}",
                        row.sequence,
                        uuid::Uuid::from(row.id),
                        row.destination.as_str(),
                        row.state
                    ))?;
                }
                Ok::<_, Error>(())
            }
            Deliveries::Resend { id, reason } => {
                analyte::operator::recovery::resend(&store, id, true, actor, Reason::new(&reason)?)
                    .await?;
                analyte::operator::display::line(tr(
                    "cli-delivery-queued-with-its-original-id-and-bytes",
                ))?;
                Ok(())
            }
        }
    }
    .await;
    store.shutdown(analyte::deadline()?).await?;
    result
}

async fn restore(
    config: &std::path::Path,
    actor: Identifier,
    from: PathBuf,
    reason: &str,
) -> Result<(), Error> {
    let program = Program::load(config)?;
    let audit = Audit {
        actor,
        action: Identifier::new("store-restore")?,
        targets: Vec::new(),
        time: jiff::Timestamp::now().as_second(),
        reason: Reason::new(reason)?,
    };
    let kept = service::restore(program, from, audit).await?;
    analyte::operator::display::line(&tr_args(
        "cli-restored-order-sending-paused-pending-reconciliation-previous-store",
        [("kept", (kept.display()).to_string().into())],
    ))?;
    Ok(())
}

async fn backup(config: &std::path::Path, target: PathBuf) -> Result<(), Error> {
    let program = Program::load(config)?;
    let mut store = analyte::open_system_store(&program).await?;
    let result = store
        .request::<_, analyte_store::MaintenanceError>(
            Instant::now()
                .checked_add(BACKUP_REQUEST_BUDGET)
                .unwrap_or(Instant::now()),
            move |store| {
                store.backup(
                    &target,
                    Instant::now()
                        .checked_add(BACKUP_WORK_BUDGET)
                        .unwrap_or(Instant::now()),
                )
            },
        )
        .await;
    store.shutdown(analyte::deadline()?).await?;
    result?;
    analyte::operator::display::line(tr("cli-backup-verified"))?;
    Ok(())
}
