---
id: TASK-2.5
title: Implement UI Rendering Logic
status: Done
assignee: []
created_date: '2026-05-11 21:03'
updated_date: '2026-05-11 22:19'
labels: []
dependencies: []
parent_task_id: TASK-2
priority: medium
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Render content correctly into the three panes based on current `AppState` (Parent Context, Active Context, Preview Context).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Left pane shows parent group items or empty if at root
- [x] #2 Middle pane shows active group items and highlights current selection
- [x] #3 Right pane shows preview of selected group or command details
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Implementation Plan

1. **Extend `AppState` (in `src/app.rs`)**:
   - Add `pub fn parent_items(&self) -> &[Node]`: Returns the nodes of the parent group. If `self.path` is empty, returns an empty slice. If `self.path` has elements, it evaluates the nodes array up to `path.len() - 1`.
   - Add `pub fn selected_node(&self) -> Option<&Node>`: Returns the currently highlighted node in the middle pane (using `self.current_items().get(self.cursor_position())`).

2. **Update UI Rendering (in `src/ui.rs`)**:
   - **Imports**: Add `List`, `ListItem`, `ListState` to imports, along with text modifiers (`Modifier` and `Text`/`Line` from ratatui).
   - **Left Pane (Parent Context)**:
     - Render a `List` of `app.parent_items()`.
     - Create a `ListState` and, if `app.path` is not empty, set its selected index to `*app.path.last().unwrap()`. 
     - Style the list items and the selected item (e.g., use a dim color or soft highlight to indicate it's the parent context).
   - **Middle Pane (Active Context)**:
     - Render a `List` of `app.current_items()`.
     - Create a `ListState` and set its selected index to `app.cursor_position()`.
     - Style the highlighted item prominently (e.g., using `Modifier::REVERSED` or `Color::Yellow`).
   - **Right Pane (Preview Context)**:
     - Get the `app.selected_node()`.
     - If it's a `Group`, render a `List` of its children's names (as a preview of what's inside).
     - If it's a `Command`, render a `Paragraph` detailing the `executable`, `args`, and `description`. Use nicely formatted `Line` and `Span` widgets for bold labels and readable text.

3. **Verify**:
   - Ensure the application builds (`cargo build`).
   - (User manual test) Run the TUI and navigate to verify the 3 panes update contextually as we move up/down/in/out.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Extended `AppState` with `parent_items` and `selected_node` helpers. Updated `src/ui.rs` to render the 3 panes correctly using `List` and `Paragraph` widgets from ratatui, along with contextual list state handling for highlights.
<!-- SECTION:FINAL_SUMMARY:END -->
