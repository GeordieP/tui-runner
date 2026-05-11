---
id: TASK-2.7
title: Implement Execution Handoff (exec syscall)
status: To Do
assignee: []
created_date: '2026-05-11 21:03'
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
- [ ] #1 Selecting a command fully resets terminal to normal mode
- [ ] #2 Application invokes exec system call to hand off to target process
- [ ] #3 TUI does not linger as a parent process
<!-- AC:END -->
