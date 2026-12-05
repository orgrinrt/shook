//! A front's declaration of its doors, its events and the keys its rows may
//! carry.

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{
    BadTable,
    BadValue,
    Bool,
    Declared,
    Kind,
    List,
    Literal,
    Store,
    Text,
    Walk,
    dotted,
};

use crate::Stdin;
use crate::row::base_of;

/// What a declaration says of one event: whether it blocks, the doors it
/// comes through, whether it touches paths and the stdin its platform fixes.
pub struct Event<'a, St: Store> {
    blocks: bool,
    doors:  St::List<'a>,
    paths:  bool,
    stdin:  Maybe<Stdin>,
}

impl<St: Store> Clone for Event<'_, St> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<St: Store> Copy for Event<'_, St> {}

impl<St: Store> fmt::Debug for Event<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Event")
            .field("blocks", &self.blocks)
            .field("doors", &self.doors)
            .field("paths", &self.paths)
            .field("stdin", &self.stdin)
            .finish()
    }
}

impl<'a, St: Store> Event<'a, St> {
    /// Whether the event can stop what it runs for.
    pub const fn blocks(&self) -> bool {
        self.blocks
    }

    /// The front's doors the event comes through, in the declaration's order.
    pub fn doors(&self) -> Doors<'a, St> {
        Doors {
            items: St::items(self.doors),
        }
    }

    /// Whether the event touches paths, so a row may name `paths`.
    pub const fn paths(&self) -> bool {
        self.paths
    }

    /// The stdin the platform fixes for the event, where it fixes one; a row
    /// may set its own only where it does not.
    pub const fn stdin(&self) -> Maybe<Stdin> {
        self.stdin
    }
}

/// The names of a list of doors, in its order.
pub struct Doors<'a, St: Store> {
    items: St::Items<'a>,
}

impl<St: Store> fmt::Debug for Doors<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Doors").finish_non_exhaustive()
    }
}

impl<'a, St: Store> Walk for Doors<'a, St> {
    type Item = &'a str;

