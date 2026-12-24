# Contributing

Issues first: the bug report and feature request forms are the front door, and blank issues are
off so a report lands in a shape somebody can act on. Changes go through pull requests; the
shared workflows are the gate, and a red job names its own fix.

## Who contributes

Outside contributions are welcome and are reviewed by what the diff does and what the proofs say.
Contributors may use any tools they like. Whether to say which is up to the author; the project
neither requires nor forbids it.

## The shared workflows

The gate is the shared workflows in
[`partsfoundry/crate-workflows`](https://github.com/partsfoundry/crate-workflows), called by the
thin caller files under `.github/workflows/` and pinned there at the commit on each caller's
`uses:` line. The caller jobs keep the required check names:

- [`check`](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/check.yml)
  runs `fmt`, `clippy`, `tests`, `miri build`, `coverage`, `standalone`, `supply-chain` and the
  changed-line mutation jobs. `standalone` is the crate's own gate: rustdoc, the manifest and file
  rules, the README and docs prose checks, typos, Markdown links and the name checks.
  `supply-chain` checks the dependency policy (`cargo-deny` and `cargo-machete`), the pinned
  actions in the caller workflows, CodeQL and the empty-diff rule.
- [`proofs`](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/proofs.yml)
  runs the Kani harnesses and replays every falsification patch.
- [`hold`](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/hold.yml)
  is the hold check: it keeps a pull request red while a hold label is on or a `Held on` line names
  a target that has not merged.
  [`label`](https://github.com/partsfoundry/crate-workflows/blob/main/.github/workflows/label.yml)
  is the labeler: it adds `needs-architect` for a dependency new to the graph or a semver break
  that the pull request introduces.
- `weekly`, `mutation`, `fuzz`, `release`, `ruled`, `arm` and `stale-pull-requests` call the rest
  of the template on their schedules and events.

## Running the checks locally

Check out `partsfoundry/crate-workflows` at the commit `.github/workflows/ci.yml` pins outside this
repository (call its path `<crate-workflows>` below) and run from this repository's root. The steps
each job runs are in the callers under `.github/workflows/` and in the template's workflow files.
`typos_gate.sh` needs `typos`, and `cargo deny` needs `cargo-deny`; install both with
`cargo install --locked typos-cli cargo-deny`. The commands a contributor normally needs are:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
RUSTDOCFLAGS='-D rustdoc::broken_intra_doc_links -D rustdoc::invalid_html_tags' cargo doc --no-deps
python3 <crate-workflows>/helpers/standalone.py --manifest-dir . --allow-unpublished
python3 <crate-workflows>/helpers/check_links.py $(git ls-files '*.md')
sh <crate-workflows>/helpers/typos_gate.sh .
cargo deny --config deny.toml --all-features check advisories bans licenses sources
python3 <crate-workflows>/helpers/falsify.py --manifest-path Cargo.toml --check
```

`<crate-workflows>/helpers/standalone.py` runs the file, vocabulary and manifest checks, and the
prose gates are separate helpers in `<crate-workflows>/helpers/` (`prose_caps.py`,
`passive_voice.py`, `history_phrases.py`, `prose_acronyms.py`, `prose_figures.py`,
`readme_test_counts.py`, `compared_crates.py`). The proofs need Kani: run `cargo kani` for all
harnesses, `cargo kani --harness <path> --exact` for one, and
`python3 <crate-workflows>/helpers/falsify.py --manifest-path Cargo.toml` to replay every
falsification patch.

## Hooks

Enable the repository's git hooks once per clone:

```sh
git config core.hooksPath .githooks
```

`.githooks/commit-msg` refuses every commit whose message has no `Co-Authored-By:` trailer, a
person's commit included, because it cannot tell who wrote it. The hooks are for agents, whose
commits carry that trailer; a person who does not want it leaves the hooks off.
`.githooks/lane-owner`, run by `pre-commit`, `pre-merge-commit` and `pre-push`, compares the
worktree's `lane.owner` setting with the owner on the first line of the branch's open pull request,
and refuses when they differ. It does nothing in a worktree that has no `lane.owner` setting.

## What the gates will ask of a change

- The crate stays `no_std`-friendly, dual licensed `MIT OR Apache-2.0`, and free of vocabulary
  from any other tree (the `standalone` job reads for it).
- A proof harness carries a falsification patch, or a reason of at least 200 characters that it
  cannot.
- A dependency new to the graph holds the pull request until a maintainer approves it, and so does a
  breaking change against the last release. The hold check stays red until the maintainer clears
  the hold.
- Standing approval: `libfuzzer-sys` 0.4 is approved in advance as a dependency of the unpublished
  `fuzz/` crate (the cargo-fuzz layout) of any crate repository of this organization, and nowhere
  else, and so is that crate's path dependency on the crate it tests. A crate's own `Cargo.toml`
  never gets it. The labeler skips both only in a `fuzz/Cargo.toml` whose package sets
  `publish = false` and `[package.metadata] cargo-fuzz = true`, for `libfuzzer-sys` from crates.io at a
  requirement inside 0.4 and a path dependency on `..` named as that crate; any other dependency
  there holds the pull request like the rest. Its license, `(MIT OR Apache-2.0) AND` the
  National Center for Supercomputing Applications (NCSA) license, needs no `deny.toml` exception
  while `fuzz/` is a workspace of its own, because the supply-chain job reads the crate's manifest only.
