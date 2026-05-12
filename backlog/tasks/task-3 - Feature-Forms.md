---
id: TASK-3
title: 'Feature: Forms'
status: To Do
assignee: []
created_date: '2026-05-12 03:18'
updated_date: '2026-05-12 03:38'
labels: []
dependencies: []
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A generic form/input system for providing arguments to commands.

When a "form" node is run, it should show a TUI pop-up for the user to fill in a series of input fields, some marked optional or required. These inputs map to pre-defined argument 'slots' in the command that is subsequently executed.

Example use case: Passing a test name to a configured "run this specific test in isolation" command.

Sub-tasks:

- Define form spec for the `tui-nav.toml` config file
- Specify a state struct for holding a list of form inputs and their current text value
- - form input enum could have `None`, or `Some<T>` value
- Parse the config file into the state struct
- UI layout; render a form based on the state struct
- Submitting the form, running the command with substitutions from the state
- - TODO: how should the substitutions be specified in the config?
<!-- SECTION:DESCRIPTION:END -->
