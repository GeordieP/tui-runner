use std::collections::HashMap;
use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::{
    models::{Node, Tree},
    ui,
};

pub struct FormState {
    pub form_node: Node,
    pub focused_index: usize,
}

pub struct AppState {
    pub nodes: Vec<Node>,
    pub path: Vec<usize>,
    pub cursor_positions: HashMap<Vec<usize>, usize>,
    pub should_quit: bool,
    pub command_to_run: Option<Node>,
    pub active_form: Option<FormState>,
}

impl AppState {
    pub fn new(tree: Tree) -> Self {
        let mut cursor_positions = HashMap::new();
        cursor_positions.insert(vec![], 0);

        Self {
            nodes: tree.nodes,
            path: Vec::new(),
            cursor_positions,
            should_quit: false,
            command_to_run: None,
            active_form: None,
        }
    }

    pub fn parent_items(&self) -> &[Node] {
        if self.path.is_empty() {
            return &[];
        }
        let mut current_nodes = self.nodes.as_slice();
        // Traverse down to the parent (one level above current path)
        for &index in &self.path[0..self.path.len() - 1] {
            if let Some(Node::Group { children, .. }) = current_nodes.get(index) {
                current_nodes = children.as_slice();
            } else {
                return &[];
            }
        }
        current_nodes
    }

    pub fn selected_node(&self) -> Option<&Node> {
        let items = self.current_items();
        items.get(self.cursor_position())
    }

    pub fn current_items(&self) -> &[Node] {
        let mut current_nodes = self.nodes.as_slice();
        for &index in &self.path {
            if let Some(Node::Group { children, .. }) = current_nodes.get(index) {
                current_nodes = children.as_slice();
            } else {
                return &[];
            }
        }
        current_nodes
    }

    pub fn cursor_position(&self) -> usize {
        *self.cursor_positions.get(&self.path).unwrap_or(&0)
    }

    pub fn next(&mut self) {
        let items_len = self.current_items().len();
        if items_len == 0 {
            return;
        }

        let pos = self.cursor_positions.entry(self.path.clone()).or_insert(0);
        if *pos < items_len - 1 {
            *pos += 1;
        } else {
            *pos = 0; // wrap around
        }
    }

    pub fn previous(&mut self) {
        let items_len = self.current_items().len();
        if items_len == 0 {
            return;
        }

        let pos = self.cursor_positions.entry(self.path.clone()).or_insert(0);
        if *pos > 0 {
            *pos -= 1;
        } else {
            *pos = items_len - 1; // wrap around
        }
    }

    pub fn enter(&mut self) {
        let items = self.current_items();
        let pos = self.cursor_position();

        if let Some(node) = items.get(pos) {
            match node {
                Node::Group { .. } => {
                    self.path.push(pos);
                    // Initialize cursor for the new path if it doesn't exist
                    self.cursor_positions.entry(self.path.clone()).or_insert(0);
                }
                Node::Command { .. } => {
                    self.command_to_run = Some(node.clone());
                    self.should_quit = true;
                }
                Node::Form { .. } => {
                    self.active_form = Some(FormState {
                        form_node: node.clone(),
                        focused_index: 0,
                    });
                }
            }
        }
    }

    pub fn go_back(&mut self) {
        self.path.pop();
    }

    pub fn run(
        &mut self,
        terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    ) -> io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| ui::render(frame, self))?;

            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                            KeyCode::Down | KeyCode::Char('j') => self.next(),
                            KeyCode::Up | KeyCode::Char('k') => self.previous(),
                            KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter => self.enter(),
                            KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => self.go_back(),
                            _ => {}
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn run_error_screen(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    error_msg: &str,
) -> io::Result<()> {
    let msg = format!("{}\n\nPress 'q' or 'Esc' to exit.", error_msg);
    loop {
        terminal.draw(|frame| ui::render_error(frame, &msg))?;

        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}
