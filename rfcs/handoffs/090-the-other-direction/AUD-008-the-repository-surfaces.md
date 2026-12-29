# `AUD-008` — The repository surfaces

**Round 1. Four corrections outside `docs/` and outside `crates/`.** Rows
**36–39**.

## What is wrong

**Row 36 — `style/tailwindcss/README.md:112` is the last surviving copy of
a false claim.** It states the CDP driver lives at
`.git-exclude/tools/cdp.mjs`. **No such file exists.** The driver is
`browser-checks/cdp.mjs`, which is committed and public.
`rfcs/done/011:88` carried the same sentence and was already corrected to
say `browser-checks/cdp.mjs`; this is the copy that was missed.

`RFC 019 §4` has already ruled on how to treat this: it is *"not a link
problem — it is a false statement in documentation, and it should be
fixed as one."*

Two related citations are **not** this case and must not be swept in with
it. `cdp.mjs:3` cites a real private file, and
`undo-mousedown-trap.mjs:24` cites another; both exist locally. They are
unreachable to an outside reader, not false. Rule 5 permits them — they
sit in `browser-checks/`, not under `docs/` or `rfcs/`. **Leave both**,
and say in your report that you checked them rather than silently passing
over them.

**Row 37 — `infra/README.md:11`** says the Docker story changes *"once the
`storage-postgres` crate lands"*. No such crate; it is a feature flag,
settled `0.56.0`. Same false crate as row 25.

**Row 38 — `infra/README.md:20-21`** names **four** workflows. There are
**six** in `.github/workflows/`.

**Row 39 — `Cargo.toml:7-9`** lists the PostgreSQL backend among *future
crates*. It shipped `0.56.0`; MariaDB shipped `0.75.0`. This comment sits
at the top of the workspace manifest, which is the first file a
contributor opens.

## Acceptance criteria

1. Rows 36–39 each read true. The workflow count comes from
   `ls -1 .github/workflows/ | wc -l`, not from the document.
2. `grep -rn 'storage-postgres' .` returns nothing outside changelog and
   specification history — both frozen records that correctly describe
   what was true when written. **Do not edit either.**
3. `grep -rn '\.git-exclude/tools/cdp\.mjs' .` returns nothing.
4. `cdp.mjs:3` and `undo-mousedown-trap.mjs:24` are **unchanged**, and the
   report says they were checked.
5. `cargo test -p peisear-web --lib` green — rule 5 reads for private-area
   citations and a careless edit here can redden it.

## Out of scope

Moving or renaming `browser-checks/`. Editing any changelog entry or
anything under `docs/specification/history/`: those record what was true
at the time and are append-only.
