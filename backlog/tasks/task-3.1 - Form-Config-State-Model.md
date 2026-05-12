---
id: TASK-3.1
title: Form Config & State Model
status: To Do
assignee:
created_date: '2026-05-12 20:20'
updated_date: '2026-05-12 21:42'
labels: []
dependencies: []
parent_task_id: TASK-3
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the Forms feature.
Focuses on updating the configuration parser (`tui-nav.toml`) to recognize `type = "form"` nodes, adding a new `Node::Form` enum variant, and establishing the state structures (`FormState` inside `AppState`) needed to track a form's active inputs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Given `tui-nav.toml` defines a `[[node]]` of `type = "form"`, it is parsed into a `Node::Form` variant.
- [x] #2 Given a form node defines `inputs`, each input parses `name`, `description` (optional), and `required` (boolean, default true).
- [x] #3 `AppState` has a structure to hold an active form's state (e.g. `FormState`), tracking input values and currently focused index.
<!-- AC:END -->

