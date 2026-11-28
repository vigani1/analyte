//! Serves protected local administration pages and actions with host-owned credentials.
mod activity;
pub mod command;
mod engine;
mod machines;
mod more;
mod overview;
mod parked;
mod removed;
mod server;
pub(crate) mod setup;
mod view;

pub(crate) use removed::{Draining, Kept};
pub(crate) use server::{Server, prepare};

pub use server::sessions::{ActorError, command_line_actor};
pub use server::token::{Token, TokenError, rotate_token};
pub use setup::{LabApps, Machines, Outcome, run_lab_apps, run_machines};

mod error;
pub use error::{CommandError, Error};
pub use machines::departures::print_reading;
pub use parked::{RawRequestArgs, print_item as print_parked, print_raw};

/// A temporary data directory with the owner-only mode the host requires on Unix
/// (the default temporary directory may allow group or other access).
#[cfg(test)]
pub(crate) fn private_tempdir() -> std::io::Result<tempfile::TempDir> {
    let directory = tempfile::tempdir()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(directory)
}
