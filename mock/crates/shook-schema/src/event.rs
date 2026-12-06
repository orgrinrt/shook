//! What a front's declaration says of one event, and the walk of a list of
//! doors.

use core::fmt;

use notko::Maybe;
use renki_config::{Literal, Store, Walk, dotted};

use crate::{Declaration, Stdin};

/// What a declaration says of one event: whether it blocks, the doors it
/// comes through, whether it touches paths, the stdin its platform fixes and
/// whether a row on it may run detached.
pub struct Event<'a, St: Store> {
    blocks: bool,
    doors:  St::List<'a>,
    paths:  bool,
    stdin:  Maybe<Stdin>,
    detach: bool,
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
            .field("detach", &self.detach)
            .finish()
    }
}

impl<'a, St: Store> Event<'a, St> {
    /// The event a declaration holds, its fields already checked.
    pub(crate) const fn new(
        blocks: bool,
        doors: St::List<'a>,
        paths: bool,
        stdin: Maybe<Stdin>,
        detach: bool,
    ) -> Self {
        Event {
            blocks,
            doors,
            paths,
            stdin,
            detach,
        }
    }

    /// Whether the event can stop what it runs for.
    pub const fn blocks(&self) -> bool {
        self.blocks
    }

    /// The front's doors the event comes through, in the declaration's order.
    pub fn doors(&self) -> Doors<'a, St> {
        Doors::of(self.doors)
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

    /// Whether a row on the event may run detached, so a row may name
    /// `async`.
    pub const fn may_detach(&self) -> bool {
        self.detach
    }
}

/// Every event a declaration holds, each once, as its name and what the
/// declaration says of it, in the order the store lists the events' `blocks`
/// keys. A declaration is only built by reading it, which refuses an event it
/// cannot read, so each one this walks is one [`Declaration::event`] answers.
///
/// An event is found at its `blocks` key, which a read declaration holds once
/// for every event, so the walk keeps no memory of the names it met.
pub struct Events<'a, St: Store> {
    declaration: Declaration<'a, St>,
    keys:        St::Keys<'a>,
}

impl<'a, St: Store> Events<'a, St> {
    /// The events `declaration` holds.
    pub(crate) fn of(declaration: Declaration<'a, St>) -> Self {
        Events {
            keys: St::keys(declaration.doc()),
            declaration,
        }
    }
}

impl<St: Store> fmt::Debug for Events<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Events")
            .field("front", &self.declaration.front())
            .finish_non_exhaustive()
    }
}

impl<'a, St: Store> Walk for Events<'a, St> {
    type Item = (&'a str, Event<'a, St>);

    fn step(&mut self) -> Maybe<Self::Item> {
        while let Maybe::Is(key) = self.keys.step() {
            if let Maybe::Is(rest) = dotted::below(key, "events")
                && let (name, "blocks") = dotted::split(rest)
                && let Maybe::Is(event) = self.declaration.event(name)
            {
                return Maybe::Is((name, event));
            }
        }
        Maybe::Isnt
    }
}

/// The names of a list of doors, in its order.
pub struct Doors<'a, St: Store> {
    items: St::Items<'a>,
}

impl<'a, St: Store> Doors<'a, St> {
    /// The names `list` holds, checked as doors when its declaration was read.
    pub(crate) fn of(list: St::List<'a>) -> Self {
        Doors {
            items: St::items(list),
        }
    }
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
