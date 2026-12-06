//! The text of a row and of a manifest holding rows.

/// The text of one row of `event` of `front`, named `a` and running `a`, then
/// `extra`: more keys of the row, each ending its line, or nothing.
pub fn row(front: &str, event: &str, extra: &str) -> String {
    format!("[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

/// The text of the manifest named `m` holding `rows`, a text of rows already
/// built, as [`row`] writes one or several joined.
pub fn manifest_of(rows: &str) -> String {
    format!("name = \"m\"\n\n{rows}")
}

/// The text of the manifest named `m` whose one row is [`row`] of `event` of
/// `front` with `extra`.
pub fn manifest(front: &str, event: &str, extra: &str) -> String {
    manifest_of(&row(front, event, extra))
}
