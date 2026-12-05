//! One walk of a stack's keys that answers each name once, where the layers
//! first hold it.

use core::fmt;

use notko::Maybe;
use renki_config::{Layer, Store, Walk};

/// What a key is named by, for a [`FirstSeen`] walk: `Isnt` where the walk
/// passes the key over.
pub(crate) trait Sighting<'a> {
    /// The name of `key`, borrowed from it.
    fn name(&self, key: &'a str) -> Maybe<&'a str>;
}

/// The keys of a stack's layers, lowest layer first and each layer's in its
/// order, answered only where no key before them in the walk has the same
/// name, with the layer, the key and the name. It remembers nothing, so
/// whether a name was met is asked again of the keys before.
pub(crate) struct FirstSeen<'a, St: Store, S> {
    layers:   &'a [Maybe<Layer<'a, St>>],
    sighting: S,
    layer:    usize,
    keys:     Maybe<St::Keys<'a>>,
    index:    usize,
}

impl<St: Store, S> fmt::Debug for FirstSeen<'_, St, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FirstSeen")
            .field("layer", &self.layer)
            .field("index", &self.index)
            .finish_non_exhaustive()
    }
}

impl<'a, St: Store, S: Sighting<'a>> FirstSeen<'a, St, S> {
    /// The walk of `layers`, naming each key by `sighting`.
    pub(crate) const fn new(layers: &'a [Maybe<Layer<'a, St>>], sighting: S) -> Self {
        FirstSeen {
            layers,
            sighting,
            layer: 0,
            keys: Maybe::Isnt,
            index: 0,
        }
    }

    /// Whether a key before the key at `index` of the current layer, in it or
    /// in a layer below, has the name `name`.
    fn met(&self, name: &str, index: usize) -> bool {
        for (at, slot) in self.layers.iter().enumerate().take(self.layer + 1) {
            let Maybe::Is(layer) = slot else {
                continue;
            };
            let mut keys = St::keys(layer.doc());
            let mut n = 0;
            while let Maybe::Is(key) = keys.step() {
                if at == self.layer && n == index {
                    break;
                }
                n += 1;
                if self.sighting.name(key) == Maybe::Is(name) {
                    return true;
                }
            }
        }
        false
    }
}

impl<'a, St: Store, S: Sighting<'a>> Walk for FirstSeen<'a, St, S> {
    type Item = (&'a Layer<'a, St>, &'a str, &'a str);

    fn step(&mut self) -> Maybe<Self::Item> {
        loop {
            let layers = self.layers;
            let Some(slot) = layers.get(self.layer) else {
                return Maybe::Isnt;
            };
            let Maybe::Is(layer) = slot else {
                self.layer += 1;
                continue;
            };
            if self.keys.isnt() {
                self.keys = Maybe::Is(St::keys(layer.doc()));
                self.index = 0;
            }
            let next = match &mut self.keys {
                Maybe::Is(keys) => keys.step(),
                Maybe::Isnt => Maybe::Isnt,
            };
            let Maybe::Is(key) = next else {
                self.layer += 1;
                self.keys = Maybe::Isnt;
                continue;
            };
            let index = self.index;
            self.index += 1;
            if let Maybe::Is(name) = self.sighting.name(key)
                && !self.met(name, index)
            {
                return Maybe::Is((layer, key, name));
            }
        }
    }
}
