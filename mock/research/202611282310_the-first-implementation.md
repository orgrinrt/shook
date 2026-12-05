# The first implementation of shook

The round's two crates are built and tested.

- `shook-schema` reads rows and a front's declaration over a checked renki stack and checks one against the other. It is `no_std` and does no allocation.
- `shook` is the binary: `run`, `show`, `check`, `absent` and `version`.

## What the round's fourth topic changed

- An event declares `blocks`. `absent` defaults by it, `refuse` where the event can stop what it runs for and `pass` where it cannot, and a front reads the answer with `shook absent`.
- The order that decides a row's stdin is written down: the event's fixed value, then the row's, then the call's, then `none`. Stdin is read at most once in a chain, so a `pass` row before a `replay` row no longer leaves the replay empty.
- `show` prints every line of a block with its role, so an empty argument or an argument that is exactly `--` can no longer be taken for the frame. A declared key's value holding a newline is refused when read.
- The declaration's kinds are renki-config's names: `text`, `bool`, an integer kind, a list of text and `predicate`.

## Tests

- `cargo test --workspace` passes.
- Two of the new tests were broken on purpose and went red: `a_pass_row_before_a_replay_row_leaves_the_replay_its_copy` when `pass` rows were left to inherit stdin, and `an_event_that_blocks_refuses_and_one_that_does_not_passes` when `refuse` was the default for every event.

## Not done in this round

- `cargo mock test` reaches no member, because the workspace manifest is the repository root's `Cargo.toml` and not one under `mock/`. The crate lints run through `cargo mock --lint-only`, but no test of this repository yet proves that a lint fires on a planted fault.
- The reading duplicates logic that renki-manifest and renki-config own: an environment of answers, the predicate table, the sizing of a shelf for a text, which layers are always read, the stdin word reading and the reading of `when` and `paths` by hand. These copies go once renki-manifest exposes what they stand in for.
- renki is taken at a revision of a branch that is not on renki's trunk yet.
