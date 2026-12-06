//! A test's fixtures written one row a variant of an enum.

/// Declares `row_of` and `fixtures` from rows, each a variant's pattern and
/// its fixtures: `held!(<fixture type>, <enum>, <pattern> => [<fixture>, ..], ..)`.
///
/// `row_of` is a `match` over the enum with one arm for each row's pattern and
/// no other, so a variant no row names stops the build. It answers the text of
/// the pattern of the row the variant belongs to. `fixtures` lists every
/// fixture of every row with that text. Both come from the same rows, so no
/// list of names is written beside the `match`. A row written with a pattern
/// that matches more than one variant would build: no test holds that it is
/// not written.
macro_rules! held {
    ($fixture:ty, $variants:ty, $($pattern:pat => [$($case:expr),+ $(,)?]),+ $(,)?) => {
        /// The text of the pattern of the row `bad` belongs to.
        fn row_of(bad: &$variants) -> &'static str {
            match bad {
                $($pattern => stringify!($pattern),)+
            }
        }

        /// Every fixture of every row, with the text of its row's pattern.
        fn fixtures() -> Vec<(&'static str, $fixture)> {
            vec![$($((stringify!($pattern), $case),)+)+]
        }
    };
}
