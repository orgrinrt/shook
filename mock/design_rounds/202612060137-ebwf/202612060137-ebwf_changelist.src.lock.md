# src changelist

Descends from `202612060137-ebwf_changelist.doc.lock.md`, which it carries out whole.

## Source

- CHANGE `mock/crates/shook-schema/src/event.rs`: `Events<'a, St>` added, a `Walk` over a `Declaration`'s document keys whose item is an event's name and the `Event` `Declaration::event` answers for it, found at each `blocks` key; its fields are private and it has no public constructor. It calls `Declaration::event`, so the walk and the single answer read an event one way, and the body of `Declaration::event` stays where it is.
- CHANGE `mock/crates/shook-schema/src/declaration.rs`: `Declaration::events`, answering `Events`.
- CHANGE `mock/crates/shook-schema/src/lib.rs`: `Events` exported beside `Doors` and `Event`.
- CHANGE `mock/crates/shook-schema/Cargo.toml`: `shook-schema-testing` as a dev-dependency by path, and the dev-dependency on `tomlfuse-parse` taken out, since no test of the crate names it any more.
- ADD `mock/crates/shook-schema-testing/src/{shelf,declared,parsed,stack,checked}.rs`, CHANGE `src/lib.rs`: `declaration`, `declared`, `refusal` (`declared.rs`), `parse_refusal` (`parsed.rs`), `stack`, `checked`, `first_row` and `read` (`checked.rs`), exported from the root; `Shelf`, private, sized by `tomlfuse_parse::nodes_for` and by the spelling a store says a short shelf wanted. `#![forbid(unsafe_code)]`, no `allow`, no `expect`.
- Public items added: `Declaration::events` and `Events` in `shook-schema`; `declaration`, `declared`, `refusal`, `parse_refusal`, `stack`, `checked`, `first_row` and `read` in `shook-schema-testing`. None removed, none changed in meaning. No version moves.

## Tests of `shook-schema`

- DELETE `tests/common/mod.rs`, `tests/common/checked.rs`, `tests/common/declared.rs`, `tests/common/front.rs`, `tests/common/parsed.rs`, `tests/common/refusal.rs`, `tests/common/stack.rs`.
- ADD `tests/common/git.rs` (the front `git` the tests declare) and `tests/common/claude.rs` (the front `claude`), each a fixture taken by `#[path]` where used.
- CHANGE every test binary that took a helper (`a_budget_is_what_a_row_asks_of_its_runner`, `a_budget_is_whole_seconds_above_zero`, `a_budget_that_is_no_whole_number_of_seconds_is_refused`, `a_declaration_is_read_and_checked_whole`, `a_front_s_table_is_checked_against_its_declaration`, `a_miss_on_a_row_that_stops_nothing_says_why`, `a_miss_refuses_unless_its_row_says_allow`, `a_miss_word_is_read_as_declared`, `an_event_says_whether_its_rows_may_run_detached`, `rows_walk_the_layers_lowest_first`, `the_manifest_is_named`, `the_three_keys_read_back_on_two_fronts`, `unchecked_names_each_table_once`): the helpers come from `shook_schema_testing`, and no binary declares `mod common;`. No assertion changes.
- ADD `tests/a_declaration_walks_its_events.rs`: the walk over the two shared declarations, over a declaration of one event and over one with none; each event it hands out equals what `Declaration::event` answers for its name, and each name `Declaration::event` answers is walked; the order of the tables; a walk that has ended staying ended; an event spelled with dotted keys, in order and interleaved, walked once; five shapes of an event a read refuses, each refused as a declaration so no walk is reached; the `Debug` words.
- ADD `tests/every_refusal_of_a_declaration_is_held_by_variant.rs`: a fixture for each `BadDeclaration` variant with its key and its words, behind a `match` with no other arm, and the places a variant stands at that no test reached: a `paths`, an `async`, a `kind` and a door of the wrong kind, a row key that shadows `async`, `miss` and `budget`, a door outside the grammar in an event's list, a scalar where a table stands (`events`, `row`, `front.x`, `doors.x`), a row key with no `kind`, an event's `stdin` that is no text; the first refusal in the document's order answered, and a missing key answered after every key the document holds.
- ADD `tests/every_fault_of_a_row_is_held_by_variant.rs`: a fixture for each `Fault` variant with its key and its words, behind a `match` with no other arm, the manifest's own `Fault::Unnamed` and `Fault::BadName` among them; `Fault::PathsUntouched` on each event of the two shared declarations that touches no path, `Fault::UnknownKey` on an event of each kind, `Fault::StdinFixed` for each word of `Stdin` and for a word that is none, a `stdin` on an event that fixes none read for each word and refused as `Fault::WrongKind` for a word that is none, a text key refused for a number, a boolean and a list, and an event that is no array of tables.
- ADD `mock/crates/shook-schema-testing/tests/the_shelves_fit_the_text.rs`: a declaration of 1500 events spelled with dotted keys, past any fixed shelf, read and walked whole; a manifest whose files are of very different sizes stacked; the words of a store's refusal and none for a text it reads; a declaration that does not read failing the test that asked for it.
- ADD `tests/ui/a_declaration_is_not_built_outside_the_crate_fail.rs` and `tests/ui/events_are_not_built_outside_the_crate_fail.rs`, each with its `.stderr`.
- The two test binaries of a front that held the schema's own refusals, an unknown key in a declaration and a key a row did not declare, are held by the two held-by-variant tests; what stays with a front is what its own data says.

## Comparison to deprecated changelist

The deprecated text was written before the source and is replaced to match what the source is, with the design's own text corrected for the cost of the walk.

### source

- `Events` and `Declaration::events`: unchanged from the deprecated text. That text said the doc changelist's move of the body of `Declaration::event` into a shared function was not carried out; the doc changelist no longer claims it, and says the walk reads each event through `Declaration::event`, so the two agree.
- `Shelf`: still private to `shook-schema-testing`, sized as before.
- `Cargo.toml`: the `tomlfuse-parse` dev-dependency of `shook-schema` is named as taken out, which the deprecated text did not say.

### tests of `shook-schema`

- Every file of the deprecated text is kept. The walk's test names the order of the tables, an event spelled with dotted keys in two orders, the `Debug` words and a walk that has ended, with `Walk` as the trait it steps by; the held-by-variant tests name every place the deprecated text left unnamed, among them `Fault::PathsUntouched` on each event, `Fault::UnknownKey` on an event of each kind and `Fault::StdinFixed` for each word of `Stdin`, and the `Doors` of an event's own list outside the grammar, and add the first refusal in the document's order and a missing key answered last, which the deprecated text did not carry. `BadDeclaration` and `Fault` are matched without a wildcard arm; no test of an `Event` or of a `Declaration` is changed in what it asserts.
