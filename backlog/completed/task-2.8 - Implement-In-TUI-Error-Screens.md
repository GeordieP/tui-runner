---
id: TASK-2.8
title: Implement In-TUI Error Screens
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 22:28'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: medium
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Display friendly error screens within the TUI if config parsing fails on startup or if the command execution fails.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Invalid config shows TUI error screen instead of crashing
- [x] #2 Execution failure (e.g. binary not found) displays TUI error screen
- [x] #3 User can press 'q' to exit error screens
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Implementation Plan

1.  **Create a Dedicated Error Screen Loop (`app::run_error_screen`)**:
    *   Create a new function that takes `&mut ratatui::Terminal` and an error message `&str`.
    *   Run a minimal event loop (similar to `AppState::run`) that renders an error widget and waits for `q` or `Esc` to break.
    *   Create a corresponding `ui::render_error` function to draw a red-bordered `Paragraph` displaying the error message.

2.  **Handle Config Parsing Errors (Criteria #1 & #3)**:
    *   Modify `main.rs` so that if `config::load_config` fails, it initializes the terminal via `tui::init_terminal()`, passes the config error to `run_error_screen`, and then restores the terminal and exits cleanly instead of immediately crashing with `std::process::exit(1)`.

3.  **Implement Execution and its Error Handling (Criteria #2 & #3)**:
    *   In `main.rs`, update the execution handoff block. Right now, it's just a comment `// The actual exec logic will be added in a later task`.
    *   Use `std::os::unix::process::CommandExt::exec` to replace the process.
    *   Remember to `tui::restore_terminal()` *before* calling `exec` so the spawned process has a clean standard terminal.
    *   Since `exec()` only returns if it fails, capture the returned `std::io::Error`.
    *   If it fails, re-initialize the terminal, show the `run_error_screen` with the execution error (e.g. "Executable not found"), wait for the user to quit, and then restore the terminal again.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented error screens within the TUI for configuration parsing failures and command execution failures.

- Created `ui::render_error` to draw a centered paragraph with a red border containing the error message.
- Created `app::run_error_screen` event loop that allows exiting the error screen with `q` or `Esc`.
- Modified `main.rs` to catch errors from `config::load_config` and pass them to the TUI error screen.
- Implemented the actual `std::os::unix::process::CommandExt::exec` system call logic in `main.rs` to replace the TUI process with the command execution process.
- Wrapped the execution logic in an error handler so that if `exec` fails (e.g. invalid binary path), the TUI is briefly re-initialized to display the specific execution failure before exiting.
<!-- SECTION:FINAL_SUMMARY:END -->
