//! One row of an event, as one layer holds it.

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{
    Kind,
    Layer,
    List,
    ListValue,
    Literal,
    PredicateName,
    Store,
    Text,
    Walk,
    dotted,
};

use crate::{BadRow, Fault, Stdin};

/// The base keys every front's rows share.
pub(crate) const BASE: [&str; 5] = ["name", "run", "when", "paths", "stdin"];

/// One table of an event's array, as the stack answers it, with the layer it
/// came from. Its keys are read off that layer's document by their dotted
/// spelling, `<front>.<event>.<place>.<key>`.
pub struct Row<'a, St: Store> {
    layer:  &'a Layer<'a, St>,
    event:  &'a str,
    place:  usize,
    prefix: &'a str,
}

impl<St: Store> Clone for Row<'_, St> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<St: Store> Copy for Row<'_, St> {}

impl<St: Store> fmt::Debug for Row<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Row")
            .field("layer", &self.layer.label())
            .field("key", &self.prefix)
            .finish()
    }
}

impl<'a, St: Store> Row<'a, St> {
    /// The row at `place` of the event `event` in `layer`, its dotted key
    /// `prefix` as the layer spells it.
    pub(crate) const fn new(
        layer: &'a Layer<'a, St>,
        event: &'a str,
        place: usize,
        prefix: &'a str,
    ) -> Self {
        Row {
            layer,
            event,
            place,
            prefix,
        }
    }

    /// The layer it came from.
    pub const fn layer(&self) -> &'a Layer<'a, St> {
        self.layer
    }

    /// Its event's name.
    pub const fn event(&self) -> &'a str {
        self.event
    }

    /// Its place in its layer's array of the event, from 0.
    pub const fn place(&self) -> usize {
        self.place
    }

    /// Its own dotted key, `<front>.<event>.<place>`.
    pub const fn key(&self) -> &'a str {
        self.prefix
    }

    /// The keys it holds, each with its dotted key and its value, in the
    /// layer's order.
    pub fn keys(&self) -> RowKeys<'a, St> {
        RowKeys {
            keys:   St::keys(self.layer.doc()),
            prefix: self.prefix,
            doc:    *self.layer.doc(),
        }
    }

    /// The value of the row's key `name`, with its dotted key.
    pub fn get(&self, name: &str) -> Maybe<(&'a str, Literal<'a, St>)> {
        let mut keys = self.keys();
        while let Maybe::Is((own, key, value)) = keys.step() {
            if own == name {
                return Maybe::Is((key, value));
            }
        }
        Maybe::Isnt
    }

    /// A refusal at `key` of this row.
    pub(crate) const fn refuse(&self, key: &'a str, fault: Fault<'a>) -> BadRow<'a, St> {
        BadRow::new(self.layer, self.event, Maybe::Is(self.place), key, fault)
    }

    /// Its `name`, which every row has: not empty and holding no `/`, since
    /// a row's full name is its manifest's name, `/`, and its own.
    pub fn name(&self) -> Outcome<&'a str, BadRow<'a, St>> {
        let Maybe::Is((key, lit)) = self.get("name") else {
            return Outcome::Err(self.refuse(self.prefix, Fault::Missing("name")));
        };
        match Text::from_literal::<St>(lit) {
            Outcome::Ok(name) if !is_name(name) => Outcome::Err(self.refuse(key, Fault::BadName)),
            Outcome::Ok(name) => Outcome::Ok(name),
            Outcome::Err(bad) => Outcome::Err(self.refuse(key, Fault::WrongKind(bad))),
        }
    }

    /// Its `run`, the argument list, the program first, which every row has:
    /// every argument text, and a program that is not empty.
    pub fn run(&self) -> Outcome<ListValue<'a, Text, St>, BadRow<'a, St>> {
        let Maybe::Is((key, lit)) = self.get("run") else {
            return Outcome::Err(self.refuse(self.prefix, Fault::Missing("run")));
        };
        let mut probe = match self.texts(key, lit) {
            Outcome::Ok(probe) => probe,
            Outcome::Err(e) => return Outcome::Err(e),
        };
        match probe.next() {
            Some(Outcome::Ok(program)) if !program.is_empty() => self.texts(key, lit),
            _ => Outcome::Err(self.refuse(key, Fault::EmptyRun)),
        }
    }

    /// Its `when`, a predicate name, where it has one.
    pub fn when(&self) -> Outcome<Maybe<&'a str>, BadRow<'a, St>> {
        let Maybe::Is((key, lit)) = self.get("when") else {
            return Outcome::Ok(Maybe::Isnt);
        };
        match PredicateName::from_literal::<St>(lit) {
            Outcome::Ok(name) => Outcome::Ok(Maybe::Is(name)),
            Outcome::Err(bad) => Outcome::Err(self.refuse(key, Fault::WrongKind(bad))),
        }
    }

    /// Its `paths`, a list of globs, where it has one.
    pub fn paths(&self) -> Outcome<Maybe<ListValue<'a, Text, St>>, BadRow<'a, St>> {
        let Maybe::Is((key, lit)) = self.get("paths") else {
            return Outcome::Ok(Maybe::Isnt);
        };
        match self.texts(key, lit) {
            Outcome::Ok(globs) => Outcome::Ok(Maybe::Is(globs)),
            Outcome::Err(e) => Outcome::Err(e),
        }
    }

    /// Its `stdin`, where it sets one.
    pub fn stdin(&self) -> Outcome<Maybe<Stdin>, BadRow<'a, St>> {
        let Maybe::Is((key, lit)) = self.get("stdin") else {
            return Outcome::Ok(Maybe::Isnt);
        };
        match Stdin::from_literal::<St>(lit) {
            Outcome::Ok(s) => Outcome::Ok(Maybe::Is(s)),
            Outcome::Err(bad) => Outcome::Err(self.refuse(key, Fault::WrongKind(bad))),
        }
    }

    /// The list at `key`, checked whole as a list of text, and handed back to
    /// walk from its start.
    fn texts(
        &self,
        key: &'a str,
        lit: Literal<'a, St>,
    ) -> Outcome<ListValue<'a, Text, St>, BadRow<'a, St>> {
        let items = match List::<Text>::from_literal::<St>(lit) {
            Outcome::Ok(items) => items,
            Outcome::Err(bad) => return Outcome::Err(self.refuse(key, Fault::WrongKind(bad))),
        };
        for item in items {
            if let Outcome::Err(bad) = item {
                return Outcome::Err(self.refuse(key, Fault::WrongKind(bad)));
            }
        }
        match List::<Text>::from_literal::<St>(lit) {
            Outcome::Ok(items) => Outcome::Ok(items),
            Outcome::Err(bad) => Outcome::Err(self.refuse(key, Fault::WrongKind(bad))),
        }
    }
}

