---
id: TASK-2.7
title: Implement Execution Handoff (exec syscall)
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 22:41'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: high
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a command is selected, cleanly restore terminal state and replace the TUI process using `std::os::unix::process::CommandExt::exec`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Selecting a command fully resets terminal to normal mode
- [x] #2 Application invokes exec system call to hand off to target process
- [x] #3 TUI does not linger as a parent process
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **Enhance Terminal Restoration**: 
   - Edit `src/tui.rs` to import `crossterm::cursor::Show`.
   - Update `restore_terminal()` to execute `stdout().execute(crossterm::cursor::Show)?` before disabling raw mode. This guarantees the cursor is un-hidden since `ratatui::Terminal::new()` hides it, and an `exec()` replaces the process before normal `Drop` routines might run.

2. **Explicit TUI Teardown in `main.rs`**: 
   - Modify `src/main.rs` to explicitly `drop(terminal)` right after the `app_state.run()` loop finishes. This ensures `ratatui` drops its internal state completely before we `exec`.
   - Keep the existing `CommandExt::exec()` logic which correctly handles process replacement and fulfills the "no parent process" requirement.

3. **Verification**: 
   - Confirm via `cargo check` and local shell execution that selecting a command fully restores the visual terminal state (including cursor) before launching the underlying command.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Completed execution handoff using the `exec` syscall.
- Added explicit restoration of the terminal cursor via `crossterm::cursor::Show` in the `restore_terminal` routine because `ratatui`'s `Terminal` hides it, and `exec()` drops the process before the terminal object's standard drop handler is called.
- Explicitly dropped the `ratatui::Terminal` instance right after the runloop terminates, guaranteeing resource flush before attempting the syscall.
- Maintained the existing structure that directly invokes `std::os::unix::process::CommandExt::exec()` and properly routes to a TUI error screen if the system call fails immediately.
The application cleanly replaces itself with the requested command and restores standard UI operation natively.
<!-- SECTION:FINAL_SUMMARY:END -->
