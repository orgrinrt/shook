//! Selecting the rows of an event: every manifest read and checked, a row
//! kept where its `when` holds.

use std::ffi::CString;
use std::fmt;
use std::path::{Path, PathBuf};

use notko::{Maybe, Outcome};
use renki_config::{Declared, Literal, Predicates, Store, Walk, holds};
use renki_manifest::{Manifest, Toml};
use shook_schema::{Declaration, Event, Row, Rows, Stdin, check};

use crate::answers::Environment;
use crate::read;
use crate::refused::Refused;

/// A row kept for the event, read out of its manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// `<manifest name>/<row name>`.
    pub full:  String,
    /// The manifest's base file, as it was handed in.
    pub file:  String,
    /// The manifest's directory, where the row runs.
    pub dir:   PathBuf,
    /// The row's own `run`.
    pub run:   Vec<String>,
    /// The row's own `stdin`, where it sets one.
    pub stdin: Option<Stdin>,
    /// The front's declared keys the row holds, each as `key` and its value.
    pub keys:  Vec<(String, String)>,
}

/// What the event is, and its kept rows in byte order of their full names.
#[derive(Debug, Clone)]
pub struct Selected {
    /// What the front's declaration says of the event.
    pub event: Event,
    /// The kept rows, in the order they run.
    pub rows:  Vec<Kept>,
}

/// The kept rows of `event` of the front `front` declares, over every
/// manifest of `manifests`, sorted by full name; two of one full name are
/// refused, naming both files.
pub fn select(
    front: &str,
    manifests: &[String],
    event: &str,
    env: &Environment,
) -> Result<Selected, Refused> {
    read::declaration(front, |declaration| {
        let Maybe::Is(rule) = declaration.event(event) else {
            return Err(Refused::new(format!(
                "shook: the front {} declares no event {event}",
                declaration.front()
            )));
        };
        let mut rows = Vec::new();
        for file in manifests {
            read::manifest(file, |m| keep(declaration, m, file, event, env, &mut rows))?;
        }
        rows.sort_by(|a, b| a.full.as_bytes().cmp(b.full.as_bytes()));
        if let Some(pair) = rows.windows(2).find(|w| w[0].full == w[1].full) {
            let (mut first, mut second) = (pair[0].file.as_str(), pair[1].file.as_str());
            if second.as_bytes() < first.as_bytes() {
                (first, second) = (second, first);
            }
            return Err(Refused::new(format!(
                "{first} and {second} both hold the row {}",
                pair[0].full
            )));
        }
        Ok(Selected {
            event: rule,
            rows,
        })
    })
}

/// The manifest `file`, read as `m`: its front table checked, and the rows of
/// `event` whose `when` holds pushed onto `into`.
fn keep(
    declaration: &Declaration<'_, Toml>,
    m: &Manifest<'_>,
    file: &str,
    event: &str,
    env: &Environment,
    into: &mut Vec<Kept>,
) -> Result<(), Refused> {
    let view = m.view();
    checked(declaration, m)?;
    let name = read::name(&view, file)?;
    let dir = directory(file);
    let (base, defaults) = read::always_read(&view);
    let Maybe::Is(base) = base else {
        return Err(Refused::new(format!("{file}: the manifest has no base")));
    };
    let table = match Predicates::read(base, defaults) {
        Outcome::Ok(t) => t,
        Outcome::Err((_, bad)) => return Err(Refused::new(format!("{file}: {bad}"))),
    };
    let shell_dir = CString::new(dir.as_os_str().as_encoded_bytes())
        .map_err(|_| Refused::new(format!("{file}: its directory holds a NUL")))?;
    let answers = env.answers(&shell_dir);
    let mut rows = rows_of(&view, declaration.front(), event)?;
    while let Maybe::Is(row) = rows.step() {
        if let Maybe::Is((key, lit)) = row.get("when") {
            let Literal::Str(when) = lit else {
                return Err(Refused::at(
                    row.layer(),
                    key,
                    "when is not a predicate's name",
                ));
            };
            match holds(when, &table, &answers) {
                Outcome::Ok(true) => {},
                Outcome::Ok(false) => continue,
                Outcome::Err(bad) => return Err(Refused::at(row.layer(), key, bad)),
            }
        }
        into.push(kept(declaration, &row, name, file, &dir)?);
    }
    Ok(())
}

