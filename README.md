# oido-rs

[![license-gpl](https://img.shields.io/crates/l/oido-rs.svg?logo=rust)](https://www.gnu.org/licenses/gpl-3.0)
[![latest-version](https://img.shields.io/crates/v/oido-rs.svg?logo=rust)](https://crates.io/crates/oido-rs)
[![docs](https://docs.rs/oido-rs/badge.svg?logo=rust)](https://docs.rs/oido-rs)

[![CI](https://github.com/veeso/oido-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/veeso/oido-rs/actions/workflows/ci.yml)
[![TruffleHog](https://github.com/veeso/oido-rs/actions/workflows/trufflehog.yml/badge.svg)](https://github.com/veeso/oido-rs/actions/workflows/trufflehog.yml)
[![zizmor](https://github.com/veeso/oido-rs/actions/workflows/zizmor.yml/badge.svg)](https://github.com/veeso/oido-rs/actions/workflows/zizmor.yml)
[![Coverage](https://coveralls.io/repos/github/veeso/oido-rs/badge.svg?branch=main)](https://coveralls.io/github/veeso/oido-rs?branch=main)
[![Conventional Commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-%23FE5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org)

Unofficial `no_std` Rust port of the
[Oído](https://github.com/lokutor-ai/oido) on-device speech-to-text engine.
Runs anywhere with `alloc`, with optional ESP32-S3 vector speed-ups. Bit-exact
with the C engine.

The port follows upstream commit `c8d60325ba8bffd4bad65a9ac63c713ee64d1aae`.
It is not affiliated with Lokutor, the maker of Oído.

The engine transcribes English speech entirely on the device, with nothing sent
to the cloud. On the same computer, transcripts and logits match the C engine
bit for bit, and segmenter samples match it within one unit.

## Use it as a library

Add the crate to your project:

```toml
[dependencies]
oido-rs = "0.1"
```

The package is called `oido-rs`, but the library is imported as `oido`:

```rust
use oido::{BeamConfig, Decoding, LanguageModel, Model, Transcriber};

fn transcribe(
    model_blob: &[u8],
    lm_blob: &[u8],
    pcm: &[i16],
) -> Result<String, Box<dyn core::error::Error>> {
    let model = Model::parse(model_blob)?;
    let lm = LanguageModel::parse(lm_blob)?;
    let mut transcriber = Transcriber::new(
        &model,
        Decoding::Beam {
            language_model: Some(&lm),
            config: BeamConfig::default(),
        },
    )?;
    Ok(transcriber.transcribe(pcm)?)
}
```

The audio is one utterance of 16 kHz mono PCM16. Audio shorter than 20 ms gives
an empty text. The working memory grows with the length of the utterance, so a
chip needs PSRAM. `Decoding::Greedy` skips the beam search and the language
model.

To transcribe live audio, feed it to a `Segmenter` in blocks of
`BLOCK_SAMPLES` samples. The segmenter collects one utterance into a buffer
that you own. `feed` returns a `SegmentEvent`; when it is
`SegmentEvent::UtteranceReady`, pass `utterance()` to the transcriber and call
`restart` to listen for the next one.

The model parsers read the files in place and need them at a 16-byte boundary.
A firmware can embed a model at that alignment, and the file must exist when
the firmware builds:

```rust
static MODEL: &oido::Aligned<[u8]> = oido::include_aligned_bytes!("model.tnm");
let model = oido::Model::parse(&MODEL.0)?;
```

On a chip with two cores, implement the `Parallel` trait and pass it to
`Transcriber::with_parallel`. The transcripts stay the same, and the frames and
output channels that are independent run in two jobs.

Speech recognition is bound by the processor, so build this crate for speed
even when you build the rest of your firmware for size:

```toml
[profile.release.package.oido-rs]
opt-level = 3
```

## Models

The library ships no model. Download the pinned v2B acoustic model
(`oido_v2b.tnm`) and the language model (`oido_v2.tlm`) from the
[Hugging Face revision](https://huggingface.co/lokutor-ai/oido-v2-realtime-int4/tree/7cd4c5a5e942e691a572000b1952386c9fad5c80)
that this port is tested against. From a clone of this repository, run
`just download_models` to download them, together with three test clips, into
`models/`.

The model files are licensed under CC BY-NC-SA 4.0 with Lokutor's terms of use,
which exclude commercial use without a written license. They are never part of
the crate.

## Platforms

The crate is `no_std` and needs only `alloc`, so it builds for any target that
has an allocator. CI builds and tests it for the ESP32-S3 (Xtensa) and for
Linux x86_64.

The ESP32-S3 vector unit speeds up the quantized layers. It turns on with the
`esp32s3ops` target feature, which the ESP toolchain provides for the chip.
Other targets use portable code that gives the same results.

## Development

### Requirements

- Rust and [rustup](https://rustup.rs).
- The ESP Rust toolchain installed with
  [`espup`](https://github.com/esp-rs/espup). The repository pins version
  1.100.0.0:

  ```sh
  espup install --toolchain-version 1.100.0.0 --targets esp32s3
  . "$HOME/export-esp.sh"
  ```

- The standard Rust 1.100.1 toolchain, with the `clippy` and
  `llvm-tools-preview` components, for the computer builds and tests:

  ```sh
  rustup toolchain install 1.100.1 --profile minimal --component clippy,llvm-tools-preview
  ```

- [just](https://just.systems) for task execution.
- [cargo-nextest](https://nexte.st) for running tests.
- [dprint](https://dprint.dev) 0.56.1 and nightly rustfmt for formatting.
- [cargo-deny](https://embarkstudios.github.io/cargo-deny/) for dependency
  policy.
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) for coverage.
- [TruffleHog](https://github.com/trufflesecurity/trufflehog) for secret
  scanning.
- [git-cliff](https://git-cliff.org) for changelog generation.
- [zizmor](https://docs.zizmor.sh) for GitHub Actions auditing.
- [shellcheck](https://www.shellcheck.net) for hook validation.
- `curl` and `shasum`, which `just download_models` uses.

On macOS with Homebrew, install the packaged tools with:

```sh
brew install cargo-deny cargo-nextest dprint git-cliff just shellcheck trufflehog zizmor
cargo install cargo-llvm-cov
rustup toolchain install nightly --profile minimal --component rustfmt
```

### Common tasks

Run `just` to list every recipe. Recipes with the suffix `_s3` run for the
ESP32-S3, and recipes with the suffix `_host` run for your computer. The
unsuffixed recipe runs both.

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
just scan_secrets
just check
just setup_githooks
```

`just check` is the local quality gate. It verifies formatting, runs Clippy and
rustdoc with warnings denied for both targets, checks the dependency policy, and
runs the tests.

The tests run on your computer with the standard toolchain. `just test` and
`just coverage` download the models first and reuse them on later runs. Several
tests compare the output of the port with golden values, which are transcripts
and digests recorded from the C engine.

Pass extra arguments to nextest through the first argument of `just test`,
for example `just test "-E 'test(transcriber)'"`.

### Enable the Git hooks

Install the tracked pre-commit hook with:

```sh
just setup_githooks
```

The hook scans staged files for secrets, checks formatting, runs Clippy, and
checks dependencies with cargo-deny.

### Update the changelog

Commits follow the
[Conventional Commits](https://www.conventionalcommits.org) specification.
Preview or generate release notes with:

```sh
just changelog_preview 0.1.0
just changelog 0.1.0
```

Review and commit `CHANGELOG.md` before publishing.

### Continuous integration

GitHub Actions provides:

- A build, Clippy and documentation check for the ESP32-S3.
- A build, Clippy, documentation check, test run and coverage report on Linux
  x86_64. The report goes to [Coveralls](https://coveralls.io/github/veeso/oido-rs).
- Formatting and dependency-policy checks.
- TruffleHog secret scanning.
- zizmor workflow-security auditing.
- Manual crates.io dry runs and trusted publishing.

Every external action is pinned to a verified release commit. Checkout steps do
not persist credentials, and each workflow declares explicit permissions.

### Publish the crate

Generate and review the changelog section for the package version, then open
the `Publish` workflow in GitHub Actions. The workflow defaults to a dry run.
For a live release, disable `dry_run` after configuring crates.io trusted
publishing for this repository and workflow. After crates.io accepts the
package, the workflow creates the matching `v<version>` Git tag.

For a local package verification without uploading:

```sh
just publish "--dry-run --allow-dirty"
```

The package is verified on your computer, because its users build it without
the ESP configuration of this repository.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [AI policy](AI_POLICY.md)
before you submit a change.

## License

`oido-rs` is licensed under the
[GNU General Public License, version 3 only](LICENSE). A program that links it
is distributed under the same license.

Copyright (C) 2026 Christian Visintin, for the Rust port.

It is a port of Oído, Copyright (C) 2026 Hashing Works, S.L.L. (Lokutor).

The model files are not part of the crate. They are licensed under CC BY-NC-SA
4.0 with Lokutor's terms of use, which exclude commercial use without a written
license.
