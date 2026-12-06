//! A front's table checked against the front's declaration.

use notko::{Maybe, Outcome};
use renki_config::{FirstHeld, Layer, Naming, Shape, Stack, Store, Walk, dotted};

use crate::row::base_of;
use crate::unchecked::Top;
use crate::{BadRow, Declaration, Event, Fault, Row, Rows};

/// Walk the front's table of every layer of `stack` against `declaration`
/// and answer the first refusal in the file's order, lowest layer first: an
/// event the declaration does not name or one holding no rows; a key a row
/// holds that is neither a base key nor one the declaration names; a value of
/// the wrong kind; `paths` on an event that touches none; `stdin` on an event
/// the platform fixes; `async` on an event whose rows may not run detached;
/// `miss` on an event that does not block, or on a row that runs detached,
/// each as its own fault; a `budget` that holds no time; a row
/// with no `name` or no `run`, a name outside its grammar, a `run` with no
/// program. Then two rows of one name in the manifest, over the rows the merge
/// leaves, at the second.
pub fn check<'a, St: Store>(
    declaration: &Declaration<'_, St>,
    stack: &Stack<'a, St>,
) -> Outcome<(), BadRow<'a, St>> {
    for slot in stack.layers() {
        if let Maybe::Is(layer) = slot
            && let Outcome::Err(e) = check_layer(declaration, layer)
        {
            return Outcome::Err(e);
        }
    }
    duplicates(declaration, stack)
}

/// The front's table of one layer, key by key in the layer's order.
fn check_layer<'a, St: Store>(
    declaration: &Declaration<'_, St>,
    layer: &'a Layer<'a, St>,
) -> Outcome<(), BadRow<'a, St>> {
    let front = declaration.front();
    let mut current: Maybe<Row<'a, St>> = Maybe::Isnt;
    let mut keys = St::keys(layer.doc());
    while let Maybe::Is(key) = keys.step() {
        let Maybe::Is(rest) = dotted::under(key, front) else {
            continue;
        };
        if rest.is_empty() {
            return Outcome::Err(BadRow::new(layer, "", Maybe::Isnt, key, Fault::NotRows));
        }
        let (event, after) = dotted::split(rest);
        let Maybe::Is(rule) = declaration.event(event) else {
            return Outcome::Err(BadRow::new(
                layer,
                event,
                Maybe::Isnt,
                key,
                Fault::UnknownEvent,
            ));
        };
        let event_key = dotted::first(key, 2);
        let (place, field) = dotted::split(after);
        let rows = match St::shape(layer.doc(), event_key) {
            Maybe::Is(Shape::Tables) => place.parse::<usize>().ok(),
            Maybe::Is(Shape::Empty) => continue,
            _ => None,
        };
        let Some(place) = rows else {
            return Outcome::Err(BadRow::new(
                layer,
                event,
                Maybe::Isnt,
                event_key,
                Fault::NotRows,
            ));
        };
        let row = Row::new(layer, event, place, dotted::first(key, 3));
        let same = matches!(current, Maybe::Is(c) if c.key() == row.key());
        if !same {
            if let Maybe::Is(done) = current
                && let Outcome::Err(e) = complete(&done)
            {
                return Outcome::Err(e);
            }
            current = Maybe::Is(row);
        }
        if !field.is_empty()
            && let Outcome::Err(e) = check_key(declaration, &rule, &row, field, key)
        {
            return Outcome::Err(e);
        }
    }
    match current {
        Maybe::Is(done) => complete(&done),
        Maybe::Isnt => Outcome::Ok(()),
    }
}

/// One key of a row: a base key read by its kind, or a key the declaration
/// names checked by the kind it declares.
fn check_key<'a, St: Store>(
    declaration: &Declaration<'_, St>,
    rule: &Event<'_, St>,
    row: &Row<'a, St>,
    field: &'a str,
    key: &'a str,
) -> Outcome<(), BadRow<'a, St>> {
    match base_of(field) {
        Maybe::Is(base) if base != field => Outcome::Err(row.refuse(key, Fault::UnknownKey)),
        Maybe::Is("name") => row.name().and_then(|_| Outcome::Ok(())),
        Maybe::Is("run") => row.run().and_then(|_| Outcome::Ok(())),
        Maybe::Is("when") => row.when().and_then(|_| Outcome::Ok(())),
        Maybe::Is("paths") if !rule.paths() => Outcome::Err(row.refuse(key, Fault::PathsUntouched)),
        Maybe::Is("paths") => row.paths().and_then(|_| Outcome::Ok(())),
        Maybe::Is("stdin") if rule.stdin().is() => Outcome::Err(row.refuse(key, Fault::StdinFixed)),
        Maybe::Is("stdin") => row.stdin().and_then(|_| Outcome::Ok(())),
        Maybe::Is("async") => row.detached(rule).and_then(|_| Outcome::Ok(())),
        Maybe::Is("miss") => row.miss(rule).and_then(|_| Outcome::Ok(())),
        Maybe::Is(_) => row.budget().and_then(|_| Outcome::Ok(())),
        Maybe::Isnt => {
            let Maybe::Is(declared) = declaration.row_key(field) else {
                return Outcome::Err(row.refuse(key, Fault::UnknownKey));
            };
            let Maybe::Is(value) = St::get(row.layer().doc(), key) else {
                return Outcome::Err(row.refuse(key, Fault::UnknownKey));
            };
            match declared.check_literal(value) {
                Outcome::Ok(()) => Outcome::Ok(()),
                Outcome::Err(bad) => Outcome::Err(row.refuse(key, Fault::WrongKind(bad))),
            }
        },
    }
}

