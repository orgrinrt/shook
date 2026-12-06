//! The text of a row and of a manifest holding one row on an event.

/// The text of one row of `event` of `front`, named `a` and running `a`, then
/// `extra`: more keys of the row, each ending its line, or nothing.
pub fn row(front: &str, event: &str, extra: &str) -> String {
    format!("[[{front}.{event}]]\nname = \"a\"\nrun = [\"a\"]\n{extra}")
}

/// The text of the manifest named `m` whose one row is [`row`] of `event` of
/// `front` with `extra`.
pub fn manifest(front: &str, event: &str, extra: &str) -> String {
    format!("name = \"m\"\n\n{}", row(front, event, extra))
}
