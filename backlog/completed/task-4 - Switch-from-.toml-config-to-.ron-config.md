---
id: TASK-4
title: Switch from .toml config to .ron config
status: Done
assignee: []
created_date: '2026-05-12 03:57'
updated_date: '2026-05-12 23:06'
labels: []
dependencies: []
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
This format supports a syntax close to rust's own. Use this as our configuration format, instead of TOML.

https://github.com/ron-rs/ron
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The `ron` crate is added to dependencies and `toml` is removed
- [x] #2 The `Node` enum in `src/models.rs` is cleaned up: `#[serde(untagged)]` and `FormType` hacks are removed
- [x] #3 `src/config.rs` uses `ron::from_str` and handles `ron::error::SpannedError`
- [x] #4 All tests in `src/config.rs` are rewritten to parse `.ron` strings instead of `.toml`
- [x] #5 The default config filename loaded in `src/main.rs` is changed from `tui-nav.toml` to `tui-nav.ron`
- [x] #6 `ARCHITECTURE.md` is updated to mention `tui-nav.ron` instead of `tui-nav.toml`
<!-- AC:END -->



## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
**Step 1: Update Dependencies**
* Modify `Cargo.toml`: Add `ron = "0.8"` and remove the `toml` dependency.

**Step 2: Clean up `models.rs`**
* Remove the `#[serde(untagged)]` attribute from the `Node` enum.
* Delete the `FormType` enum entirely.
* Remove the `_type: FormType` field from the `Node::Form` variant. RON naturally supports Serde's default external enum tagging, so these workarounds are no longer needed.

**Step 3: Update `config.rs` Parsing**
* Change the `ConfigError::Parse` variant to hold a `ron::error::SpannedError` instead of `toml::de::Error`.
* Update `load_config` to use `ron::from_str`.

**Step 4: Rewrite Tests in `config.rs`**
* Rewrite the `test_valid_config`, `test_config_missing_description_and_args`, and `test_config_form_node` tests.
* Replace the `toml_str` string literals with `ron_str` variables containing valid RON syntax representing the `Tree` structure (e.g., `Tree(nodes: [Group(name: "mix", children: [...])])`).
* Assertions will remain mostly identical.

**Step 5: Rename the File References**
* In `src/main.rs`, update the initialization block to load `"tui-nav.ron"`.
* In `ARCHITECTURE.md`, replace the references to `tui-nav.toml` with `tui-nav.ron` (lines 35-39).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Switched from .toml config to .ron config.

- Updated `Cargo.toml` to depend on `ron = "0.8"` and removed `toml`.
- Cleaned up `models.rs` by removing `#[serde(untagged)]`, the `FormType` enum, and the `_type` workaround on `Node::Form`.
- Updated `config.rs` parsing logic to `ron::from_str` and handling `ron::error::SpannedError`.
- Rewrote the unit tests in `config.rs` with valid RON strings.
- Renamed the configuration file reference in `src/main.rs` to `"tui-nav.ron"`.
- Updated `ARCHITECTURE.md` documentation to refer to `.ron` instead of `.toml`.

All tests passing successfully.
<!-- SECTION:FINAL_SUMMARY:END -->
