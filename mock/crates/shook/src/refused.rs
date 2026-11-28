//! A refusal the binary writes, one line on stderr, and the exit it gives.

use std::fmt;

use renki_config::Layer;
use renki_manifest::Toml;

/// The exit of a mistake in the call, or a manifest or a declaration that
/// does not read.
pub const USAGE: u8 = 64;

/// The exit of a row whose directory cannot be entered or whose program
/// cannot be started.
pub const NOT_STARTED: u8 = 127;

/// One line of refusal, written on stderr as it stands, and exit 64.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    line: String,
}

impl Refused {
    /// The refusal `line`, which names its file and line where it has them.
    pub fn new(line: impl Into<String>) -> Self {
        Refused {
            line: line.into(),
        }
    }

    /// `what`, written at the line the dotted key `key` of `layer` stands
    /// on, `<file>:<line>: <what>`.
    pub fn at(layer: &Layer<'_, Toml>, key: &str, what: impl fmt::Display) -> Self {
        Refused::new(format!("{}:{}: {what}", layer.label(), line_of(layer, key)))
    }

    /// The line, with no newline.
    pub fn line(&self) -> &str {
        &self.line
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.line)
    }
}

/// The line, from 1, the dotted key `key` stands on in `layer`, or the
/// nearest table above it that the document holds.
pub fn line_of(layer: &Layer<'_, Toml>, key: &str) -> usize {
    let mut key = key;
    loop {
        if let notko::Maybe::Is(entry) = Toml::entry(layer.doc(), key) {
            return entry.line();
        }
        match key.rsplit_once('.') {
            Some((above, _)) => key = above,
            None => return 1,
        }
    }
}
