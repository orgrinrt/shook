# Detached rows, a row's miss and its budget: what the trunk holds

The question: can a front's declaration mark an event whose rows may run
detached, and can a row say whether it may be detached, what a crash or a
time-out of it answers, and how long it may run. This reads what `shook-schema`
holds at `3806664` and what two platforms publish, before a round adds any of
it.

## What the crate holds

- An event's declaration holds `blocks`, `doors`, `paths` and `stdin` and
  nothing else: `Event` in `mock/crates/shook-schema/src/event.rs:13-18`,
  read by `Declaration::event` at `src/declaration.rs:199-221`, its keys
  checked by `event_key` at `src/declaration.rs:349-382`, which refuses any
  other field as an unknown key. Held by
  `a_declaration_answers_its_front_its_doors_and_each_event` and
  `an_unknown_key_is_refused_where_it_stands` in
  `tests/a_declaration_is_read_and_checked_whole.rs`. Nothing says whether an
  event's rows may run detached.
- A row's base keys are five, `BASE` at `src/row.rs:22`: `name`, `run`, `when`,
  `paths`, `stdin`. A key a row holds that is neither a base key nor one its
  front declares is refused, `check_key` at `src/check.rs:97-126`, held by
  `a_key_neither_base_nor_declared_is_refused` in
  `tests/a_front_s_table_is_checked_against_its_declaration.rs`. So `async`,
  `miss` or `budget` on a row is refused today as an unknown key.
- A front adds its own row keys as `[row.<key>] kind = "<kind>"`, a kind of
  renki-config's built by `Declared::named` (`src/declaration.rs:384-415`),
  and a declared key shadowing a base key is refused (`Shadows`). Held by
  `the_row_keys_are_answered_in_order_with_their_kinds` and
  `every_kind_renki_config_names_is_checked_as_a_row_key`. A key added to
  `BASE` is from then on refused as a front's own key.
- A closed word is declared with renki-config's `choices!` and read through
  `Choice`, and the crate maps the word to its variant: `StdinWords` and
  `Stdin` at `src/stdin.rs:9-49`, held by
  `tests/stdin_is_read_through_its_choice.rs`.
- No duration type is in the crate. renki-config's kinds at its trunk
  (`cd81c69`) and at the revision the workspace pins (`3be4785`) are `Bool`,
  `Int`, `Text`, `PathText`, `List`, `Choice` and `PredicateName`
  (`renki-config/src/kind.rs`); no kind reads a duration, and a literal is a
  boolean, a whole number, text or a list, with no fraction. `core::time::Duration`
  is in `core`, which a `no_std` crate reads.
- How a blocking event answers when a row crashes or runs too long is said
  nowhere: the design says rows' output and exits pass through and a front's
  own runner reads them the way its platform wants
  (`DESIGN.md.tmpl`, the section on a front's declaration).

## What the platforms publish

Claude Code, the hooks reference, <https://code.claude.com/docs/en/hooks.md>,
the copy fetched on 29 October 2026 and read on 5 December 2026:

- `async`, on a command hook, "If `true`, runs in the background without
  blocking"; "Async hooks can't block or control Claude's behavior". It is
  a field of the hook, open on every event, and the host does not enforce
  `timeout` on an async hook.
- `timeout`, "Seconds before canceling", a number, with defaults per hook
  type and lower ones on a few events (`UserPromptSubmit` 30, `MessageDisplay`
  10, `SessionEnd` a shared 1.5-second budget).
- `onFailure`, `"continue"` or `"block"`: whether the action goes ahead when
  the hook fails or times out. Unset, the action goes ahead on most events,
  "a policy hook with a wrong path or a crashing script then lets everything
  through".

git, githooks(5), <https://git-scm.com/docs/githooks>, the copy fetched on
5 September 2026 and read on 5 December 2026: no hook runs detached, no hook
has a time limit, and a hook that blocks stops the action by exiting
non-zero, so a crash of a blocking hook stops it.

## The gap

- The declaration has no mark of an event whose rows may run detached; one
  field beside `paths`, read the same way, is missing.
- A row has no key saying it runs detached, none saying what its crash or
  time-out answers, and none for how long it may run.
- A front's declaration says nothing of what a miss answers by default.
  Where the platforms differ (Claude Code goes ahead, git stops), a default
  taken from the platform makes a row fail open or shut by which front it
  sits under, not by what the row says.
- A duration is not a kind renki-config reads. A budget in whole seconds is
  an `Int` and the unit Claude Code's own field takes; a budget below a second
  cannot be written that way.
