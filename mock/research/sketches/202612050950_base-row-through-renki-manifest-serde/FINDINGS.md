# Sketch findings: a shook row is read through renki-manifest-serde into a derived type

**Date:** 2026-12-05
**Outcome:** FAILS WITH error[E0433] cannot find `Content` in `de` (a front's keys beside the base keys), and error[E0308] expected `Stack<'_, Toml>`, found `Stack<'_, St>` (a stack of any store)
**Unblocks:** the schema reads a row through renki-config's `Store` walk, as `Row` does, and takes no serde. The base keys alone read through serde; a row as shook has it, the base keys and the keys its front declares at run time, does not.

## Hypothesis

renki-manifest-serde reads a layered manifest into a tool's own type, no_std and no alloc, refusing an unknown key under `deny_unknown_fields`. If a row could be a derived type, the schema crate would hand-write none of its row reading. What would settle it: a derived base row read from a manifest; the same row carrying a key its front declares; that key kept beside the base keys; and the read called over a stack of any store, which is how `shook-schema` is written (`Row<'a, St: Store>`).

Built in this directory with the repository's toolchain, against renki at the revision `Cargo.toml` pins, serde 1 with its default features off and `derive` on, as renki-manifest-serde takes it.

## What was tried, in order

1. The base keys, `name`, `run`, `when`, `paths`, `stdin`, as `BaseRow<'a>` under `deny_unknown_fields`, inside a manifest type naming the front `git` and its event `pre-commit`. `run` and `paths` are a hand-written no-alloc `Texts` of up to eight items, the event's rows a hand-written `Rows` of up to four, since serde with no allocator has no sequence to collect into. Test `the_base_keys_of_a_row_read_into_a_derived_type`: passes.

2. The same row carrying `matcher = "Bash"`, a key the front would declare. Test `a_key_the_front_declares_is_refused_by_the_derived_row`: passes, with the refusal

   ```text
   refused: shook.toml:5: git.pre-commit[0]: unknown field `matcher`, expected one of `name`, `run`, `when...
   ```

   A front the type does not name, `[[claude.PreToolUse]]`, test `a_front_the_type_does_not_name_is_refused`:

   ```text
   refused: shook.toml:2: claude: unknown field `claude`, expected `name` or `git`
   ```

   The control, `UncheckedRow` with no `deny_unknown_fields`, test `the_control_with_no_deny_a_front_s_key_reads_unchecked`: a row holding `matcher = 1` reads with no refusal, where a front declaring `matcher` as text would refuse the integer. So a derive either refuses a front's key or passes it unchecked; it cannot check it against a kind declared at run time. The same control was first run by taking `deny_unknown_fields` off `BaseRow` itself, which turned attempt 2's test red (`test result: FAILED. 2 passed; 1 failed`, the `expect_err` panicking); it is kept as a type of its own so it runs every time.

3. The front's key kept beside the base keys by `#[serde(flatten)]` (`--features flatten`):

   ```text
   error[E0433]: cannot find `Content` in `de`
      --> src/lib.rs
       |
       | #[derive(Debug, Deserialize)]
       |                 ^^^^^^^^^^^ could not find `Content` in `de`
       |
   note: found an item that was configured out
      --> serde-1.0.229/src/private/de.rs:14:21
       |
    12 | #[cfg(any(feature = "std", feature = "alloc"))]
       |          ------------------------------------ the item is gated here
   ```

   followed by `error[E0433]: cannot find ToString in __private229` and `error[E0433]: cannot find Vec in __private229`. Flattening buffers the table, which serde does only with an allocator, so it cannot be written in a no-alloc crate at all; and serde documents that `deny_unknown_fields` does not hold together with `flatten` anyway.

4. The read over a stack of any store (`--features generic`):

   ```text
   error[E0308]: mismatched types
       |     ---------------------------------------------- ^^^^ expected `Stack<'_, Toml>`, found `Stack<'_, St>`
   ```

   renki-manifest-serde reads the TOML store only (`from_view(view: Stack<'r, Toml>)`), and takes renki-manifest, which reads the disk and is unix only.

## The result

- The base keys read through renki-manifest-serde into a derived type, with refusals naming file, line and key.
- A row as shook has it does not: a front's keys are declared at run time (`row.<key>.kind` in the front's declaration), and a derive either refuses them (attempt 2) or passes them unchecked (the control). Keeping them beside the base keys needs `flatten`, which does not build without an allocator (attempt 3).
- The fronts and their events are also named at run time, by the declarations handed in, and a derive names every table it reads at compile time (attempt 2, the `claude` table).
- Taking the serde reader would tie the schema crate to the TOML store and to a crate that reads the disk (attempt 4), where it is written over any `Store` and reads no file.
- So two readers of one row would stand: serde for the base keys and the store walk for the declared ones. One reader, the store walk the crate already has, is the one taken.

## What is NOT established

- Whether a hand-written `Deserialize` over a map of run-time names could do the declared keys with no allocator. It would be the same walk, written against serde's visitor instead of the store's, and still TOML only; it was not tried.
- Nothing here measures anything.
