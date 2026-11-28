//! The tables at the top of a manifest that no declaration handed in covers.

use core::fmt;

use notko::Maybe;
use renki_config::{Layer, Stack, Store, Walk};

use crate::dotted::split;

/// The keys at the top of a manifest's layers that are none of `meta`,
/// `name` and `shook` and that `covered` does not answer for, each once, in
/// the order the layers first hold it, lowest first, with the layer and the
/// dotted key it is first met at. A front table is only known to be one when
/// its declaration is handed in, so a reader that knows the fronts names
/// these, a misspelt front name among them.
pub struct Unchecked<'a, St: Store, F> {
    layers:  &'a [Maybe<Layer<'a, St>>],
    covered: F,
    layer:   usize,
    keys:    Maybe<St::Keys<'a>>,
    seen:    usize,
}

impl<St: Store, F> fmt::Debug for Unchecked<'_, St, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Unchecked")
            .field("layer", &self.layer)
            .finish_non_exhaustive()
    }
}

impl<'a, St: Store, F: FnMut(&str) -> bool> Unchecked<'a, St, F> {
    /// The keys of `stack` that are no front table `covered` answers for.
    pub fn new(stack: &Stack<'a, St>, covered: F) -> Self {
        Unchecked {
            layers: stack.layers(),
            covered,
            layer: 0,
            keys: Maybe::Isnt,
            seen: 0,
        }
    }
}

impl<'a, St: Store, F: FnMut(&str) -> bool> Walk for Unchecked<'a, St, F> {
    type Item = (&'a Layer<'a, St>, &'a str);

    fn step(&mut self) -> Maybe<Self::Item> {
        loop {
            if let (Maybe::Is(keys), Some(Maybe::Is(layer))) =
                (&mut self.keys, self.layers.get(self.layer))
            {
                while let Maybe::Is(key) = keys.step() {
                    self.seen += 1;
                    let top = split(key).0;
                    if matches!(top, "meta" | "name" | "shook") || (self.covered)(top) {
                        continue;
                    }
                    if !held_before(self.layers, top, self.layer, self.seen - 1) {
                        return Maybe::Is((layer, key));
                    }
                }
            }
            if self.keys.is() {
                self.layer += 1;
            }
            self.seen = 0;
            match self.layers.get(self.layer) {
                Some(Maybe::Is(layer)) => self.keys = Maybe::Is(St::keys(layer.doc())),
                Some(Maybe::Isnt) => {
                    self.keys = Maybe::Isnt;
                    self.layer += 1;
                },
                None => return Maybe::Isnt,
            }
        }
    }
}

/// Whether a key of `layers` before key `index` of layer `layer` sits under
/// the top-level key `top`.
fn held_before<St: Store>(
    layers: &[Maybe<Layer<'_, St>>],
    top: &str,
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
            if split(key).0 == top {
                return true;
            }
        }
    }
    false
}
