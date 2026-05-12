---
id: TASK-3
title: 'Feature: Forms'
status: Done
assignee: []
created_date: '2026-05-12 03:18'
updated_date: '2026-05-12 23:12'
labels: []
dependencies: []
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A generic form/input system for providing arguments to commands.

When a "form" node is run, it should show a TUI pop-up for the user to fill in a series of input fields, some marked optional or required. These inputs map to pre-defined argument 'slots' in the command that is subsequently executed.

Example use case: Passing a test name to a configured "run this specific test in isolation" command.

Configuration Syntax Example:

```toml
[[node]]
type = "form"
name = "Run Specific Test"
description = "Runs a single ExUnit test file"
executable = "mix"
args = ["test", "{{test_path}}"]

[[node.inputs]]
name = "test_path"
description = "Path to the test file (e.g., test/my_app/my_module_test.exs)"
required = true
```

Substitution Syntax:
Use handlebars style `{{input_name}}` in the `args` array.

Keybindings (when form pop-up is active):
- `Tab` / `Shift-Tab`: Next/Previous field
- `Up` / `Down`: Next/Previous field
- `Enter`: Submit form (executes if valid, shows inline error on required fields if invalid)
- `Esc`: Cancel form and close pop-up
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Complete all the sub-tasks (TASK-3.1, TASK-3.2, TASK-3.3)
<!-- AC:END -->





## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
We discussed typing of form inputs (e.g. string vs number). 
Decided on **Option A (Keep it simple/MVP)**: All inputs are treated as strings. The underlying CLI command is responsible for throwing an error if the user provides an invalid format (e.g. typing "abc" when a port number was expected). No client-side type validation will be added to the form at this time.
<!-- SECTION:NOTES:END -->
