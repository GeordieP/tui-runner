---
id: TASK-2.4
title: Setup TUI Framework and Basic Layout
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 21:37'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: high
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Initialize Ratatui and crossterm, set up the terminal enter/leave modes, and structure the 3 horizontal panes (Left, Middle, Right) using base ANSI colors.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Terminal alternate screen and raw mode are properly initialized and restored on exit
- [x] #2 UI divides into three horizontal panes
- [x] #3 Default ANSI colors are used for styling
<!-- AC:END -->



## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **Terminal Setup (`src/tui.rs`)**: Create initialization/restoration functions using `crossterm` (raw mode, alternate screen) and setup `ratatui::Terminal`. Add panic hook to ensure terminal state is always restored correctly even on crash.
2. **App State (`src/app.rs`)**: Define `App` struct holding the `should_quit` flag and the loaded config `Tree`. Implement the main event loop listening for `q` or `Esc` to toggle the exit flag.
3. **UI Implementation (`src/ui.rs`)**: Implement a `render` function that accepts a `ratatui::Frame`. Construct a horizontal `Layout` dividing the space into 3 chunks (Left, Middle, Right). Render three placeholder `Block`s with borders to represent the panes. Use `ratatui::style::Color::Reset` to stick to basic ANSI colors.
4. **Integration (`src/main.rs`)**: Tie it together: load config, initialize TUI, start the `App` loop passing in the terminal and state, and finally restore the terminal on exit.
<!-- SECTION:PLAN:END -->
