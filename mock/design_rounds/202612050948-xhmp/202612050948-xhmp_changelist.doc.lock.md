# doc changelist

Descends from the four topics of this round, which it consumes whole: `202612050948-xhmp_topic.the-schema-crate-alone-on-renki.md`, `202612050948-xhmp_topic.no-posix-place-in-the-schema.md`, `202612050948-xhmp_topic.the-row-and-the-declaration-settled.md` and `202612050948-xhmp_topic.the-base-row-and-renki-manifest-serde.md`, with the sketch `202612050950_base-row-through-renki-manifest-serde` that the last decides by. No other flat topic is in `design_rounds/`. Round `202611281959`, which this branch's history did not hold, is carried over, with its research note `202611282142_the-first-implementation.md`; it changes nothing here, round `202611282256` being its later form.

## What lands

- `mock/crates/shook-schema/DESIGN.md.tmpl`, rewritten:
  - the manifest's top level is `meta`, `name` and the front tables, and no `[shook]` table;
  - a row's base keys `name`, `run`, `when`, `paths`, `stdin`, with no newline refusal, and the grammar of a row's and a manifest's `name` (not empty, no `/`) and of `run`'s program (not empty);
  - a front's declaration: `front`, `doors`, `events` with `blocks` and `doors` required and `paths` and `stdin` optional, `row` with each key's `kind`; no `absent`; the grammar of a front's, an event's, a door's and a row key's name; what a declaration refuses;
  - the closed word `Stdin`, declared with renki-config's `choices!` as `StdinWords` and read through `Choice`;
  - the dotted keys read through `renki_config::dotted`;
  - `check`, `Rows`, `FrontRows` and `Unchecked`, the last two over one walk, `FirstSeen`;
  - `manifest_name`, the manifest's own `name` read and checked;
  - `Doors`, the walk of a list of doors;
  - the renki-config types the crate re-exports: those its public signatures name and those these name in turn, fifteen, the same set as before;
  - no word of a shell reader or of the `shook` binary's backlog.
- `mock/crates/shook-schema/README.md.tmpl`: says what the crate is without naming the binary.
- DELETE `mock/crates/shook/DESIGN.md.tmpl`, `README.md.tmpl` and `BACKLOG.md.tmpl`, the binary's documents, in this window; its sources go in the source window.
- `README.md` at the root: the tagline names git and anything else that fires events, and the text says what is here.
- `docs/` regenerated from these by `cargo mock`.

## Reopened twice after a source changelist

The first source changelist, `202612050948-xhmp_changelist.src.deprecated.md`, met two gates of the repository at the lint run:

- `re-export-foreign-names` refuses a public signature naming a foreign type the crate does not re-export. Topic `the-schema-crate-alone-on-renki` took every re-export out as one no reader needs; the lint is the repository's statement that a reader of a public signature does need it.
- `changelist-doc-gate` and `changelist-lock` refuse a `*.md.tmpl` changed in the source window, which deleting the binary's documents there did. They went in this window.

The second, drafted and not committed, re-exported only the eight types the crate's own signatures name. The same lint refuses a re-exported type whose own public signatures name a type left out: `BadStack` names `BadMerge`, `BadValue` names `Got`, `Declared` names `BadTable` and `ListRun`, `Layer` names `Meta` and `Part`, and `Meta` names `BadLayer`. The closure is the fifteen the crate re-exported before, so the re-exports stay as they were, and the topic's point on them does not hold in this repository.

## Claims the source changelist will carry

- DELETE `mock/crates/shook/`'s sources, tests, `Cargo.toml` and `LICENSE`.
- CHANGE `Cargo.toml`: `renki-config` at a pinned revision of renki that holds `dotted`, `=0.0.3-rc.1`; `renki-manifest` at the same revision, `=0.0.1-rc.1`, with no `processes`; `tomlfuse-parse` from the registry, `=0.0.1-rc.1`; the comment says why.
- CHANGE `Cargo.lock`: as `cargo` resolves the above.
- DELETE `mock/crates/shook-schema/src/dotted.rs`; every reader of a dotted key takes `renki_config::dotted`.
- CHANGE `mock/crates/shook-schema/src/stdin.rs`: `Stdin` read through `Choice<StdinWords>`, `StdinWords` declared by `choices!`, keeping the map from a word to its variant; `Absent` and `word_of` gone.
- CHANGE `mock/crates/shook-schema/src/declaration.rs`: `doors` at the front and on every event, `blocks` and `doors` required, `absent` gone, names held to their grammar, `Event<'a, St>` holding its doors, `Doors` walking them.
- CHANGE `mock/crates/shook-schema/src/row.rs`: no newline check; `name` not empty and holding no `/`; `run`'s program not empty.
- CHANGE `mock/crates/shook-schema/src/refusal.rs`: `NewlineIn` gone; `BadName` and `Unnamed` added.
- ADD `mock/crates/shook-schema/src/seen.rs`: `FirstSeen` and its `Sighting`, the one walk of a stack's keys answering each name once where first met.
- CHANGE `mock/crates/shook-schema/src/check.rs`, `src/rows.rs` and `src/unchecked.rs`: `FrontRows` and `Unchecked` over `FirstSeen`; `named_before` and `held_before` gone; `[shook]` no longer skipped.
- ADD `mock/crates/shook-schema/src/name.rs`: `manifest_name`.
- CHANGE `mock/crates/shook-schema/src/lib.rs`: the module list above; the renki-config re-exports as they were.
- ADD and CHANGE `mock/crates/shook-schema/tests/`: the stacks built in memory from text, with no temporary directory; a test file per concern, every refusal of a declaration and of a row, the kinds of a declared key, the walks and their order, the manifest's name, `Stdin`'s words against `StdinWords`; `tests/common/tree.rs` gone.