    fn step(&mut self) -> Maybe<&'a str> {
        while let Maybe::Is(item) = self.items.step() {
            if let Literal::Str(door) = item {
                return Maybe::Is(door);
            }
        }
        Maybe::Isnt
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
    /// A front's or a door's name that is empty or holds a `.`, or a front
    /// named `meta` or `name`.
    BadName(&'a str),
    /// A key a declaration must hold, under the table at the first, or at the
    /// top where that is empty.
    Missing(&'a str, &'static str),
    /// A list of doors holding none.
    NoDoors(&'a str),
    /// An event's door the front does not declare.
    UnknownDoor(&'a str, &'a str),
    /// A door a list names twice.
    DoorTwice(&'a str, &'a str),
}

impl<'a> BadDeclaration<'a> {
    /// The dotted key it stands at; for a key missing at the top, its name.
    pub const fn key(&self) -> &'a str {
        match self {
            BadDeclaration::UnknownKey(k)
            | BadDeclaration::WrongKind(k, _)
            | BadDeclaration::UnknownKind(k, _)
            | BadDeclaration::Shadows(k)
            | BadDeclaration::BadName(k)
            | BadDeclaration::NoDoors(k)
            | BadDeclaration::UnknownDoor(k, _)
            | BadDeclaration::DoorTwice(k, _) => k,
            BadDeclaration::Missing(at, field) if at.is_empty() => field,
            BadDeclaration::Missing(at, _) => at,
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
            BadDeclaration::BadName(k) => {
                write!(
                    f,
                    "{k}: a name is not empty, holds no dot, and no front is meta or name"
                )
            },
            BadDeclaration::Missing(at, field) if at.is_empty() => {
                write!(f, "the declaration has no {field}")
            },
            BadDeclaration::Missing(at, field) => {
                write!(f, "{at} has no {field}; every event says it")
            },
            BadDeclaration::NoDoors(k) => write!(f, "{k} names no door"),
            BadDeclaration::UnknownDoor(k, door) => {
                write!(f, "{k}: the front declares no door {door}")
            },
            BadDeclaration::DoorTwice(k, door) => write!(f, "{k} names the door {door} twice"),
        }
    }
}

/// A front's own declaration, read through a store: the front's name, which
/// is the table of a manifest it owns; its doors; its events; and the keys a
/// row of the front may carry beside the base keys, each with a kind of
/// renki-config's. Checked whole when read.
pub struct Declaration<'a, St: Store> {
    doc:   St::Document<'a>,
    front: &'a str,
    doors: St::List<'a>,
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
    /// The declaration `doc` holds, checked whole, the first refusal in the
    /// document's order: an unknown key, a value of the wrong kind, a `kind`
    /// renki-config has not, a `row` key shadowing a base key, a name outside
    /// its grammar, a list of doors naming none or one twice, an event's door
    /// the front does not declare; then a missing `front` or `doors`, and an
    /// event missing `blocks` or `doors`.
    pub fn read(doc: St::Document<'a>) -> Outcome<Self, BadDeclaration<'a>> {
        let (mut front, mut doors) = (Maybe::Isnt, Maybe::Isnt);
        let mut keys = St::keys(&doc);
        while let Maybe::Is(key) = keys.step() {
            let (top, rest) = dotted::split(key);
            let value = St::get(&doc, key);
            let checked = match (top, rest.is_empty(), value) {
                ("front", true, Maybe::Is(lit)) => {
                    match Text::from_literal::<St>(lit) {
                        Outcome::Ok(name) if is_front(name) => {
                            front = Maybe::Is(name);
                            Outcome::Ok(())
                        },
                        Outcome::Ok(_) => Outcome::Err(BadDeclaration::BadName(key)),
                        Outcome::Err(bad) => Outcome::Err(BadDeclaration::WrongKind(key, bad)),
                    }
                },
                ("doors", true, Maybe::Is(lit)) => {
                    doors_of::<St>(key, lit, Maybe::Isnt).map(|list| doors = Maybe::Is(list))
                },
                ("events", ..) => event_key::<St>(&doc, key, rest, value),
                ("row", ..) => row_key::<St>(key, rest, value),
                _ => Outcome::Err(BadDeclaration::UnknownKey(key)),
            };
            if let Outcome::Err(e) = checked {
                return Outcome::Err(e);
            }
        }
        let Maybe::Is(front) = front else {
            return Outcome::Err(BadDeclaration::Missing("", "front"));
        };
        let Maybe::Is(doors) = doors else {
            return Outcome::Err(BadDeclaration::Missing("", "doors"));
        };
        let mut keys = St::keys(&doc);
        while let Maybe::Is(key) = keys.step() {
            let Maybe::Is(rest) = dotted::below(key, "events") else {
                continue;
            };
            let (event, _) = dotted::split(rest);
            for field in ["blocks", "doors"] {
                if field_of::<St>(&doc, event, field).isnt() {
                    return Outcome::Err(BadDeclaration::Missing(dotted::first(key, 2), field));
                }
            }
        }
        Outcome::Ok(Declaration {
            doc,
            front,
            doors,
        })
    }

    /// The front's name.
    pub const fn front(&self) -> &'a str {
        self.front
    }

    /// The document it was read from.
    pub const fn doc(&self) -> &St::Document<'a> {
        &self.doc
    }

    /// The front's doors, in the declaration's order.
    pub fn doors(&self) -> Doors<'a, St> {
        Doors {
            items: St::items(self.doors),
        }
    }

    /// What the declaration says of the event `name`, where it names it.
    pub fn event(&self, name: &str) -> Maybe<Event<'a, St>> {
        let doc = &self.doc;
        let (Maybe::Is(Literal::Bool(blocks)), Maybe::Is(Literal::List(doors))) = (
            field_of::<St>(doc, name, "blocks"),
            field_of::<St>(doc, name, "doors"),
        ) else {
            return Maybe::Isnt;
        };
        let paths = matches!(
            field_of::<St>(doc, name, "paths"),
            Maybe::Is(Literal::Bool(true))
        );
        let stdin = match field_of::<St>(doc, name, "stdin") {
            Maybe::Is(lit) => {
                match Stdin::from_literal::<St>(lit) {
                    Outcome::Ok(stdin) => Maybe::Is(stdin),
                    Outcome::Err(_) => Maybe::Isnt,
                }
            },
            Maybe::Isnt => Maybe::Isnt,
        };
        Maybe::Is(Event {
            blocks,
            doors,
            paths,
            stdin,
        })
    }

    /// The key `name` a row of this front may carry, as a renki-config row of
    /// its kind, where the declaration names it.
    pub fn row_key(&self, name: &str) -> Maybe<Declared<'a, St>> {
        let mut keys = St::keys(&self.doc);
        while let Maybe::Is(key) = keys.step() {
            let Maybe::Is(rest) = dotted::below(key, "row") else {
                continue;
            };
            let (own, field) = dotted::split(rest);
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
                if let Maybe::Is(rest) = dotted::below(key, "row")
                    && let (own, "kind") = dotted::split(rest)
                {
                    return Some(own);
                }
            }
            None
        })
    }
}

