---
id: TASK-2.3
title: Implement State Management (AppState)
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 22:05'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: high
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Implement `AppState` to track navigation, paths, cursor positions per group, quit flag, and command to run.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 AppState struct includes nodes, path, cursor_positions, should_quit, and command_to_run
- [x] #2 Cursor position per group is remembered when navigating back and forth
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rename `App` struct to `AppState` in `src/app.rs`.
2. Update the `AppState` structure to hold the required fields:
   - `nodes: Vec<Node>` (top-level nodes).
   - `path: Vec<usize>` (stores indices representing the drill-down state into groups).
   - `cursor_positions: HashMap<Vec<usize>, usize>` (maps a path, e.g., `[]` or `[0]`, to the currently selected item index in that group to remember scroll/selection position).
   - `should_quit: bool` (flag for quitting the TUI).
   - `command_to_run: Option<Node>` (stores the command selected for execution).
3. Update the `AppState::new(nodes: Vec<Node>)` constructor to initialize these fields. The root path (`vec![]`) should have its cursor position initialized to `0` in `cursor_positions`.
4. Implement state navigation methods on `AppState`:
   - `current_items()`: Helper to return the slice of nodes for the current `path`.
   - `next()`: Selects the next item in the current group, updating `cursor_positions` for the active path (handles wrap-around).
   - `previous()`: Selects the previous item in the current group (handles wrap-around).
   - `enter()`: 
     - If the currently selected item is a `Group`, pushes its index to `path`. Initializes its cursor position to `0` if not already visited.
     - If it's a `Command`, clones the node into `command_to_run` and sets `should_quit = true` to break the event loop.
   - `go_back()`: Pops the last index from `path` if it's not empty.
5. Update the event loop in `AppState::run` to respond to key presses (`Up`/`Down`/`Enter`/`Esc` and vim keys `k`/`j`/`l`/`h`) by invoking the corresponding state navigation methods.
6. Update references to `App` in `src/main.rs` and `src/ui.rs` to use `AppState` and pass a reference to `AppState` into the `ui::render` function (so it can be prepared for TASK-2.4).
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented `AppState` structure that tracks `nodes`, `path`, `cursor_positions`, `should_quit`, and `command_to_run`. The terminal event loop now navigates the command tree using Up/Down, Left/Right, Enter, Esc, and vim-like bindings (`k`, `j`, `h`, `l`), pushing and popping navigation path indices appropriately and persisting the selected indices in a hashmap. Project compiles cleanly.
<!-- SECTION:FINAL_SUMMARY:END -->
