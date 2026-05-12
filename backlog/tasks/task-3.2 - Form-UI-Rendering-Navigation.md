---
id: TASK-3.2
title: Form UI Rendering & Navigation
status: Done
assignee: []
created_date: '2026-05-12 20:20'
updated_date: '2026-05-12 22:24'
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
- [x] #1 Given I am focused on a `Node::Form` in the TUI, the right pane (preview) shows the command and the expected inputs.
- [x] #2 When I press Enter on a `Node::Form`, a pop-up form overlay appears.
- [x] #3 Given the form pop-up is active, I can type text into the currently focused input field.
- [x] #4 Given the form pop-up is active, pressing Tab/Shift-Tab or Up/Down cycles focus between the input fields.
- [x] #5 Given the form pop-up is active, pressing `Esc` closes the pop-up without executing the command and returns focus to the main tree view.
<!-- AC:END -->



## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Status of Acceptance Criteria:**
* **AC #1** (Preview pane shows command/expected inputs) is **ALREADY DONE** in `ui.rs`.
* **AC #2** (Pressing Enter opens pop-up) is partially done via `AppState::enter()` initializing `active_form`, but rendering logic needs to be written.

**Implementation Plan:**

1. **Event Handling (`src/app.rs`)**:
   * Update the `run` loop in `AppState`. Instead of globally handling keys, check `if let Some(form_state) = &mut self.active_form`.
   * Add a `mut` accessor for `inputs` in `FormState` to easily modify `value`.
   * If a form is active, intercept events:
     * `Esc`: Set `self.active_form = None`.
     * `Tab` or `Down`: Increment `focused_index` (modulo `inputs.len()`).
     * `BackTab` (Shift+Tab) or `Up`: Decrement `focused_index`.
     * `Char(c)`: Append `c` to the `value` of the currently focused input.
     * `Backspace`: Pop the last character from the `value` of the focused input.
   * Else, fallback to normal navigation events.

2. **UI Overlay (`src/ui.rs`)**:
   * At the end of `render`, check if `app.active_form` is `Some`.
   * If it is, draw an overlay (pop-up) utilizing `ratatui::widgets::Clear`.
   * Create a helper function `centered_rect(percent_x, percent_y, area)` to calculate the dimensions.
   * Render a main `Block` with `Borders::ALL` titled with the Form's name.
   * Inside, render each `FormInput`. For each input:
     * Show its name/description.
     * Show an input box (can be a `Paragraph` inside a `Block`) containing the current `value`.
     * If the input is the currently focused one (`focused_index`), highlight it (e.g., using `Style::default().fg(Color::Yellow)` for borders).
     * Simulate a cursor by placing a special character or styling the end of the string.
<!-- SECTION:NOTES:END -->
