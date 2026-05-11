use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::AppState;

pub fn render(frame: &mut Frame, _app: &AppState) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![
            Constraint::Percentage(25), // Left Pane (Parent)
            Constraint::Percentage(50), // Middle Pane (Active)
            Constraint::Percentage(25), // Right Pane (Preview)
        ])
        .split(frame.area());

    // Basic styling using default terminal colors (ANSI)
    let block_style = Style::default().fg(Color::Reset).bg(Color::Reset);

    // Left Pane
    let left_block = Block::default()
        .title("Parent")
        .borders(Borders::ALL)
        .style(block_style);
    frame.render_widget(Paragraph::new("...").block(left_block), layout[0]);

    // Middle Pane
    let middle_block = Block::default()
        .title("Commands")
        .borders(Borders::ALL)
        .style(block_style);
    frame.render_widget(Paragraph::new("Active items will go here.").block(middle_block), layout[1]);

    // Right Pane
    let right_block = Block::default()
        .title("Preview")
        .borders(Borders::ALL)
        .style(block_style);
    frame.render_widget(Paragraph::new("Details/Preview.").block(right_block), layout[2]);
}
