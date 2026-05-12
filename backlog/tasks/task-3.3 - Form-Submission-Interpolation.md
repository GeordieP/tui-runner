---
id: TASK-3.3
title: Form Submission & Interpolation
status: To Do
assignee: []
created_date: '2026-05-12 20:20'
labels: []
dependencies: []
parent_task_id: TASK-3
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the Forms feature.
Focuses on the form submission phase: validating required fields, showing inline errors if validation fails, interpolating the string values into the command arguments, and handing off execution.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When I press Enter in the form pop-up, AND a required field is empty, the form does NOT execute, and the empty required field is visually highlighted as an error.
- [ ] #2 Given the form has an error state, pressing `Esc` clears the error and closes the pop-up.
- [ ] #3 When I press Enter in the form pop-up, AND all required fields have text, the command execution process begins.
- [ ] #4 During execution, any handlebars-style `{{input_name}}` placeholders in the `args` array are replaced with the user's string input.
- [ ] #5 Given a user enters text, it is passed as a string during interpolation regardless of what type the underlying command expects.
<!-- AC:END -->