/// The keys a row holds: each one's name within the row, its dotted key in
/// the layer, and its value, in the layer's order. A key under a table of
/// the row is named with its table, `answers.deep`.
pub struct RowKeys<'a, St: Store> {
    keys:   St::Keys<'a>,
    prefix: &'a str,
    doc:    St::Document<'a>,
}

impl<St: Store> fmt::Debug for RowKeys<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RowKeys")
            .field("row", &self.prefix)
            .finish()
    }
}

impl<'a, St: Store> Walk for RowKeys<'a, St> {
    type Item = (&'a str, &'a str, Literal<'a, St>);

    fn step(&mut self) -> Maybe<Self::Item> {
        while let Maybe::Is(key) = self.keys.step() {
            let Maybe::Is(own) = dotted::below(key, self.prefix) else {
                continue;
            };
            if let Maybe::Is(value) = St::get(&self.doc, key) {
                return Maybe::Is((own, key, value));
            }
        }
        Maybe::Isnt
    }
}

/// Whether `own`, a key within a row, is one of the base keys or sits under
/// one, answering the base key.
pub(crate) fn base_of(own: &str) -> Maybe<&'static str> {
    let (top, _) = dotted::split(own);
    match BASE.into_iter().find(|b| *b == top) {
        Some(b) => Maybe::Is(b),
        None => Maybe::Isnt,
    }
}

/// Whether `name` may be a row's or a manifest's name: not empty, and holding
/// no `/`, which joins a manifest's name to its rows' in their full names.
pub(crate) fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.contains('/')
}
