---
id: TASK-2.2
title: Implement Configuration Parsing (tui-nav.toml)
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 21:28'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: high
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Read and parse the static `tui-nav.toml` configuration file into the `Tree` structure.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 App reads tui-nav.toml from project root
- [x] #2 Parses nested groups and commands correctly into Tree structure
- [x] #3 Handles missing/invalid config and returns appropriate Result/Error types
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **Update Data Models for Deserialization**:
   - In `src/models.rs`, add `serde::Deserialize` derives to `Node` and `Tree`.
   - Apply `#[serde(untagged)]` to the `Node` enum so `serde` can automatically distinguish between `Group` (presence of `children` array) and `Command` (presence of `executable` string).
   - Add `#[serde(default)]` to optional fields like `args` and `description` to make the TOML cleaner for the user.

2. **Define Configuration Error Types**:
   - Create a custom error enum (e.g., `ConfigError`) to handle various failure modes gracefully, such as:
     - `IoError` (file missing, permission issues)
     - `ParseError` (invalid TOML syntax, invalid schema)

3. **Implement Configuration Loading Logic**:
   - Create a module `src/config.rs` (or add logic inside `models.rs`) with a `pub fn load_config() -> Result<Tree, ConfigError>`.
   - The function will attempt to read `tui-nav.toml` from the current directory using `std::fs::read_to_string`.
   - Parse the file content using `toml::from_str`.

4. **Integrate and Test**:
   - Update `src/main.rs` to call `load_config()`.
   - Handle the `Result`: if it's an error, print a clear message (we will later route this to a TUI error screen as per Architecture step 6, but for now `eprintln!` or simple output is sufficient).
   - Add unit tests in `models.rs` or `config.rs` testing parsing of both valid TOML structures and invalid ones.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented TOML parsing using `serde` and `toml` crates. Added `Deserialize` macro derivations with untagged representations for our command tree node representations. Implemented a `load_config` method which reads from the filesystem and correctly deserializes `tui-nav.toml`. Implemented error handling via a `ConfigError` type. All automated tests passing.
<!-- SECTION:FINAL_SUMMARY:END -->
