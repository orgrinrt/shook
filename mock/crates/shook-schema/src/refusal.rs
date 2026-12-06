//! Why a front's table does not read, and where.

use core::fmt;

use notko::Maybe;
use renki_config::{BadValue, Layer, Store};

/// What is wrong at the key a [`BadRow`] names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault<'a> {
    /// An event the front's declaration does not name.
    UnknownEvent,
    /// A key a row holds that is neither a base key nor one the front
    /// declares.
    UnknownKey,
    /// The front's table, or an event in it, holds something other than
    /// rows, an array of tables.
    NotRows,
    /// A value of the wrong kind.
    WrongKind(BadValue<'a>),
    /// `paths` on an event that touches none.
    PathsUntouched,
    /// `stdin` on an event whose stdin the platform fixes.
    StdinFixed,
    /// `async` on an event whose rows may not run detached.
    RunsAttached,
    /// `miss` on an event that does not block, whether or not the row runs
    /// detached.
    NeverBlocks,
    /// `miss` on a row that runs detached, on an event that blocks.
    RunsDetached,
    /// `run` holds no program, or an empty one.
    EmptyRun,
    /// A row holds no `name` or no `run`, the base key named here; the key
    /// the refusal stands at is the row itself.
    Missing(&'static str),
    /// A row's or the manifest's `name` is empty or holds a `/`.
    BadName,
    /// No layer of the manifest holds its `name`.
    Unnamed,
    /// A second row of the name, which another row of the manifest has.
    NamedTwice(&'a str),
}

/// A refusal of a front's table: the layer it stands in, the event, the row's
/// place in that layer's array, where it is about a row, the dotted key it
/// stands at and what is wrong there.
pub struct BadRow<'a, St: Store> {
    layer: &'a Layer<'a, St>,
    event: &'a str,
    place: Maybe<usize>,
    key:   &'a str,
    fault: Fault<'a>,
}

impl<St: Store> Clone for BadRow<'_, St> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<St: Store> Copy for BadRow<'_, St> {}

impl<St: Store> fmt::Debug for BadRow<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BadRow")
            .field("layer", &self.layer.label())
            .field("event", &self.event)
            .field("place", &self.place)
            .field("key", &self.key)
            .field("fault", &self.fault)
            .finish()
    }
}

impl<'a, St: Store> BadRow<'a, St> {
    /// The refusal `fault` at `key` of `layer`, in the row at `place` of
    /// `event`.
    pub(crate) const fn new(
        layer: &'a Layer<'a, St>,
        event: &'a str,
        place: Maybe<usize>,
        key: &'a str,
        fault: Fault<'a>,
    ) -> Self {
        BadRow {
            layer,
            event,
            place,
            key,
            fault,
        }
    }

    /// The layer the refusal stands in.
    pub const fn layer(&self) -> &'a Layer<'a, St> {
        self.layer
    }

    /// The event, empty where the front's table itself is refused.
    pub const fn event(&self) -> &'a str {
        self.event
    }

    /// The row's place in its layer's array of the event, from 0.
    pub const fn place(&self) -> Maybe<usize> {
        self.place
    }

    /// The dotted key it stands at, as the layer's document spells it.
    pub const fn key(&self) -> &'a str {
        self.key
    }

    /// What is wrong there.
    pub const fn fault(&self) -> Fault<'a> {
        self.fault
    }
}

impl<St: Store> fmt::Display for BadRow<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let key = self.key;
        match self.fault {
            Fault::UnknownEvent => {
                write!(f, "{key}: the front declares no event {}", self.event)
            },
            Fault::UnknownKey => {
                write!(
                    f,
                    "{key} is neither a base key nor a key the front declares"
                )
            },
            Fault::NotRows => write!(f, "{key} holds no array of tables, which rows are"),
            Fault::WrongKind(bad) => write!(f, "{key}: {bad}"),
            Fault::PathsUntouched => write!(f, "{key}: the event {} touches no paths", self.event),
            Fault::StdinFixed => {
                write!(
                    f,
                    "{key}: the platform fixes the stdin of the event {}",
                    self.event
                )
            },
            Fault::RunsAttached => {
                write!(
                    f,
                    "{key}: the rows of the event {} may not run detached",
                    self.event
                )
            },
            Fault::NeverBlocks => {
                write!(
                    f,
                    "{key}: the event {} does not block, so nothing answers a miss",
                    self.event
                )
            },
            Fault::RunsDetached => {
                write!(
                    f,
                    "{key}: the row runs detached, so nothing answers its miss"
                )
            },
            Fault::EmptyRun => write!(f, "{key} names no program; a row runs one"),
            Fault::Missing(base) => write!(f, "{key} has no {base}; every row has one"),
            Fault::BadName => write!(f, "{key} is empty or holds a /, which joins full names"),
            Fault::Unnamed => f.write_str("the manifest has no name; every manifest has one"),
            Fault::NamedTwice(name) => {
                write!(f, "{key}: another row of the manifest is named {name}")
            },
        }
    }
}
