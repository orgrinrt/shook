//! The five calls, read off the command line.

use std::ffi::OsString;

use notko::Maybe;
use shook_schema::Stdin;

use crate::refused::Refused;

/// A call of the binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// `shook run`: the rows of the event, kept and run as a chain.
    Run(Event),
    /// `shook show`: the kept rows of the event, in the form a front reads.
    Show(Event),
    /// `shook check`: every manifest read and every front table checked.
    Check {
        /// Each `--front`, a declaration.
        fronts:    Vec<String>,
        /// Each `--manifest`.
        manifests: Vec<String>,
    },
    /// `shook absent`: what the event does where the front cannot run.
    Absent {
        /// The front's declaration.
        front: String,
        /// The event's name.
        event: String,
    },
    /// `shook version`.
    Version,
}

/// What `run` and `show` are called with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The front's declaration.
    pub front:     String,
    /// Each manifest the event reads, in the order handed in.
    pub manifests: Vec<String>,
    /// The file of the event's touched paths, NUL separated.
    pub paths:     Option<String>,
    /// The event's stdin as the platform hands it.
    pub stdin:     Option<Stdin>,
    /// The event's name.
    pub event:     String,
    /// The arguments after the event, appended to every row's own.
    pub args:      Vec<OsString>,
}

/// The usage, as a refusal of a call that is none of the five says it.
const USAGE: &str = "shook run --front <declaration> --manifest <file>... [--paths <file>] \
                     [--stdin none|replay|pass] <event> [<arg>...] | shook show --front \
                     <declaration> --manifest <file>... <event> | shook check --front \
                     <declaration>... --manifest <file>... | shook absent --front \
                     <declaration> <event> | shook version";

/// The call `args` makes, the program's own name left out.
pub fn read(args: impl IntoIterator<Item = OsString>) -> Result<Call, Refused> {
    let mut args = args.into_iter();
    let Some(verb) = args.next() else {
        return Err(usage("no call is given"));
    };
    let rest: Vec<OsString> = args.collect();
    match verb.to_str() {
        Some("run") => event(rest, true).map(Call::Run),
        Some("show") => event(rest, false).map(Call::Show),
        Some("check") => check(rest),
        Some("absent") => absent(&rest),
        Some("version") if rest.is_empty() => Ok(Call::Version),
        Some("version") => Err(usage("version takes no argument")),
        _ => Err(usage(&format!("{} is no call", verb.to_string_lossy()))),
    }
}

/// A refusal of the call, saying `what` and the usage.
fn usage(what: &str) -> Refused {
    Refused::new(format!("shook: {what}; usage: {USAGE}"))
}

/// The value after the flag `flag`, as text.
fn value(flag: &str, args: &mut impl Iterator<Item = OsString>) -> Result<String, Refused> {
    match args.next().map(OsString::into_string) {
        Some(Ok(v)) => Ok(v),
        Some(Err(_)) => Err(usage(&format!("{flag} takes a value that is text"))),
        None => Err(usage(&format!("{flag} takes a value"))),
    }
}

/// The flags and the event of `run` (`full`) or `show`.
fn event(rest: Vec<OsString>, full: bool) -> Result<Event, Refused> {
    let mut args = rest.into_iter();
    let (mut front, mut manifests, mut paths, mut stdin) = (None, Vec::new(), None, None);
    let name = loop {
        let Some(arg) = args.next() else {
            return Err(usage("no event is named"));
        };
        match arg.to_str() {
            Some("--front") if front.is_none() => front = Some(value("--front", &mut args)?),
            Some("--front") => return Err(usage("--front is given twice")),
            Some("--manifest") => manifests.push(value("--manifest", &mut args)?),
            Some("--paths") if full && paths.is_none() => {
                paths = Some(value("--paths", &mut args)?)
            },
            Some("--stdin") if full && stdin.is_none() => {
                let word = value("--stdin", &mut args)?;
                match Stdin::from_word(&word) {
                    Maybe::Is(s) => stdin = Some(s),
                    Maybe::Isnt => {
                        return Err(usage(&format!(
                            "--stdin is none, replay or pass, not {word}"
                        )));
                    },
                }
            },
            Some(flag) if flag.starts_with("--") => {
                return Err(usage(&format!("{flag} is no flag here, or is given twice")));
            },
            Some(event) => break event.to_owned(),
            None => return Err(usage("the event is not text")),
        }
    };
    let Some(front) = front else {
        return Err(usage("no --front is given"));
    };
    if manifests.is_empty() {
        return Err(usage("no --manifest is given"));
    }
    let args: Vec<OsString> = args.collect();
    if !full && !args.is_empty() {
        return Err(usage("show takes nothing after the event"));
    }
    Ok(Event {
        front,
        manifests,
        paths,
        stdin,
        event: name,
        args,
    })
}

/// The flags of `check`.
fn check(rest: Vec<OsString>) -> Result<Call, Refused> {
    let mut args = rest.into_iter();
    let (mut fronts, mut manifests) = (Vec::new(), Vec::new());
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--front") => fronts.push(value("--front", &mut args)?),
            Some("--manifest") => manifests.push(value("--manifest", &mut args)?),
            _ => {
                return Err(usage(&format!(
                    "{} is no flag of check",
                    arg.to_string_lossy()
                )));
            },
        }
    }
    if fronts.is_empty() {
        return Err(usage("no --front is given"));
    }
    if manifests.is_empty() {
        return Err(usage("no --manifest is given"));
    }
    Ok(Call::Check {
        fronts,
        manifests,
    })
}

/// `absent`: `--front <declaration> <event>`, and nothing else.
fn absent(rest: &[OsString]) -> Result<Call, Refused> {
    let text = |a: &OsString| {
        a.to_str()
            .map(str::to_owned)
            .ok_or_else(|| usage("absent takes arguments that are text"))
    };
    match rest {
        [flag, front, event] if flag == "--front" => {
            Ok(Call::Absent {
                front: text(front)?,
                event: text(event)?,
            })
        },
        _ => Err(usage("absent takes --front <declaration> and one event")),
    }
}
