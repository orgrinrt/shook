//! The `shook` binary.

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(shook::main_with(std::env::args_os().skip(1)))
}
