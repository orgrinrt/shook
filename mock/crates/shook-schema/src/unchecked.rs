//! The tables at the top of a manifest that no declaration handed in covers.

use core::fmt;

use notko::Maybe;
use renki_config::{Layer, Stack, Store, Walk, dotted};

use crate::seen::{FirstSeen, Sighting};

/// The keys at the top of a manifest's layers that are neither `meta` nor
/// `name` and that `covered` does not answer for, each once, in the order the
/// layers first hold it, lowest first, with the layer and the dotted key it is
/// first met at. A front table is only known to be one when its declaration
/// is handed in, so a reader that knows the fronts names these, a misspelt
/// front name among them.
pub struct Unchecked<'a, St: Store, F> {
    walk: FirstSeen<'a, St, Top<F>>,
}

impl<St: Store, F> fmt::Debug for Unchecked<'_, St, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Unchecked")
            .field("walk", &self.walk)
            .finish()
    }
}

impl<'a, St: Store, F: Fn(&str) -> bool> Unchecked<'a, St, F> {
    /// The keys of `stack` that are no front table `covered` answers for.
    pub fn new(stack: &Stack<'a, St>, covered: F) -> Self {
        Unchecked {
            walk: FirstSeen::new(stack.layers(), Top {
                covered,
            }),
        }
    }
}

impl<'a, St: Store, F: Fn(&str) -> bool> Walk for Unchecked<'a, St, F> {
    type Item = (&'a Layer<'a, St>, &'a str);

    fn step(&mut self) -> Maybe<Self::Item> {
        self.walk.step().map(|(layer, key, _)| (layer, key))
    }
}

/// A key named by its top segment, where that is no `meta`, no `name` and no
/// front `covered` answers for.
struct Top<F> {
    covered: F,
}

impl<'a, F: Fn(&str) -> bool> Sighting<'a> for Top<F> {
    fn name(&self, key: &'a str) -> Maybe<&'a str> {
        let (top, _) = dotted::split(key);
        if matches!(top, "meta" | "name") || (self.covered)(top) {
            return Maybe::Isnt;
        }
        Maybe::Is(top)
    }
}
