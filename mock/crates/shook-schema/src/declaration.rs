//! A front's declaration of its events and the keys its rows may carry.

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{BadTable, BadValue, Bool, Declared, Kind, Literal, Store, Text, Walk};

use crate::dotted::{split, under};
use crate::row::base_of;
use crate::{Absent, Stdin};

/// What a declaration says of one event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    paths:  bool,
    stdin:  Maybe<Stdin>,
    blocks: bool,
    absent: Absent,
}

impl Event {
    /// Whether the event touches paths, so a row may name `paths`.
    pub const fn paths(&self) -> bool {
        self.paths
    }

    /// The stdin the platform fixes for the event, where it fixes one; a row
    /// may set its own only where it does not.
    pub const fn stdin(&self) -> Maybe<Stdin> {
        self.stdin
    }

    /// Whether the event can stop what it runs for.
    pub const fn blocks(&self) -> bool {
        self.blocks
    }

    /// What the event does where the front cannot run.
    pub const fn absent(&self) -> Absent {
        self.absent
    }
}

/// Why a declaration does not read, at the dotted key it stands at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadDeclaration<'a> {
    /// A key that is no key of a declaration.
    UnknownKey(&'a str),
    /// A value of the wrong kind.
    WrongKind(&'a str, BadValue<'a>),
    /// A `kind` renki-config has not.
    UnknownKind(&'a str, &'a str),
    /// A `row` key that is a base key.
    Shadows(&'a str),
    /// No `front`.
    NoFront,
}

impl<'a> BadDeclaration<'a> {
    /// The dotted key it stands at, `front` where there is none.
    pub const fn key(&self) -> &'a str {
        match self {
            BadDeclaration::UnknownKey(k)
            | BadDeclaration::WrongKind(k, _)
            | BadDeclaration::UnknownKind(k, _)
            | BadDeclaration::Shadows(k) => k,
            BadDeclaration::NoFront => "front",
        }
    }
}

impl fmt::Display for BadDeclaration<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadDeclaration::UnknownKey(k) => write!(f, "{k} is no key of a front's declaration"),
            BadDeclaration::WrongKind(k, bad) => write!(f, "{k}: {bad}"),
            BadDeclaration::UnknownKind(k, kind) => {
                write!(f, "{k}: renki-config has no kind {kind}")
            },
            BadDeclaration::Shadows(k) => write!(f, "{k} is a base key every row has already"),
            BadDeclaration::NoFront => f.write_str("the declaration names no front"),
        }
    }
}

/// A front's own declaration, read through a store: the front's name, which
/// is the table of a manifest it owns; its events; and the keys a row of the
/// front may carry beside the base keys, each with a kind of renki-config's.
/// Checked whole when read.
pub struct Declaration<'a, St: Store> {
    doc:   St::Document<'a>,
    front: &'a str,
}

impl<St: Store> Clone for Declaration<'_, St> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<St: Store> Copy for Declaration<'_, St> {}

impl<St: Store> fmt::Debug for Declaration<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Declaration")
            .field("front", &self.front)
            .finish()
    }
}

impl<'a, St: Store> Declaration<'a, St> {
    /// The declaration `doc` holds, checked whole: an unknown key, a value of
    /// the wrong kind, a `kind` renki-config has not and a `row` key shadowing
    /// a base key are refused, the first in the document's order.
    pub fn read(doc: St::Document<'a>) -> Outcome<Self, BadDeclaration<'a>> {
        let mut front = Maybe::Isnt;
        let mut keys = St::keys(&doc);
        while let Maybe::Is(key) = keys.step() {
            let (top, rest) = split(key);
            let value = St::get(&doc, key);
            let checked = match top {
                "front" if rest.is_empty() => {
                    match value.map(Text::from_literal::<St>) {
                        Maybe::Is(Outcome::Ok(name)) => {
                            front = Maybe::Is(name);
                            Outcome::Ok(())
                        },
                        Maybe::Is(Outcome::Err(bad)) => {
                            Outcome::Err(BadDeclaration::WrongKind(key, bad))
                        },
                        Maybe::Isnt => Outcome::Err(BadDeclaration::UnknownKey(key)),
                    }
                },
                "events" => event_key::<St>(key, rest, value),
                "row" => row_key::<St>(key, rest, value),
                _ => Outcome::Err(BadDeclaration::UnknownKey(key)),
            };
            if let Outcome::Err(e) = checked {
                return Outcome::Err(e);
            }
        }
        match front {
            Maybe::Is(front) => {
                Outcome::Ok(Declaration {
                    doc,
                    front,
                })
            },
            Maybe::Isnt => Outcome::Err(BadDeclaration::NoFront),
        }
    }

    /// The front's name.
    pub const fn front(&self) -> &'a str {
        self.front
    }

