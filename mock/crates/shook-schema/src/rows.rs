//! An event's rows walked over a checked stack, layer by layer.

use core::fmt;

use notko::{Maybe, Outcome};
use renki_config::{BadStack, Layer, ListRun, Literal, Stack, Store, Value, Walk, dotted, stacked};

use crate::Row;

/// The rows of one event of one front over a checked stack, layer by layer as
/// `renki_config::stacked` hands the event's list, lowest first: a layer's
/// rows come after the ones below it, and a `meta.replace` of the event takes
/// them over whole. The order they run in is the reader's to sort.
pub struct Rows<'a, St: Store> {
    layers:  &'a [Maybe<Layer<'a, St>>],
    event:   &'a str,
    key:     &'a str,
    run:     Maybe<ListRun<'a, St>>,
    next_at: usize,
    walking: Maybe<(&'a Layer<'a, St>, St::Keys<'a>)>,
    last:    Maybe<usize>,
}

impl<St: Store> fmt::Debug for Rows<'_, St> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rows")
            .field("event", &self.key)
            .finish_non_exhaustive()
    }
}

impl<'a, St: Store> Rows<'a, St> {
    /// The rows of the event `event` of the front `front` over `stack`.
    pub fn new(stack: &Stack<'a, St>, front: &str, event: &str) -> Outcome<Self, BadStack<'a, St>> {
        let layers = stack.layers();
        let mut rows = Rows {
            layers,
            event: "",
            key: "",
            run: Maybe::Isnt,
            next_at: 0,
            walking: Maybe::Isnt,
            last: Maybe::Isnt,
        };
        let Maybe::Is(key) = event_key(layers, front, event) else {
            return Outcome::Ok(rows);
        };
        rows.key = key;
        rows.event = dotted::split(dotted::split(key).1).0;
        match stacked(stack, key) {
            Outcome::Ok(Maybe::Is((_, Value::Run(run)))) => rows.run = Maybe::Is(run),
            Outcome::Ok(_) => {},
            Outcome::Err(e) => return Outcome::Err(e),
        }
        Outcome::Ok(rows)
    }

    /// The layer holding `list` at the event's key, from where the last one
    /// was found.
    fn layer_of(&mut self, list: St::List<'a>) -> Maybe<&'a Layer<'a, St>> {
        while let Some(slot) = self.layers.get(self.next_at) {
            self.next_at += 1;
            if let Maybe::Is(layer) = slot
                && St::get(layer.doc(), self.key) == Maybe::Is(Literal::List(list))
            {
                return Maybe::Is(layer);
            }
        }
        Maybe::Isnt
    }
}

impl<'a, St: Store> Walk for Rows<'a, St> {
    type Item = Row<'a, St>;

    fn step(&mut self) -> Maybe<Row<'a, St>> {
        loop {
            if let Maybe::Is((layer, keys)) = &mut self.walking {
                let layer: &'a Layer<'a, St> = layer;
                while let Maybe::Is(key) = keys.step() {
                    let Maybe::Is(rest) = dotted::below(key, self.key) else {
                        continue;
                    };
                    let (seg, _) = dotted::split(rest);
                    let Ok(place) = seg.parse::<usize>() else {
                        continue;
                    };
                    if self.last == Maybe::Is(place) {
                        continue;
                    }
                    self.last = Maybe::Is(place);
                    let prefix = dotted::first(key, 3);
                    return Maybe::Is(Row::new(layer, self.event, place, prefix));
                }
            }
            let Maybe::Is(run) = &mut self.run else {
                return Maybe::Isnt;
            };
            let Some(list) = run.next() else {
                return Maybe::Isnt;
            };
            let Maybe::Is(layer) = self.layer_of(list) else {
                return Maybe::Isnt;
            };
            self.walking = Maybe::Is((layer, St::keys(layer.doc())));
            self.last = Maybe::Isnt;
        }
    }
}

/// The key `<front>.<event>` as some layer of `layers` spells it, borrowed
/// from that layer.
pub(crate) fn event_key<'a, St: Store>(
    layers: &'a [Maybe<Layer<'a, St>>],
    front: &str,
    event: &str,
) -> Maybe<&'a str> {
    for slot in layers {
        let Maybe::Is(layer) = slot else {
            continue;
        };
        let mut keys = St::keys(layer.doc());
        while let Maybe::Is(key) = keys.step() {
            if dotted::below(key, front).is_some_and(|rest| dotted::split(rest).0 == event) {
                return Maybe::Is(dotted::first(key, 2));
            }
        }
    }
    Maybe::Isnt
}
