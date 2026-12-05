//! The tables at the top of a manifest that no declaration handed in covers.

use core::fmt;

use notko::Maybe;
use renki_config::{FirstHeld, Layer, Naming, Stack, Store, Walk, dotted};

/// The keys at the top of a manifest's layers that are neither `meta` nor
/// `name` and that `covered` does not answer for, each once, in the order the
/// layers first hold it, lowest first, with the layer and the dotted key it is
/// first met at. A front table is only known to be one when its declaration
/// is handed in, so a reader that knows the fronts names these, a misspelt
/// front name among them.
pub struct Unchecked<'a, St: Store, F> {
    walk: FirstHeld<'a, St, Top<F>>,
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
            walk: FirstHeld::new(stack.layers(), Top::new(covered)),
        }
    }
}

impl<'a, St: Store, F: Fn(&str) -> bool> Walk for Unchecked<'a, St, F> {
    type Item = (&'a Layer<'a, St>, &'a str);

    fn step(&mut self) -> Maybe<Self::Item> {
        self.walk.step().map(|(_, key, layer)| (layer, key))
    }
}

/// A key named by its top segment, where that is no manifest's `name` and no
/// table `covered` answers for; renki's walk passes `meta` over itself.
pub(crate) struct Top<F> {
    covered: F,
}

impl<F: Fn(&str) -> bool> Top<F> {
    /// The naming leaving out the tables `covered` answers for.
    pub(crate) const fn new(covered: F) -> Self {
        Top {
            covered,
        }
    }
}

impl<'a, F: Fn(&str) -> bool> Naming<'a> for Top<F> {
    fn name(&self, key: &'a str) -> Maybe<&'a str> {
        let (top, _) = dotted::split(key);
        if top == "name" || (self.covered)(top) {
            return Maybe::Isnt;
        }
        Maybe::Is(top)
    }
}
