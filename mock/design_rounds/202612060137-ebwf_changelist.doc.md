# doc changelist

Descends from `202612060137-ebwf_topic.what-a-front-takes-from-the-schema.md`, which it consumes whole. No other flat topic is in `design_rounds/`, on this branch or on any branch of the remote. The round adds to the closed round `202612060007-bk7o`, whose files stay as they are.

## What lands

- CHANGE `mock/crates/shook-schema/DESIGN.md.tmpl`:
  - `A front's declaration`: `Declaration::events` and `Events`, the walk of every event a declaration holds as its name and its `Event`, each once, found at its `blocks` key so the walk keeps no memory of what it met, and what a walk costs, about five passes of the document's keys for each event, since each is read through `Declaration::event`; the order it keeps, which is the store's order of those keys and for a declaration written as tables the order of its tables; that a `Declaration` is only built by `Declaration::read`, which refuses an event it cannot read, so every event the walk hands out is one `Declaration::event` answers; a declaration with no event walks none.
  - `Checking a front's table`: the refusals of a declaration and of a row are held by variant, each by a fixture in a test with a `match` that names every variant and no other arm, so a variant added stops the build until it has one; the tests are named.
  - `Testing a front`, new: `shook-schema-testing` is the crate beside this one that holds what a test of a front takes of the schema, taken as a dev-dependency; why it is a crate beside this one and no feature of it; this crate's own tests take it and keep no copy.
- ADD `mock/crates/shook-schema-testing/README.md.tmpl`, `DESIGN.md.tmpl`: the crate's purpose in a few lines, and its design: what it holds, what each function answers, the shelves it sizes by renki's own measure and not by a guess, what it depends on and that it is not published until its release is decided.
- ADD `mock/crates/shook-schema-testing/Cargo.toml`, `LICENSE` and a `src/lib.rs` of module documentation only, so the directory exists in the doc phase; the items come with the source changelist.

## Claims the source changelist will carry

- CHANGE `mock/crates/shook-schema/src/declaration.rs`: `Declaration::events`.
- CHANGE `mock/crates/shook-schema/src/event.rs`, `src/lib.rs`: `Events` added and exported, a `Walk` whose item is an event's name and its `Event` as `Declaration::event` answers it for that name, with no public constructor.
- ADD `mock/crates/shook-schema-testing/src/*.rs`: `declaration`, `declared`, `refusal`, `parse_refusal`, `stack`, `checked`, `first_row` and `read`, moved from this crate's `tests/common/` and widened to take the declaration and the sizes as arguments; the shelves sized by `tomlfuse_parse::nodes_for` and by the spelling a short shelf says it wanted.
- CHANGE `mock/crates/shook-schema/Cargo.toml`: `shook-schema-testing` as a dev-dependency by path, no version moved.
- DELETE `mock/crates/shook-schema/tests/common/mod.rs`, `checked.rs`, `declared.rs`, `front.rs`, `parsed.rs`, `refusal.rs`, `stack.rs`; ADD `tests/common/git.rs` and `tests/common/claude.rs`, the two declarations the tests share as fixtures. Every test binary takes the helpers from the crate beside it.
- ADD `tests/a_declaration_walks_its_events.rs`: a declaration of several events, one of a single event and one of none; the walk agrees with `Declaration::event` both ways; the order for tables; an event spelled with dotted keys walked once; the shapes of an event a read refuses, so none reaches the walk.
- ADD `tests/every_refusal_of_a_declaration_is_held_by_variant.rs` and `tests/every_fault_of_a_row_is_held_by_variant.rs`: a fixture for each variant with its key and its words, behind a `match` naming every variant, and the faults found with no test or tested at one event only.
- ADD `tests/ui/a_declaration_is_not_built_outside_the_crate_fail.rs` and `tests/ui/events_are_not_built_outside_the_crate_fail.rs`, each with its `.stderr`: the compile-fail tests of what the walk rests on.
- No version of the crate or of a dependency moves. Public items added: `Declaration::events` and `Events` in `shook-schema`, and the eight functions of `shook-schema-testing`.