/// The front's table of `m` checked against `declaration`, and every row of
/// the front read: a row naming `paths` is refused until paths can be
/// matched.
pub fn checked(declaration: &Declaration<'_, Toml>, m: &Manifest<'_>) -> Result<(), Refused> {
    let view = m.view();
    if let Outcome::Err(bad) = check(declaration, &view) {
        return Err(Refused::at(bad.layer(), bad.key(), bad));
    }
    for slot in view.layers() {
        let Maybe::Is(layer) = slot else {
            continue;
        };
        let mut keys = Toml::keys(layer.doc());
        while let Maybe::Is(key) = keys.step() {
            let mut seg = key.split('.');
            let (front, _, _, field) = (seg.next(), seg.next(), seg.next(), seg.next());
            // A row's globs are matched by the stack's one glob crate (the
            // backlog's selection by paths), which does not exist yet, so a
            // row naming paths is refused when read.
            if front == Some(declaration.front()) && field == Some("paths") {
                return Err(Refused::at(
                    layer,
                    key,
                    "paths cannot select rows yet: the glob crate that matches them does not exist",
                ));
            }
        }
    }
    Ok(())
}

/// The rows of `event` of `front` over `view`.
fn rows_of<'a>(
    view: &renki_config::Stack<'a, Toml>,
    front: &str,
    event: &str,
) -> Result<Rows<'a, Toml>, Refused> {
    match Rows::new(view, front, event) {
        Outcome::Ok(rows) => Ok(rows),
        Outcome::Err(e) => Err(Refused::at(e.layer(), e.key(), e)),
    }
}

/// The row read out as a kept one.
fn kept(
    declaration: &Declaration<'_, Toml>,
    row: &Row<'_, Toml>,
    name: &str,
    file: &str,
    dir: &Path,
) -> Result<Kept, Refused> {
    let refuse = |bad: shook_schema::BadRow<'_, Toml>| Refused::at(bad.layer(), bad.key(), bad);
    let own = match row.name() {
        Outcome::Ok(n) => n,
        Outcome::Err(bad) => return Err(refuse(bad)),
    };
    let run = match row.run() {
        Outcome::Ok(args) => {
            let mut run = Vec::new();
            for arg in args {
                match arg {
                    Outcome::Ok(a) => run.push(a.to_owned()),
                    Outcome::Err(bad) => return Err(Refused::new(format!("{file}: {bad}"))),
                }
            }
            run
        },
        Outcome::Err(bad) => return Err(refuse(bad)),
    };
    let stdin = match row.stdin() {
        Outcome::Ok(Maybe::Is(s)) => Some(s),
        Outcome::Ok(Maybe::Isnt) => None,
        Outcome::Err(bad) => return Err(refuse(bad)),
    };
    let mut keys = Vec::new();
    for key in declaration.row_keys() {
        if let (Maybe::Is((_, lit)), Maybe::Is(declared)) = (row.get(key), declaration.row_key(key))
        {
            let value = Rendered(declared, lit).to_string();
            // the shown form holds one value a line, so a declared value is held to
            // the rule an argument is
            if value.contains('\n') {
                return Err(Refused::new(format!(
                    "{file}: row {own}: {key} holds a newline, which no line can carry"
                )));
            }
            keys.push((key.to_owned(), value));
        }
    }
    Ok(Kept {
        full: format!("{name}/{own}"),
        file: file.to_owned(),
        dir: dir.to_path_buf(),
        run,
        stdin,
        keys,
    })
}

/// A declared key's value written as its kind writes it.
struct Rendered<'d, 'a>(Declared<'d, Toml>, Literal<'a, Toml>);

impl fmt::Display for Rendered<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.render_literal(self.1, f)
    }
}

/// The directory of the manifest `file`, `.` for one in the working
/// directory.
pub fn directory(file: &str) -> PathBuf {
    match Path::new(file).parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// What the event `event` of the front's declaration `front` does where the
/// front cannot run: its declared `absent`, else by whether it blocks.
///
/// # Errors
///
/// When the declaration does not read, or names no such event.
pub fn absent(front: &str, event: &str) -> Result<shook_schema::Absent, Refused> {
    read::declaration(front, |declaration| {
        match declaration.event(event) {
            Maybe::Is(rule) => Ok(rule.absent()),
            Maybe::Isnt => {
                Err(Refused::new(format!(
                    "shook: the front {} declares no event {event}",
                    declaration.front()
                )))
            },
        }
    })
}
