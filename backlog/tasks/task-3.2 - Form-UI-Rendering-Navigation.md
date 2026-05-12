---
id: TASK-3.2
title: Form UI Rendering & Navigation
status: To Do
assignee: []
created_date: '2026-05-12 20:20'
labels: []
dependencies: []
parent_task_id: TASK-3
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the Forms feature.
Focuses on rendering the TUI overlay pop-up for the form, displaying the input fields, and handling all keyboard events for typing text, switching focus between fields, and closing the pop-up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Given I am focused on a `Node::Form` in the TUI, the right pane (preview) shows the command and the expected inputs.
- [ ] #2 When I press Enter on a `Node::Form`, a pop-up form overlay appears.
- [ ] #3 Given the form pop-up is active, I can type text into the currently focused input field.
- [ ] #4 Given the form pop-up is active, pressing Tab/Shift-Tab or Up/Down cycles focus between the input fields.
- [ ] #5 Given the form pop-up is active, pressing `Esc` closes the pop-up without executing the command and returns focus to the main tree view.
<!-- AC:END -->
