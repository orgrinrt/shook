//! Running the kept rows as a chain, by the base's rules and no others.

use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use notko::Maybe;
use shook_schema::Stdin;

use crate::refused::{NOT_STARTED, Refused};
use crate::select::{Kept, Selected};

/// The argument that stands for the touched paths.
pub const PATHS: &str = "{paths}";

/// The paths an event touched, relative to the tree's root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Touched {
    paths: Vec<Vec<u8>>,
}

/// The touched paths in the file `file`, NUL separated, relative to the
/// tree's root; one holding a newline stops the event, naming it.
pub fn touched(file: &str) -> Result<Touched, Refused> {
    let bytes =
        std::fs::read(file).map_err(|e| Refused::new(format!("{file} cannot be read: {e}")))?;
    let mut paths = Vec::new();
    for path in bytes.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        if path.contains(&b'\n') {
            return Err(Refused::new(format!(
                "{file}: the touched path {:?} holds a newline, which no line can carry",
                String::from_utf8_lossy(path)
            )));
        }
        paths.push(path.to_vec());
    }
    Ok(Touched {
        paths,
    })
}

/// The touched paths under the directory `dir`, relative to it, the tree's
/// root being the working directory.
fn under(dir: &Path, touched: &Touched, into: &mut impl Extend<OsString>) {
    let (Ok(root), Ok(dir)) = (std::fs::canonicalize("."), std::fs::canonicalize(dir)) else {
        return;
    };
    let Ok(rel) = dir.strip_prefix(&root) else {
        return;
    };
    let rel = rel.as_os_str().as_bytes();
    into.extend(
        touched
            .paths
            .iter()
            .filter_map(|p| {
                if rel.is_empty() {
                    return Some(p.as_slice());
                }
                p.strip_prefix(rel).and_then(|rest| rest.strip_prefix(b"/"))
            })
            .filter(|p| !p.is_empty())
            .map(|p| OsString::from_vec(p.to_vec())),
    );
}

/// A row's arguments: its `run` with `{paths}` replaced by the touched paths
/// under its directory, one argument each, then the event's arguments.
pub fn arguments(
    row: &Kept,
    touched: &Touched,
    extra: &[OsString],
    args: &mut impl Extend<OsString>,
) {
    for arg in &row.run {
        if arg == PATHS {
            under(&row.dir, touched, args);
        } else {
            args.extend([OsString::from(arg)]);
        }
    }
    args.extend(extra.iter().cloned());
}

/// The event's stdin read once into a file of its own, which every row that
/// replays it reads from its start; the file is removed with the chain.
#[derive(Debug, Default)]
struct Replay {
    file: Option<PathBuf>,
}

impl Replay {
    /// A reader of the copy, the event's stdin read into it the first time.
    fn reader(&mut self) -> std::io::Result<File> {
        if let Some(path) = &self.file {
            return File::open(path);
        }
        let mut all = Vec::new();
        std::io::stdin().lock().read_to_end(&mut all)?;
        let path = std::env::temp_dir().join(format!("shook-replay-{}", std::process::id()));
        let mut copy = File::options().write(true).create_new(true).open(&path)?;
        self.file = Some(path.clone());
        copy.write_all(&all)?;
        File::open(&path)
    }
}

impl Drop for Replay {
    fn drop(&mut self) {
        if let Some(path) = &self.file {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Run the kept rows of `selected` one at a time in their order, each in its
/// manifest's directory with its arguments, its stdin `none`, `replay` or
/// `pass`, its stdout and stderr its own; the first to exit non-zero stops
/// the chain and its exit is the chain's. A chain of no row, and one that ran
/// through, exits 0; a directory that cannot be entered or a program that
/// cannot be started exits 127, said on stderr.
///
/// A row's mode is the event's fixed stdin, else the row's own, else the call's,
/// else `none`. Stdin is read at most once in a chain: where any row replays it,
/// every row that would pass it reads its own copy too, so no row takes what a
/// later one replays.
pub fn run(selected: &Selected, stdin: Option<Stdin>, touched: &Touched, extra: &[OsString]) -> u8 {
    let mode_of = |row: &Kept| {
        match selected.event.stdin() {
            Maybe::Is(fixed) => fixed,
            Maybe::Isnt => row.stdin.or(stdin).unwrap_or(Stdin::None),
        }
    };
    let replays = selected
        .rows
        .iter()
        .any(|row| mode_of(row) == Stdin::Replay);
    let mut replay = Replay::default();
    for row in &selected.rows {
        let mode = match mode_of(row) {
            Stdin::Pass if replays => Stdin::Replay,
            mode => mode,
        };
        let mut args = Vec::new();
        arguments(row, touched, extra, &mut args);
        let code = match one(row, &args, mode, &mut replay) {
            Ok(code) => code,
            Err(line) => {
                eprintln!("{line}");
                return NOT_STARTED;
            },
        };
        if code != 0 {
            return code;
        }
    }
    0
}

/// One row run to its exit, or the line saying it could not start.
fn one(row: &Kept, args: &[OsString], mode: Stdin, replay: &mut Replay) -> Result<u8, String> {
    let Some((program, rest)) = args.split_first() else {
        return Err(format!("shook: {}: the row runs nothing", row.full));
    };
    if !row.dir.is_dir() {
        return Err(format!(
            "shook: {}: {} cannot be entered",
            row.full,
            row.dir.display()
        ));
    }
    let mut command = Command::new(program);
    command.args(rest).current_dir(&row.dir);
    command.stdin(match mode {
        Stdin::None => Stdio::null(),
        Stdin::Pass => Stdio::inherit(),
        Stdin::Replay => {
            let copy = replay.reader().map_err(|e| {
                format!(
                    "shook: {}: the event's stdin cannot be replayed: {e}",
                    row.full
                )
            })?;
            Stdio::from(copy)
        },
    });
    let mut child = command.spawn().map_err(|e| {
        let what = PathBuf::from(program);
        format!(
            "shook: {}: {} cannot be started in {}: {e}",
            row.full,
            what.display(),
            row.dir.display()
        )
    })?;
    let status = child
        .wait()
        .map_err(|e| format!("shook: {}: cannot be waited on: {e}", row.full))?;
    Ok(match (status.code(), status.signal()) {
        (Some(code), _) => (code & 0xFF) as u8,
        (None, Some(signal)) => (128 + signal).clamp(0, 255) as u8,
        (None, None) => 1,
    })
}
