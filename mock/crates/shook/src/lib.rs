//! The base every front of shook runs on.
//!
//! A front owns its platform: its events, the stdin they carry, its
//! installation and the reading of what its rows print. This crate owns the
//! manifest and the running of a chain. It reads every manifest a front hands
//! it with its layers, checks the front's table against the front's
//! declaration, keeps the rows of the event whose `when` holds and runs them
//! in byte order of their full names, one at a time, stdout and stderr
//! passed through, the first non-zero exit stopping the chain and being its
//! exit.
//!
//! The calls:
//!
//! ```text
//! shook run   --front <declaration> --manifest <file>... [--paths <file>] [--stdin none|replay|pass] <event> [<arg>...]
//! shook show  --front <declaration> --manifest <file>... <event>
//! shook check --front <declaration>... --manifest <file>...
//! shook version
//! ```
//!
//! Each `--manifest` and, for `check`, each `--front` is a flag of its own.
//! A refusal is one line on stderr and exit 64; a row that cannot be started
//! is exit 127.

#![forbid(unsafe_code)]

pub mod answers;
pub mod call;
pub mod chain;
pub mod check;
pub mod read;
pub mod refused;
pub mod select;
pub mod show;

use std::ffi::OsString;

use call::Call;
use refused::{Refused, USAGE};

/// The binary's whole run over `args`, the program's own name left out:
/// what it prints, and its exit.
pub fn main_with(args: impl IntoIterator<Item = OsString>) -> u8 {
    match run(args) {
        Ok(code) => code,
        Err(refused) => {
            eprintln!("{refused}");
            USAGE
        },
    }
}

fn run(args: impl IntoIterator<Item = OsString>) -> Result<u8, Refused> {
    match call::read(args)? {
        Call::Version => {
            println!("shook {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        },
        Call::Run(event) => {
            let touched = match &event.paths {
                Some(file) => chain::touched(file)?,
                None => chain::Touched::default(),
            };
            let env = answers::Environment::of_process();
            let selected = select::select(&event.front, &event.manifests, &event.event, &env)?;
            Ok(chain::run(&selected, event.stdin, &touched, &event.args))
        },
        Call::Show(event) => {
            let env = answers::Environment::of_process();
            let selected = select::select(&event.front, &event.manifests, &event.event, &env)?;
            print!("{}", show::blocks(&selected));
            Ok(0)
        },
        Call::Absent {
            front,
            event,
        } => {
            println!("{}", select::absent(&front, &event)?);
            Ok(0)
        },
        Call::Check {
            fronts,
            manifests,
        } => {
            let found = check::check(&fronts, &manifests);
            for line in &found.unchecked {
                println!("{line}");
            }
            for refused in &found.refused {
                eprintln!("{refused}");
            }
            Ok(if found.refused.is_empty() { 0 } else { USAGE })
        },
    }
}
