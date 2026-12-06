# The first implementation of shook-schema and shook

The source of the round whose doc changelist is
`mock/design_rounds/202611281959_changelist.doc.lock.md`, filled into the src
changelist `mock/design_rounds/202611282048_changelist.src.md`. renki comes by
git at revision `8a018b67718444b5aae3b3c05642160f5933e5fe`.

## What was built

### shook-schema

`#![no_std]`, no alloc, on `renki-config`, generic over any `Store`. Every
string borrows the documents; no key is composed, every dotted key is read as
the store spells it.

- `Row<'a, St>`: one table of an event's array, with its layer, its event and
  its place. Its base keys are read by renki-config's kinds: `name` (`Text`),
  `run` (`List<Text>`, not empty), `when` (`PredicateName`), `paths`
  (`List<Text>`) and `stdin` (`Stdin`). An argument, a glob or a name holding a
  newline is `Fault::NewlineIn`. `RowKeys` walks a row's keys.
- `Rows<'a, St>`: an event's rows as `renki_config::stacked` hands the event's
  `ListRun`, lowest layer first; each list is paired with the layer that holds
  it, so a row carries its layer.
- `Declaration<'a, St>`, `Event`, `BadDeclaration`: the front's declaration,
  checked whole when read. A `row` key's kind is built with
  `renki_config::Declared::named`, so the kinds are exactly renki-config's.
- `check`: the front's table walked key by key, lowest layer first, against
  the declaration; then two rows of one name over the merged rows of every
  event of the front. The refusal is a `BadRow` with the layer, the event, the
  place, the dotted key and a `Fault`.
- `Unchecked`: the top-level tables that are none of `meta`, `name` and
  `shook` and that the caller's `covered` does not answer for, each once.
- `Stdin` and `Absent`, the two closed words.
- renki-config's types the public signatures hand out are re-exported, which
  the lint `re-export-foreign-names` asks for.

### shook

The binary and its library, std, Unix only.

- `call`: `run`, `show`, `check` and `version`. Each `--manifest`, and for
  `check` each `--front`, is a flag of its own, since a list of values after
  one flag cannot be told from the event.
- `read`: a manifest by `renki_manifest::Manifest::find` into a room of
  vectors, read once more at the size a `BadRead::Room` names; a declaration
  through `Toml::read`, so a parser refusal keeps the parser's words and line;
  the manifest's `name`.
- `select`: the declaration read, every manifest checked, a row naming `paths`
  refused, a row kept where its `when` holds by `renki_config::holds` over the
  manifest's predicates (base and `defaults`) and `answers::ProcessAnswers`,
  kept rows sorted by the bytes of their full names and a full name twice
  refused naming both files.
- `chain`: the eight rules. Replay reads stdin once into a file every replaying
  row opens from its start, since a thread feeding a pipe is refused by the
  lint `no-runtime-spawn`. A child ended by a signal exits 128 and the signal.
- `show`, `check` and `answers` as the design says.

## The tests and the mutations that turned each red

Every binary was run green, then the code it guards was changed, the binary
run red, and the code put back; the tree was compared with the commit after
each one.

| Binary | Mutation | Red |
|---|---|---|
| `check_refuses_a_front_table` | every event named in the declaration | 1 |
| | an unknown row key passes | 2 |
| | a list of the wrong kind named as an unknown key | 1 |
| | a declared key's kind not checked | 1 |
| | `paths` on an event touching none allowed | 1 |
| | `stdin` on a fixed event allowed | 1 |
| | any stdin word read as `none` | 1 |
| | the duplicate walk given no front | 1 |
| | the last row of a layer not completed | 1 |
| | an event holding no array of tables passed over | 1 |
| | a manifest with no `name` reads | 1 |
| | `run` reads without the check | 1 |
| | an empty `run` allowed | 1 |
| `a_declaration_is_checked_whole` | an unknown top key allowed | 1 |
| | an unknown key of an event allowed | 1 |
| | a kind renki-config has not allowed | 1 |
| | a row key shadowing a base key allowed | 1 |
| | any `absent` word read as `refuse` | 1 |
| | no `front` allowed | 1 |
| | a parser refusal written without its line | 2 |
| `a_newline_is_refused_where_a_line_carries_it` | the newline test of a list item made a carriage return | 2 |
| | the same for a row name | 1 |
| | the same for the manifest name | 1 |
| `paths_stands_for_the_touched_paths` | the same for a touched path | 1 |
| | every touched path given to every manifest | 1 |
| | `{paths}` no longer matched | 2 |
| | an empty argument where nothing is touched | 2 |
| | a row naming `paths` runs | 1 |
| `the_chain_runs_by_eight_rules` | a chain that ran through exits 9 | 6 |
| | rows sorted in reverse | 3 |
| | a row runs where shook does | 1 |
| | the event's arguments dropped | 1 |
| | a row's stderr sent to `/dev/null` | 1 |
| | a failing row does not stop the chain | 1 |
| `exits_127_and_64` | a row that cannot start exits 126 | 2 |
| | the directory not checked before the start | 1 |
| | a mistake in the call exits 65 | 2 |
| | `version` without its name | 1 |
| `stdin_is_none_replay_or_pass` | `none` inherits | 2 |
| | `pass` reads `/dev/null` | 1 |
| | `replay` reads `/dev/null` | 2 |
| | the call's stdin over a row's | 1 |
| | the declaration's fixed stdin ignored | 1 |
| `rows_run_in_order_of_their_full_names` | sorted by the lowercased name | 1 |
| | a full name twice runs | 1 |
| | `when` ignored | 1 |
| | a `when` that cannot be answered passed over | 1 |
| | a row walked once for each of its keys | 5 |
| | only the lowest layer's rows | 1 |
| `show_prints_a_block_a_row` | no `--` line | 1 |
| | no empty line after a block | 1 |
| | no directory line | 1 |
| `check_names_an_unchecked_table` | nothing named unchecked | 3 |
| | a table named once for each key | 3 |
| | `[shook]` named unchecked | 3 |
| | `check` exits 0 on a refusal | 1 |
| `a_manifest_past_the_first_room_reads` | no second read | 2 |
| | a grown text not given its nodes | 1 |
| | a short node shelf grown by one | 1 |
| `rows_walk_the_layers_lowest_first` (shook-schema) | every row at place 0 | 1 |
| | a later layer's list not found | 1 |
| | a refusal names no event | 1 |
| | an event no layer holds walks another event's rows | 1 |

