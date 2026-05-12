---
id: TASK-3.3
title: Form Submission & Interpolation
status: Done
assignee: []
created_date: '2026-05-12 20:20'
updated_date: '2026-05-12 22:46'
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
- [x] #1 When I press Enter in the form pop-up, AND a required field is empty, the form does NOT execute, and the empty required field is visually highlighted as an error.
- [x] #2 Given the form has an error state, pressing `Esc` clears the error and closes the pop-up.
- [x] #3 When I press Enter in the form pop-up, AND all required fields have text, the command execution process begins.
- [x] #4 During execution, any handlebars-style `{{input_name}}` placeholders in the `args` array are replaced with the user's string input.
- [x] #5 Given a user enters text, it is passed as a string during interpolation regardless of what type the underlying command expects.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Implementation Plan

**1. Update `FormState` (in `src/app.rs`)**
- Modify `FormState` struct to include `pub validation_errors: Vec<usize>` to track the indices of inputs that fail validation.
- When `Node::Form` is selected (`AppState::enter`), initialize `validation_errors: Vec::new()`.

**2. Handle Form Validation on Submission (in `src/app.rs`)**
- Add `KeyCode::Enter` to `handle_form_event`.
- When `Enter` is pressed:
  - Check all inputs where `input.required == true`. If `input.value.trim().is_empty()`, add its index to `validation_errors`.
  - If `validation_errors` is NOT empty, do not submit (updates `form_state.validation_errors`).
  - Clear a specific input's validation error automatically when the user types or backspaces in it (under `KeyCode::Char` and `KeyCode::Backspace`).

**3. Implement Argument Interpolation & Execution Handoff (in `src/app.rs`)**
- If `validation_errors` IS empty, proceed to execute:
  - Iterate over `args` of the form node.
  - For each `arg`, replace any occurrences of `{{input_name}}` with the user's provided `input.value` (as strings).
  - Construct a new `Node::Command` holding the interpolated `args` and the form's `executable`.
  - Set `self.command_to_run = Some(...)` and `self.should_quit = true`. (This leverages the existing handoff logic in `main.rs` which executes `Node::Command`).

**4. Update UI to Show Errors (in `src/ui.rs`)**
- In the Form pop-up rendering loop, check if `form_state.validation_errors.contains(&i)`.
- If an input has a validation error:
  - Render its border using `Color::Red`.
  - Append `- REQUIRED` to the input's title.
- Pressing `Esc` already clears the form by setting `active_form = None`, naturally fulfilling the "clears error and closes" requirement.

*Note: The basic form data models (`FormInput` and `Node::Form`) and form popup drawing mechanics are already implemented in the codebase. This plan focuses solely on submission handling, validation logic, visual error state, and string interpolation.*
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Implemented form submission and variable interpolation in `src/app.rs`. 
- Added `validation_errors: Vec<usize>` to `FormState` tracking empty required fields
- Implemented form submission under `KeyCode::Enter` with inline error generation
- Validated inputs render with a `Color::Red` border and `- REQUIRED` text via `src/ui.rs`
- Backspacing and entering characters clears a field's specific validation error via `.retain(...)`
- Replaces `{{input_name}}` with raw string text in arguments array upon valid submission, then delegates the resulting interpolated command node via `command_to_run`.

Tests passing / typechecking clear via `cargo check`.
<!-- SECTION:FINAL_SUMMARY:END -->
