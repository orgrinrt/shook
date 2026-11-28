//! Reading a dotted key a store spells whole, `git.pre-commit.0.run`, by its
//! segments, borrowing the key and composing none.

use notko::Maybe;

/// The rest of `key` after the dotted prefix `head`, where `key` is `head`
/// itself (an empty rest) or sits under it.
pub(crate) fn under<'k>(key: &'k str, head: &str) -> Maybe<&'k str> {
    let Some(rest) = key.strip_prefix(head) else {
        return Maybe::Isnt;
    };
    if rest.is_empty() {
        return Maybe::Is(rest);
    }
    match rest.strip_prefix('.') {
        Some(r) => Maybe::Is(r),
        None => Maybe::Isnt,
    }
}

/// The first segment of `key` and the rest after its dot, empty where there
/// is none.
pub(crate) fn split(key: &str) -> (&str, &str) {
    key.split_once('.').unwrap_or((key, ""))
}

/// The prefix of `key` that is its first `segments` segments.
pub(crate) fn first(key: &str, segments: usize) -> &str {
    match key.match_indices('.').nth(segments.saturating_sub(1)) {
        Some((at, _)) => &key[.. at],
        None => key,
    }
}

/// Whether the dotted key `key` is `front.event` and nothing more, or sits
/// under it.
pub(crate) fn is_event(key: &str, front: &str, event: &str) -> bool {
    under(key, front).is_some_and(|rest| {
        let (seg, _) = split(rest);
        !rest.is_empty() && seg == event
    })
}
