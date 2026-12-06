//! A test's fixtures written one row a variant of an enum.

/// Declares `row_of` and `fixtures` from rows, each a variant's pattern and
/// its fixtures: `held!(<fixture type>, <enum>, <pattern> => [<fixture>, ..], ..)`.
///
/// `row_of` is a `match` over the enum with one arm for each row's pattern and
/// no other, so a variant no row names stops the build, and so does a row that
/// can never match, which the `match` refuses at error. It answers the text of
/// the pattern of the row the variant belongs to. `fixtures` lists every
/// fixture of every row with that text. Both come from the same rows, so no
/// list of names is written beside the `match`. A row whose pattern matches
/// more than one variant, a wildcard or an or-pattern, is the hole the macro
/// leaves: it builds where it stands for a variant with no fixture of its own,
/// and no test holds that it is not written.
macro_rules! held {
    ($fixture:ty, $variants:ty, $($pattern:pat => [$($case:expr),+ $(,)?]),+ $(,)?) => {
        /// The text of the pattern of the row `bad` belongs to.
        #[deny(unreachable_patterns)]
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
