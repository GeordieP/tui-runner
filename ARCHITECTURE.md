# ARCHITECTURE

## 1. System Overview
The application is a terminal user interface (TUI) built in Rust using the `ratatui` library. It presents a hierarchical, 3-pane file-browser-like interface (inspired by `yazi`) for navigating and executing project-specific CLI commands (e.g., `mix`, `npm`, `docker-compose`).

## 2. Core Data Model
The system represents commands as a hierarchical tree structure.

*   **`Node` Enum**:
    *   `Group(name, children)`: A folder-like node containing other nodes (e.g., the `mix` root, or a namespace like `mix ecto`).
    *   `Command(name, executable, args, description)`: A leaf node representing a runnable command (e.g., `mix test`).
    *   `Form(name, executable, args, description, inputs)`: A leaf node representing a runnable command that requires user input before execution. `inputs` defines the expected fields.
*   **`Tree`**: The root structure holding the top-level nodes.

## 3. State Management (`AppState`)
The application requires a state manager to track navigation through the tree:
*   `nodes`: The complete command tree.
*   `path`: A stack (vector) of references or indices representing the user's drill-down path into the nested groups.
*   `cursor_positions`: A mechanism (e.g., a Map or stored directly on `Group` nodes) to remember the selected item index for *every* group. This ensures that backing out of a group and re-entering it preserves the previous scroll/selection position.
*   `should_quit`: Boolean flag to signal application termination (e.g. user pressed `q` or `Esc`).
*   `command_to_run`: An `Option<Command>` that gets populated when the user hits Enter.

## 4. UI Layout & Rendering
Using `ratatui`, the UI is divided horizontally into three chunks:
1.  **Left Pane (Parent Context):** Shows the items in the parent group of the current context. If at the root level, this pane is empty.
2.  **Middle Pane (Active Context):** Displays the children of the currently navigated group. The specific `cursor_position` for this active group drives the highlighted style here, and handles up/down navigation.
3.  **Right Pane (Preview Context):** 
    *   If the middle pane highlights a `Group`, this shows its children (giving the user a preview of what's inside).
    *   If the middle pane highlights a `Command`, this shows the command's description, arguments, and full execution string.

**Styling:**
The UI will rely on **Base ANSI colors** to ensure it looks natural and respects the user's existing terminal theme (e.g., using default text colors, with basic inversions or bolding for highlights).

## 5. Command Discovery / Configuration
The application populates its `Tree` of commands purely through **Static Configuration**.
It will read a local configuration file named `tui-nav.toml` provided by the user in their project root. This allows for a generic MVP where the user can manually define any runner (`mix`, `npm`, `docker-compose`, scripts) and design the exact nested hierarchy they desire.

## 6. Error Handling
*   **Startup / Config Parsing Errors:** If `tui-nav.toml` cannot be read or parsed, the TUI will display an error screen internally rather than crashing out. The user can press `q` to exit.
*   **Execution Errors:** Handled by the underlying OS since we use `exec`, but any failure *during* the `exec` call itself (e.g. executable not found) will be displayed via the in-TUI error screen.

## 7. Execution Handoff
When a user presses `Enter` on a `Command` node:
1. The Ratatui terminal state is completely restored (leaving the alternate screen, resetting terminal modes).
2. The TUI application invokes the `exec` system call (via Rust's `std::os::unix::process::CommandExt::exec`).
3. This completely replaces the current TUI process with the target command process. This ensures the cleanest possible handoff, allowing the new command to inherit the standard I/O directly without the TUI lingering as a parent process.
