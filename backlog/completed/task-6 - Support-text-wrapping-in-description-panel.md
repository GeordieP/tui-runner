---
id: TASK-6
title: Support text wrapping in description panel
status: Done
assignee:
  - opencode
created_date: '2026-05-13 01:35'
updated_date: '2026-05-13 20:48'
labels: []
dependencies: []
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Currently the description panel lets text flow out of view. It should wrap instead.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Implementation Plan
1. **Target**: `src/ui.rs`
2. **Action**: In the `match app.selected_node()` block, locate the rendering of `Node::Command` and `Node::Form`.
3. Modify `Paragraph::new(text).block(right_block)` to `Paragraph::new(text).block(right_block).wrap(Wrap { trim: true })` for both `Node::Command` and `Node::Form` (around lines 167 and 195).
4. `Wrap` is already imported from `ratatui::widgets`, so we don't need any new imports.
5. **Verification**: Run `cargo check` and `cargo test` to ensure there are no syntax errors, and manually verify or consider the task complete if compilation succeeds.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The description panel now wraps text. Added `.wrap(Wrap { trim: true })` to the rendering of `Paragraph` for both `Node::Command` and `Node::Form` items in the right-side preview pane (`src/ui.rs`). Tested with `cargo check` and `cargo test` which succeeded.
<!-- SECTION:FINAL_SUMMARY:END -->
