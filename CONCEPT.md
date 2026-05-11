# CONCEPT:

A rust-based TUI navigation menu for your project's dev-env CLI.
Browse and run frequent commands, like `mix`, `npm`, `docker-compose`, etc


# UI:

a tui window with three vertical list-view panes, each taking a third of the horizontal space.

```
_______________________________
|     |             |         |
|     |             |         |
|     |             |         |
|pane1|    pane2    |  pane3  |
|     |             |         |
|     |             |         |
|_____|_____________|_________|
```

(similar to `yazi`, the file browser)

inside the list-view panes, we list out a tree-structure of:
- mix commands, and
- 'folders' of mix commands.

Example user journey:

INITIAL STATE:
- user runs our program, and sees:
- three-panes layout, with the middle pane focused, and `mix` highlighted.
- the left pane is empty, because they are starting at the top-level of the tree.
- the right pane shows the available `mix` commands to run

NAVIGATE DOWN THE TREE:
- user presses `right arrow ->` to navigate into `mix`
- the left pane now shows what the middle pane did;
- the middle pane brings into focus the available `mix` commands to run;
- the right pane now shows a description of whichever `mix` command is highlighted,
  or further 'folders' of nested commands if applicable.

NAVIGATE FURTHER DOWN THE TREE:
- user uses `up/down arrows` to navigate between mix commands
- user highlights `mix test` and presses enter
- the TUI closes, and `mix test` gets automatically run in the user's shell


# DEPENDENCIES:

- rustlang
- ratatui