/// Whether `name` may be a door's name: not empty and holding no `.`.
fn is_word(name: &str) -> bool {
    !name.is_empty() && !name.contains('.')
}

/// Whether `name` may be a front's name: a word, and neither of the two other
/// keys at a manifest's top, `meta` and `name`.
fn is_front(name: &str) -> bool {
    is_word(name) && !matches!(name, "meta" | "name")
}

/// The value of the field `field` of the event `event`, the one place an
/// event's fields are read.
fn field_of<'a, St: Store>(
    doc: &St::Document<'a>,
    event: &str,
    field: &str,
) -> Maybe<Literal<'a, St>> {
    let mut keys = St::keys(doc);
    while let Maybe::Is(key) = keys.step() {
        if let Maybe::Is(rest) = dotted::below(key, "events")
            && dotted::split(rest) == (event, field)
        {
            return St::get(doc, key);
        }
    }
    Maybe::Isnt
}

/// The list of doors at `key`: text, each a word, at least one, none twice,
/// and each one of `front`'s where that is given.
fn doors_of<'a, St: Store>(
    key: &'a str,
    lit: Literal<'a, St>,
    front: Maybe<St::List<'a>>,
) -> Outcome<St::List<'a>, BadDeclaration<'a>> {
    let list = match lit {
        Literal::List(list) => list,
        other => {
            return match List::<Text>::from_literal::<St>(other) {
                Outcome::Err(bad) => Outcome::Err(BadDeclaration::WrongKind(key, bad)),
                Outcome::Ok(_) => Outcome::Err(BadDeclaration::UnknownKey(key)),
            };
        },
    };
    let mut items = St::items(list);
    let mut at = 0;
    while let Maybe::Is(item) = items.step() {
        let door = match Text::from_literal::<St>(item) {
            Outcome::Ok(door) if is_word(door) => door,
            Outcome::Ok(_) => return Outcome::Err(BadDeclaration::BadName(key)),
            Outcome::Err(bad) => return Outcome::Err(BadDeclaration::WrongKind(key, bad)),
        };
        if named::<St>(list, door, Maybe::Is(at)) {
            return Outcome::Err(BadDeclaration::DoorTwice(key, door));
        }
        if let Maybe::Is(front) = front
            && !named::<St>(front, door, Maybe::Isnt)
        {
            return Outcome::Err(BadDeclaration::UnknownDoor(key, door));
        }
        at += 1;
    }
    if at == 0 {
        return Outcome::Err(BadDeclaration::NoDoors(key));
    }
    Outcome::Ok(list)
}

/// Whether an item of `list`, of its first `before` where that is given, is
/// the text `door`.
fn named<St: Store>(list: St::List<'_>, door: &str, before: Maybe<usize>) -> bool {
    let mut items = St::items(list);
    let mut at = 0;
    while let Maybe::Is(item) = items.step() {
        if before == Maybe::Is(at) {
            return false;
        }
        if matches!(item, Literal::Str(text) if text == door) {
            return true;
        }
        at += 1;
    }
    false
}

/// A key under `events`: `events.<name>` or `events.<name>.<field>`, the
/// fields `blocks`, `doors`, `paths` and `stdin`.
fn event_key<'a, St: Store>(
    doc: &St::Document<'a>,
    key: &'a str,
    rest: &'a str,
    value: Maybe<Literal<'a, St>>,
) -> Outcome<(), BadDeclaration<'a>> {
    let (event, field) = dotted::split(rest);
    if event.is_empty() {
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
        "blocks" | "paths" => Bool::from_literal::<St>(lit).map(|_| ()),
        "stdin" => Stdin::from_literal::<St>(lit).map(|_| ()),
        "doors" => {
            let front = match St::get(doc, "doors") {
                Maybe::Is(Literal::List(list)) => Maybe::Is(list),
                _ => Maybe::Isnt,
            };
            return doors_of::<St>(key, lit, front).map(|_| ());
        },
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
    let (own, field) = dotted::split(rest);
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
