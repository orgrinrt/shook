# What the hooks page says of a detached hook and its timeout

The earlier note, `202612051714_detached-rows-miss-and-budget.md`, says the host does not enforce `timeout` on an async hook, and names the page without the sentence. This note gives it. It adds to that note and edits none of it.

## The page

Claude Code, the hooks reference, <https://code.claude.com/docs/en/hooks.md>, the copy fetched on 29 October 2026 and read on 6 December 2026. Nothing was fetched again.

## The sentences

Under the heading "Run hooks in the background", in its subsection "Configure an async hook", the copy says:

> Once an async hook is running in the background, Claude Code doesn't enforce `timeout` on it. Claude Code still enforces `timeout` on a hook you run with `asyncRewake`.

In the table of the common fields of a hook, the row for `timeout` says, before its defaults:

> Seconds before canceling. Claude Code doesn't enforce it on a command hook you run with `async: true`.

## What they do and do not show

- Shown: a command hook run with `async: true` is not held to its `timeout` by the host. The earlier note's sentence rests on these two.
- Shown, and narrower than that sentence: the host does hold a hook run with `asyncRewake` to its `timeout`, so "an async hook" is the `async: true` kind alone. The copy also says the `async` field is only available on command hooks.
- Not shown: anything about a host other than Claude Code. The earlier note's statement about git rests on a different page and is not read here.
- Not checked here: the earlier note's remark in the same paragraph that `async` is open on every event.
