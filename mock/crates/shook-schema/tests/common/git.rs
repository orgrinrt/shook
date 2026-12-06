//! The front `git` most tests declare.

/// A front `git` with the door `hook`, its event `pre-commit` blocking and
/// touching paths, `pre-push` blocking with its stdin fixed as `pass`,
/// `post-commit` not blocking, and the row keys `answers`, a `bool`, and
/// `colour`, a `text`.
pub const GIT: &str = "front = \"git\"\ndoors = [\"hook\"]\n\
    [events.pre-commit]\nblocks = true\ndoors = [\"hook\"]\npaths = true\n\
    [events.pre-push]\nblocks = true\ndoors = [\"hook\"]\nstdin = \"pass\"\n\
    [events.post-commit]\nblocks = false\ndoors = [\"hook\"]\n\
    [row.answers]\nkind = \"bool\"\n\
    [row.colour]\nkind = \"text\"\n";
