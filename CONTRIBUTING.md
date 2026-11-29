# Contributing

Start with the [toolchain setup](README.md#requirements) and read the
[AI policy](AI_POLICY.md) before submitting a contribution.

## Keep the port faithful

This crate is a port of the C engine at upstream commit
`c8d60325ba8bffd4bad65a9ac63c713ee64d1aae`. Transcripts and logits must stay
bit-exact with it, so a change must not alter the order of the float operations
of the original.

When you port code, cite the upstream file and lines in a comment, as the
sources do:

```rust
// Ported from esp32/components/tinyasr/tasr_nemo.c:257-262 at commit
// c8d60325ba8bffd4bad65a9ac63c713ee64d1aae.
```

Keep the library `no_std`. Code that uses `std` belongs in tests, behind
`#[cfg(test)]`, and it must never compile for the chip.

## Golden values

The tests compare the port with transcripts and FNV-1a digests that were
recorded from the C engine. Never change a golden value to make a failing test
pass. A mismatch is a bug in your change, or a real change in behavior to
investigate and report in your pull request.

Add a focused test for a behavior change, and document public Rust items with
rustdoc. Run the tests from the repository root:

```sh
just test
```

`just test` downloads the models and the test clips into `models/`, which Git
ignores. The models are never committed or packaged, because they are licensed
under CC BY-NC-SA 4.0 with Lokutor's terms.

## Verify a change

Load the ESP environment before running the full quality gate. The gate builds
for the ESP32-S3 and for your computer.

```sh
. "$HOME/export-esp.sh"
just download_models
just fmt
just check
```

## Submit a pull request

Use a Conventional Commit title, describe the user-visible result, link the
relevant issue and include the checks you ran. Fill in the AI disclosure in the
pull request template.
