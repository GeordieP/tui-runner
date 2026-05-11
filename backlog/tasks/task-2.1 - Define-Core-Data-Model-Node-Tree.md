---
id: TASK-2.1
title: 'Define Core Data Model (Node, Tree)'
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 21:15'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: high
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implement the `Node` enum (Group, Command) and `Tree` struct representing the hierarchical command tree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Node enum supports Group and Command variants
- [x] #2 Tree struct holds top-level nodes
- [x] #3 Unit tests cover basic tree construction
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **Create `src/models.rs`**: Introduce a new module to hold the core data structures.
2. **Define `Node` Enum**: Create a `Node` enum with two struct-like variants:
   - `Group { name: String, children: Vec<Node> }`
   - `Command { name: String, executable: String, args: Vec<String>, description: String }`
   - Add derivations for `Debug`, `Clone`, `PartialEq` to facilitate testing and future use.
   - Implement helper methods like `name(&self) -> &str` to easily retrieve a node's name.
3. **Define `Tree` Struct**: Create a `Tree` struct containing `nodes: Vec<Node>` to hold the top-level nodes of the hierarchy.
4. **Implement Unit Tests**: Add a `#[cfg(test)]` module inside `src/models.rs` to test the construction of a simple `Tree` containing nested `Group`s and `Command`s.
5. **Update `src/main.rs`**: Add `mod models;` so the new module is compiled.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented the core data model.

- Created `src/models.rs` containing `Node` (Group, Command variants) and `Tree` structs.
- Included necessary derivations (`Debug`, `Clone`, `PartialEq`) and a `name()` helper for `Node`.
- Verified basic tree construction with unit tests.
- Formatted, linted, and confirmed all tests pass.
<!-- SECTION:FINAL_SUMMARY:END -->