Three mutations stayed green and were acted on. Sorting by the lowercased name
stayed green until a row `a2` was added beside `B`. A grown text not given its
nodes stayed green until a row of 20000 arguments was added. Checking `run`'s
kind only at a row's end stays green, and rightly: `check` asks every row for
its `name` and `run` when the row ends, so the kind is refused at the same key
either way.

The refusals of an event and a row key named twice in a declaration come from
the TOML parser, which shook does not hold; the tests pin that they are
refused at the second one's line.

## Where the design could not be followed as written

- `kind = "string"`. shook-schema's DESIGN calls a row key's kinds
  renki-config's and lists `string`; renki-config names them `text`, `path`,
  `bool`, `int`, `list` and `predicate`, and refuses `string`. The code takes
  renki's names.
- `absent` through `shook show`. The DESIGN says a front reads an event's
  `absent` with `shook show`, and gives `show`'s form as row blocks only, with
  no place for it. `absent` is read and checked in the declaration and printed
  nowhere; where `show` carries it is left open.
- Stdin between a row and the event. Rule 5 gives a chain one of three modes,
  the declaration may fix it, `--stdin` hands the platform's, and a row may set
  its own, with no word on which wins. Built: the declaration's fixed stdin,
  else the row's, else `--stdin`, else `none`; which wins is left open.
- `[shook]` read by renki-config's resolution. No setting is designed, so
  nothing is resolved and nothing under `[shook]` is refused.
- One retry for room. renki's layer shelf names the least the read wants, one
  more than it held, so one retry reads a manifest of 17 layers from 16 slots
  and refuses one of 18; the node shelf names one more than it held too, so
  shook grows it to what a text of the room's length can need, as
  renki-manifest's design advises.
- `when` answered by renki-manifest's `Ambient`. It cannot be built outside
  its crate, so `answers::ProcessAnswers` answers over the process's
  environment and `renki_manifest::Host`'s shell.
- Rows as an inline array of inline tables. The store walks only `[[...]]`
  tables' keys, so such rows are refused as no array of tables.

Read where the design is silent, and named here so the reading can be
checked:

- A row with no `name` or no `run` is refused (`Fault::Missing`), since a row
  has no full name without one and runs nothing without the other.
- The manifest's `name` is refused where it holds a newline, as a row's is.
- Two rows of one name are refused across every event of the front's table,
  over the rows the merge leaves.
- The tree's root, against which touched paths are read, is the working
  directory `shook` is started in.
- `show` prints `{paths}` as written, since it is handed no touched paths, and
  a row's directory as the manifest's path names it, `.` for the working
  directory.
- `check` refuses a row naming `paths` too, since it reads every row.

The placeholder for selection by paths waits on the backlog's selection by
paths through the glob crate.

## The last green runs

`cargo mock test` finds no members here: it reads the members tree only from
`mock/Cargo.toml`, and this repository's workspace is its root `Cargo.toml`,
so it runs the lint tree alone and `-p` answers that there is no tree to test.
The suites ran with `cargo test --workspace` under the pinned nightly: 12 test
binaries, 67 tests, all green. `cargo mock --lint-only --commit`: all lints
passed. `cargo deny check`: advisories, bans, licences and sources ok.

The sources carry no copyright header: `ante fix` wrote one with a personal
name and an SPDX line with no licence, and it was taken back out.