/// A row that has ended: it has a `name` and a `run`.
fn complete<'a, St: Store>(row: &Row<'a, St>) -> Outcome<(), BadRow<'a, St>> {
    match row.name() {
        Outcome::Ok(_) => row.run().and_then(|_| Outcome::Ok(())),
        Outcome::Err(e) => Outcome::Err(e),
    }
}

/// Two rows of one name among every row of the manifest the merge leaves, one
/// of them the front's, refused at the second one's name. `name` is a base
/// key every row has, so another front's row is read without its
/// declaration; one whose name does not read is that front's to refuse.
fn duplicates<'a, St: Store>(
    declaration: &Declaration<'_, St>,
    stack: &Stack<'a, St>,
) -> Outcome<(), BadRow<'a, St>> {
    let front = declaration.front();
    let ours = |row: &Row<'a, St>| dotted::split(row.key()).0 == front;
    let mut later = ManifestRows::new(stack);
    let mut at = 0;
    while let Maybe::Is(row) = later.step() {
        let name = match row.name() {
            Outcome::Ok(name) => Maybe::Is(name),
            Outcome::Err(e) if ours(&row) => return Outcome::Err(e),
            Outcome::Err(_) => Maybe::Isnt,
        };
        if let Maybe::Is(name) = name {
            let mut earlier = ManifestRows::new(stack);
            for _ in 0 .. at {
                let Maybe::Is(before) = earlier.step() else {
                    break;
                };
                if (ours(&row) || ours(&before))
                    && let Outcome::Ok(other) = before.name()
                    && other == name
                    && let Maybe::Is((key, _)) = row.get("name")
                {
                    return Outcome::Err(row.refuse(key, Fault::NamedTwice(name)));
                }
            }
        }
        at += 1;
    }
    Outcome::Ok(())
}

/// Every row of a manifest the merge leaves: each table at its top but `meta`
/// and `name`, in the order the layers first hold it, and its rows as
/// [`FrontRows`] walks them.
pub(crate) struct ManifestRows<'a, 's, St: Store> {
    stack:  &'s Stack<'a, St>,
    fronts: FirstHeld<'a, St, Top<fn(&str) -> bool>>,
    rows:   Maybe<FrontRows<'a, 's, St>>,
}

impl<'a, 's, St: Store> ManifestRows<'a, 's, St> {
    /// The rows of every table of `stack`.
    pub(crate) fn new(stack: &'s Stack<'a, St>) -> Self {
        let none: fn(&str) -> bool = |_| false;
        ManifestRows {
            stack,
            fronts: FirstHeld::new(stack.layers(), Top::new(none)),
            rows: Maybe::Isnt,
        }
    }
}

impl<'a, St: Store> Walk for ManifestRows<'a, '_, St> {
    type Item = Row<'a, St>;

    fn step(&mut self) -> Maybe<Row<'a, St>> {
        loop {
            if let Maybe::Is(rows) = &mut self.rows
                && let Maybe::Is(row) = rows.step()
            {
                return Maybe::Is(row);
            }
            let Maybe::Is((front, ..)) = self.fronts.step() else {
                return Maybe::Isnt;
            };
            self.rows = Maybe::Is(FrontRows::new(self.stack, front));
        }
    }
}

/// Every row of a front's table the merge leaves: each event in the order
/// the layers first name it, lowest first, and its rows as [`Rows`] walks
/// them.
pub(crate) struct FrontRows<'a, 's, St: Store> {
    stack:  &'s Stack<'a, St>,
    front:  &'s str,
    events: FirstHeld<'a, St, EventOf<'s>>,
    rows:   Maybe<Rows<'a, St>>,
}

impl<'a, 's, St: Store> FrontRows<'a, 's, St> {
    /// The rows of the front `front` over `stack`.
    pub(crate) fn new(stack: &'s Stack<'a, St>, front: &'s str) -> Self {
        FrontRows {
            stack,
            front,
            events: FirstHeld::new(stack.layers(), EventOf {
                front,
            }),
            rows: Maybe::Isnt,
        }
    }
}

impl<'a, St: Store> Walk for FrontRows<'a, '_, St> {
    type Item = Row<'a, St>;

    fn step(&mut self) -> Maybe<Row<'a, St>> {
        loop {
            if let Maybe::Is(rows) = &mut self.rows
                && let Maybe::Is(row) = rows.step()
            {
                return Maybe::Is(row);
            }
            let Maybe::Is((event, ..)) = self.events.step() else {
                return Maybe::Isnt;
            };
            self.rows = match Rows::new(self.stack, self.front, event) {
                Outcome::Ok(rows) => Maybe::Is(rows),
                Outcome::Err(_) => Maybe::Isnt,
            };
        }
    }
}

/// A key named by the event it sits under in the table of `front`.
pub(crate) struct EventOf<'s> {
    front: &'s str,
}

impl<'a> Naming<'a> for EventOf<'_> {
    fn name(&self, key: &'a str) -> Maybe<&'a str> {
        dotted::below(key, self.front).map(|rest| dotted::split(rest).0)
    }
}
