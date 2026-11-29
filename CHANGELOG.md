# Changelog

All notable changes to this project are documented in this file.

## 0.1.0

Released on 2026-11-29

### Added

- import the oido speech-to-text port (#1)

> Copy the no_std Rust port of the Oído engine from esp-smarthome-poc at 64bf916 as the oido-rs crate, whose library is still named oido. The tests no longer need the C engine: they compare against transcripts and digests recorded from the C engine before the move. Add recipes and CI for the ESP32-S3 and Linux x86_64, coverage on Coveralls, a model download recipe, the GPL-3.0-only license and the user documentation.

### Build

- bump rust to 1.100.1
