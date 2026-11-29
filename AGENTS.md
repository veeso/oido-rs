# AGENTS.md

Guidance for coding agents working in this repository.

## Project context

This repository is the `oido-rs` crate: an unofficial `no_std` Rust port of the
[Oído](https://github.com/lokutor-ai/oido) on-device speech-to-text engine, at
upstream commit `c8d60325ba8bffd4bad65a9ac63c713ee64d1aae`. It is one Cargo
package. The package is named `oido-rs`, and its library target is named
`oido`, so users write `use oido::…`.

The toolchain is the espup `esp` toolchain 1.100.0.0 with edition 2024. The
library also builds and tests on regular computers with the standard Rust
toolchain 1.100.1. Keep these synchronized:

- `rust-toolchain.toml`
- `package.rust-version` in `Cargo.toml`
- `host_toolchain` in `just/build.just`
- the `version:` input of `esp-rs/xtensa-toolchain` and every
  `RUSTUP_TOOLCHAIN` in `.github/workflows/`

The license is `GPL-3.0-only`. The Oído models are licensed under CC BY-NC-SA
4.0 with Lokutor's terms. Never commit or package them.

## Working rules

- Read the relevant source, documentation, configuration, and tests before
  making changes.
- Keep changes scoped to the requested task and preserve unrelated user work.
- Use existing project patterns before adding new abstractions.
- Add or update focused tests before changing behavior.
- Update user documentation when commands, public APIs, configuration, or
  workflows change.
- Use `git`; never use `jj` or git worktrees.
- Never open a GitHub issue without prior user approval.
- Never change a golden value to make a failing test pass. A mismatch is a bug
  in the change, or a real change in behavior to investigate and report.
- Do not stage or commit local plans. Planning state belongs under the ignored
  `docs/superpowers/`, `.superpowers/`, or `.claude/plans/` directories.

## Source layout

- `src/lib.rs` is the public API of the port: model parsing, the segmenter, and
  the transcriber. It must build for both the ESP32-S3 and the computer.
- `src/test_support.rs` is `#[cfg(test)]`. It loads the models and clips from
  the ignored `models/` directory and holds the `Digest` of the golden tests.
  It uses `std` and must never compile for the chip.
- The tests compare the port with golden values, which are transcripts and
  FNV-1a digests recorded from the C engine. The C engine is not part of this
  repository.
- The Oído models and test clips are downloaded into the ignored `models/`
  directory by `just download_models`. The tests need them.
- `.cargo/config.toml` sets the default target `xtensa-esp32s3-none-elf` and
  `build-std`. The standard-toolchain recipes override both with
  `cargo +<host toolchain> … --target host-tuple`.
- Use `module_name.rs`; never introduce `mod.rs`.

## ESP notes

- Load `$HOME/export-esp.sh` before building for the chip.
- Avoid `std` in the library; use `core` and `alloc`.
- The ESP32-S3 vector code is behind the `esp32s3ops` target feature.
- The package is verified for publication on the host toolchain, because its
  users build it without this repository's ESP configuration.

## Rust conventions

- Follow `rustfmt.toml` and format Rust through `just fmt`.
- Clippy must pass with warnings denied.
- Public library modules and items require canonical rustdoc documentation.
- Avoid `unsafe` unless the task requires it and its safety invariants are
  documented and tested.
- Use named format placeholders instead of positional `{}` arguments.
- Prefer `#[expect]` with a reason over `#[allow]` for local lint overrides.
- Keep dependency entries and feature definitions alphabetically sorted.
- Use bare, minimal dependency versions in `Cargo.toml`.

## Command interface

Use [`just`](https://just.systems) recipes when one exists. Do not bypass a
recipe with an ad hoc `cargo` or tool command. If a recurring task has no
recipe, add a focused recipe before using it.

Run `just` to list every command. The primary recipes are:

```sh
just download_models
just build
just build_s3
just build_host
just release
just test
just test_doc
just coverage
just fmt
just fmt_check
just clippy "-- -D warnings"
just doc
just deny
just publish "--dry-run --allow-dirty"
just scan_secrets
just check
just setup_githooks
```

Recipes with the suffix `_s3` run for the chip, and recipes with the suffix
`_host` run for the computer. The unsuffixed recipe runs both. `just test` and
`just coverage` download the models first.

`just check` is the required local quality gate. It runs formatting checks,
Clippy and rustdoc with warnings denied for both targets, cargo-deny, and the
test suite.

When invoking compilation or test commands from the CLI, never request
parallelism greater than eight. This is an invocation constraint; do not encode
the local cap in tracked project files.

## Required tools

The local recipes expect:

- espup with the `esp` toolchain 1.100.0.0, and rustup.
- The standard Rust toolchain 1.100.1 with `clippy` and `llvm-tools-preview`.
- just.
- curl and shasum for `just download_models`.
- cargo-nextest for running tests.
- dprint 0.56.1 and nightly rustfmt.
- cargo-deny.
- TruffleHog.
- git-cliff.
- cargo-llvm-cov for coverage.
- zizmor for workflow changes.
- shellcheck for shell hook changes.

If a required tool is unavailable, report it explicitly. Do not claim its check
passed or silently replace the repository command with a weaker check.

## Documentation

- Write task-oriented documentation with runnable examples.
- Use ATX headings and fenced code blocks with language identifiers.
- Keep Markdown lines readable, tables aligned, and files terminated by one
  newline.
- Run `fmt-md-tables -i <file>` after editing a Markdown file that contains a
  table.

## GitHub Actions

- Run `zizmor .github/workflows` after every workflow change until it exits
  successfully with no findings.
- Pin every external action to the full commit SHA of its latest stable release
  and record the exact matching tag in a trailing comment.
- Declare explicit least-privilege permissions.
- Set `persist-credentials: false` on checkout steps unless later authenticated
  Git operations are explicitly required.
- Never interpolate attacker-controlled GitHub expressions directly into a
  shell script. Pass values through `env` and quote the shell variable.

## Git and releases

- Use Conventional Commits with an imperative, lower-case description.
- Do not add agent attribution, session links, or agent `Co-Authored-By` lines.
- Inspect the diff before staging or committing changes.
- Generate release notes with `just changelog_preview <version>` and
  `just changelog <version>`.
- Verify packages locally with `just publish "--dry-run --allow-dirty"`.
- Live publication uses crates.io trusted publishing through
  `.github/workflows/publish.yml`.