    /// The document it was read from.
    pub const fn doc(&self) -> &St::Document<'a> {
        &self.doc
    }

    /// What the declaration says of the event `name`, where it names it. Its
    /// `absent` is the declared one, else `refuse` where the event blocks and
    /// `pass` where it does not.
    pub fn event(&self, name: &str) -> Maybe<Event> {
        let mut named = false;
        let mut event = Event {
            paths:  false,
            stdin:  Maybe::Isnt,
            blocks: false,
            absent: Absent::Pass,
        };
        let mut absent = Maybe::Isnt;
        let mut keys = St::keys(&self.doc);
        while let Maybe::Is(key) = keys.step() {
            let Maybe::Is(rest) = under(key, "events") else {
                continue;
            };
            let (seg, field) = split(rest);
            if seg != name {
                continue;
            }
            named = true;
            let value = St::get(&self.doc, key);
            match (field, value) {
                ("paths", Maybe::Is(lit)) => {
                    if let Outcome::Ok(b) = Bool::from_literal::<St>(lit) {
                        event.paths = b;
                    }
                },
                ("stdin", Maybe::Is(lit)) => {
                    if let Outcome::Ok(s) = Stdin::from_literal::<St>(lit) {
                        event.stdin = Maybe::Is(s);
                    }
                },
                ("blocks", Maybe::Is(lit)) => {
                    if let Outcome::Ok(b) = Bool::from_literal::<St>(lit) {
                        event.blocks = b;
                    }
                },
                ("absent", Maybe::Is(lit)) => {
                    if let Outcome::Ok(a) = Absent::from_literal::<St>(lit) {
                        absent = Maybe::Is(a);
                    }
                },
                _ => {},
            }
        }
        event.absent = match absent {
            Maybe::Is(a) => a,
            Maybe::Isnt if event.blocks => Absent::Refuse,
            Maybe::Isnt => Absent::Pass,
        };
        if named { Maybe::Is(event) } else { Maybe::Isnt }
    }

    /// The key `name` a row of this front may carry, as a renki-config row of
    /// its kind, where the declaration names it.
    pub fn row_key(&self, name: &str) -> Maybe<Declared<'a, St>> {
        let mut keys = St::keys(&self.doc);
        while let Maybe::Is(key) = keys.step() {
            let Maybe::Is(rest) = under(key, "row") else {
                continue;
            };
            let (own, field) = split(rest);
            if own != name || field != "kind" {
                continue;
            }
            if let Maybe::Is(Literal::Str(kind)) = St::get(&self.doc, key)
                && let Outcome::Ok(row) = Declared::named(own, kind, "either", "", "")
            {
                return Maybe::Is(row);
            }
        }
        Maybe::Isnt
    }

    /// The keys a row of this front may carry beside the base keys, in the
    /// declaration's order.
    pub fn row_keys(&self) -> impl Iterator<Item = &'a str> + use<'a, St> {
        let mut keys = St::keys(&self.doc);
        core::iter::from_fn(move || {
            while let Maybe::Is(key) = keys.step() {
                if let Maybe::Is(rest) = under(key, "row")
                    && let (own, "kind") = split(rest)
                {
                    return Some(own);
                }
            }
            None
        })
    }
}

/// A key under `events`: `events.<name>` or `events.<name>.<field>`, the
/// fields `paths`, `stdin`, `blocks` and `absent`.
fn event_key<'a, St: Store>(
    key: &'a str,
    rest: &'a str,
    value: Maybe<Literal<'a, St>>,
) -> Outcome<(), BadDeclaration<'a>> {
    let (_, field) = split(rest);
    if rest.is_empty() {
        return Outcome::Err(BadDeclaration::UnknownKey(key));
    }
    let Maybe::Is(lit) = value else {
        return if field.is_empty() {
            Outcome::Ok(())
        } else {
            Outcome::Err(BadDeclaration::UnknownKey(key))
        };
    };
    let read = match field {
        "paths" => Bool::from_literal::<St>(lit).map(|_| ()),
        "stdin" => Stdin::from_literal::<St>(lit).map(|_| ()),
        "blocks" => Bool::from_literal::<St>(lit).map(|_| ()),
        "absent" => Absent::from_literal::<St>(lit).map(|_| ()),
        _ => return Outcome::Err(BadDeclaration::UnknownKey(key)),
    };
    match read {
        Outcome::Ok(()) => Outcome::Ok(()),
        Outcome::Err(bad) => Outcome::Err(BadDeclaration::WrongKind(key, bad)),
    }
}

/// A key under `row`: `row.<key>.kind`, a kind renki-config has, for a key
/// that is no base key.
fn row_key<'a, St: Store>(
    key: &'a str,
    rest: &'a str,
    value: Maybe<Literal<'a, St>>,
) -> Outcome<(), BadDeclaration<'a>> {
    let (own, field) = split(rest);
    if own.is_empty() || field != "kind" {
        return Outcome::Err(BadDeclaration::UnknownKey(key));
    }
    if base_of(own).is() {
        return Outcome::Err(BadDeclaration::Shadows(key));
    }
    let Maybe::Is(lit) = value else {
        return Outcome::Err(BadDeclaration::UnknownKey(key));
    };
    let kind = match Text::from_literal::<St>(lit) {
        Outcome::Ok(kind) => kind,
        Outcome::Err(bad) => return Outcome::Err(BadDeclaration::WrongKind(key, bad)),
    };
    match Declared::<St>::named(own, kind, "either", "", "") {
        Outcome::Ok(_) => Outcome::Ok(()),
        Outcome::Err(BadTable::UnknownKind(_, kind)) => {
            Outcome::Err(BadDeclaration::UnknownKind(key, kind))
        },
        Outcome::Err(_) => Outcome::Err(BadDeclaration::UnknownKey(key)),
    }
}
