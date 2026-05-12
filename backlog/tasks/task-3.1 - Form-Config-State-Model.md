---
id: TASK-3.1
title: Form Config & State Model
status: Done
assignee:
  - opencode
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **Model Updates (`src/models.rs`)**:
   - Add a helper for the default true boolean (`fn default_true() -> bool { true }`).
   - Add a `FormInput` struct deriving `Deserialize`:
     ```rust
     #[derive(Debug, Clone, PartialEq, Deserialize)]
     pub struct FormInput {
         pub name: String,
         pub description: Option<String>,
         #[serde(default = "default_true")]
         pub required: bool,
         #[serde(skip)]
         pub value: String, // Tracks the user's current input
     }
     ```
   - Update the `Node` enum to include a `Form` variant. Use an internally tagged or untagged approach that strictly matches `type = "form"` to differentiate it from Group/Command. It will hold `name`, `executable`, `args`, `description` and `inputs: Vec<FormInput>`.
   - Update `Node::name()` to support the new `Form` variant.

2. **Config Tests (`src/config.rs` & `src/models.rs`)**:
   - Add unit tests to verify that `type = "form"` correctly parses into `Node::Form`.
   - Ensure the tests check that the `required` field defaults to `true` and `value` defaults to an empty string.

3. **State Updates (`src/app.rs`)**:
   - Add a `FormState` struct to track the UI state for an active form:
     ```rust
     #[derive(Debug)]
     pub struct FormState {
         pub form_node: Node,      // A clone of the Node::Form being filled
         pub focused_index: usize, // The currently focused input field
     }
     ```
   - Update `AppState` to include `pub active_form: Option<FormState>`.
   - Initialize `active_form` as `None` in `AppState::new()`.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added a `FormInput` struct and updated the `Node` enum to support a `Node::Form` variant matching `type = "form"`. This variant holds arguments, description, executable, and a vector of inputs. Inputs default `required` to true and ignore `value` on deserialization so they start empty.

Added unit tests to parse nested nodes correctly and verify the defaults are handled appropriately. The `ui` layer was updated to safely render the form variant in the command preview pane.

Also extended `AppState` with an `active_form: Option<FormState>` to hold the active UI form filling view in the future.
<!-- SECTION:FINAL_SUMMARY:END -->
