use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::{models::Tree, ui};

pub struct App {
    pub should_quit: bool,
    pub tree: Tree,
}

impl App {
    pub fn new(tree: Tree) -> Self {
        Self {
            should_quit: false,
            tree,
        }
    }

    pub fn run(
        &mut self,
        terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    ) -> io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| ui::render(frame))?;

            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                            _ => {}
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
