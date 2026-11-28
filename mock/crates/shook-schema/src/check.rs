//! A front's table checked against the front's declaration.

use notko::{Maybe, Outcome};
use renki_config::{Layer, Shape, Stack, Store, Walk};

use crate::dotted::{first, split, under};
use crate::row::base_of;
use crate::{BadRow, Declaration, Event, Fault, Row, Rows};

/// Walk the front's table of every layer of `stack` against `declaration`
/// and answer the first refusal in the file's order, lowest layer first: an
/// event the declaration does not name; a key a row holds that is neither a
/// base key nor one the declaration names; a value of the wrong kind,
/// a newline in an argument, a glob or a name among them; `paths` on an
/// event that touches none; `stdin` on an event the platform fixes; a row
/// with no `name` or no `run`. Then two rows of one name in the manifest,
/// over the rows the merge leaves, at the second.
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
    let depth = front.split('.').count();
    let mut current: Maybe<Row<'a, St>> = Maybe::Isnt;
    let mut keys = St::keys(layer.doc());
    while let Maybe::Is(key) = keys.step() {
        let Maybe::Is(rest) = under(key, front) else {
            continue;
        };
        if rest.is_empty() {
            return Outcome::Err(BadRow::new(layer, "", Maybe::Isnt, key, Fault::NotRows));
        }
        let (event, after) = split(rest);
        let Maybe::Is(rule) = declaration.event(event) else {
            return Outcome::Err(BadRow::new(
                layer,
                event,
                Maybe::Isnt,
                key,
                Fault::UnknownEvent,
            ));
        };
        let event_key = first(key, depth + 1);
        let (place, field) = split(after);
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
        let row = Row::new(layer, event, place, first(key, depth + 2));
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
    rule: &Event,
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
        Maybe::Is(_) => row.stdin().and_then(|_| Outcome::Ok(())),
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

/// Two rows of one name among the rows the merge leaves, every event of the
/// front taken, refused at the second one's name.
fn duplicates<'a, St: Store>(
    declaration: &Declaration<'_, St>,
    stack: &Stack<'a, St>,
) -> Outcome<(), BadRow<'a, St>> {
    let front = declaration.front();
    let mut later = FrontRows::new(stack, front);
    let mut at = 0;
    while let Maybe::Is(row) = later.step() {
        let name = match row.name() {
            Outcome::Ok(name) => name,
            Outcome::Err(e) => return Outcome::Err(e),
        };
        let mut earlier = FrontRows::new(stack, front);
        for _ in 0 .. at {
            let Maybe::Is(before) = earlier.step() else {
                break;
            };
            if let Outcome::Ok(other) = before.name()
                && other == name
                && let Maybe::Is((key, _)) = row.get("name")
            {
                return Outcome::Err(row.refuse(key, Fault::NamedTwice(name)));
            }
        }
        at += 1;
    }
    Outcome::Ok(())
}

/// Every row of a front's table the merge leaves: each event in the order
/// the layers first name it, lowest first, and its rows as [`Rows`] walks
/// them.
struct FrontRows<'a, 's, St: Store> {
    stack: &'s Stack<'a, St>,
    front: &'s str,
    layer: usize,
    keys:  Maybe<St::Keys<'a>>,
    seen:  usize,
    rows:  Maybe<Rows<'a, St>>,
}

impl<'a, 's, St: Store> FrontRows<'a, 's, St> {
    fn new(stack: &'s Stack<'a, St>, front: &'s str) -> Self {
        FrontRows {
            stack,
            front,
            layer: 0,
            keys: Maybe::Isnt,
            seen: 0,
            rows: Maybe::Isnt,
        }
    }

    /// The next event, in the order the layers first name it.
    fn next_event(&mut self) -> Maybe<&'a str> {
        let layers = self.stack.layers();
        loop {
            if let Maybe::Is(keys) = &mut self.keys {
                while let Maybe::Is(key) = keys.step() {
                    self.seen += 1;
                    if let Maybe::Is(rest) = under(key, self.front)
                        && !rest.is_empty()
                    {
                        let event = split(rest).0;
                        if !named_before(layers, self.front, event, self.layer, self.seen - 1) {
                            return Maybe::Is(event);
                        }
                    }
                }
                self.layer += 1;
                self.keys = Maybe::Isnt;
            }
            let Some(slot) = layers.get(self.layer) else {
                return Maybe::Isnt;
            };
            self.seen = 0;
            match slot {
                Maybe::Is(layer) => self.keys = Maybe::Is(St::keys(layer.doc())),
                Maybe::Isnt => self.layer += 1,
            }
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
            let Maybe::Is(event) = self.next_event() else {
                return Maybe::Isnt;
            };
            self.rows = match Rows::new(self.stack, self.front, event) {
                Outcome::Ok(rows) => Maybe::Is(rows),
                Outcome::Err(_) => Maybe::Isnt,
            };
        }
    }
}

/// Whether a key of `layers` before key `index` of layer `layer` names the
/// event `event` of `front`.
fn named_before<St: Store>(
    layers: &[Maybe<Layer<'_, St>>],
    front: &str,
    event: &str,
    layer: usize,
    index: usize,
) -> bool {
    for (i, slot) in layers.iter().enumerate().take(layer + 1) {
        let Maybe::Is(l) = slot else {
            continue;
        };
        let mut keys = St::keys(l.doc());
        let mut n = 0;
        while let Maybe::Is(key) = keys.step() {
            if i == layer && n == index {
                break;
            }
            n += 1;
            if under(key, front).is_some_and(|rest| !rest.is_empty() && split(rest).0 == event) {
                return true;
            }
        }
    }
    false
}
