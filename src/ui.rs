use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

use crate::app::AppState;
use crate::models::Node;

fn centered_rect(percent_x: u16, percent_y: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

pub fn render_error(frame: &mut Frame, error_msg: &str) {
    let block = Block::default()
        .title("Error")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    let paragraph = Paragraph::new(error_msg)
        .block(block)
        .wrap(Wrap { trim: true });

    let area = frame.area();
    // Create a smaller centered box for the error
    let vertical_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(area);
        
    let horizontal_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(vertical_layout[1]);

    frame.render_widget(paragraph, horizontal_layout[1]);
}

pub fn render(frame: &mut Frame, app: &AppState) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![
            Constraint::Percentage(25), // Left Pane (Parent)
            Constraint::Percentage(40), // Middle Pane (Active)
            Constraint::Percentage(35), // Right Pane (Preview)
        ])
        .split(frame.area());

    // Basic styling
    let block_style = Style::default().fg(Color::Reset).bg(Color::Reset);
    let highlight_style = Style::default().add_modifier(Modifier::REVERSED);
    let parent_highlight_style = Style::default().fg(Color::DarkGray).add_modifier(Modifier::REVERSED);

    // 1. Left Pane (Parent)
    let parent_block = Block::default()
        .title("Parent")
        .borders(Borders::ALL)
        .style(block_style);
    
    let parent_items = app.parent_items();
    let mut parent_list_state = ListState::default();
    
    if parent_items.is_empty() {
        frame.render_widget(Paragraph::new("").block(parent_block), layout[0]);
    } else {
        if let Some(parent_index) = app.path.last() {
            parent_list_state.select(Some(*parent_index));
        }
        let items: Vec<ListItem> = parent_items
            .iter()
            .map(|node| ListItem::new(node.name().to_string()).style(Style::default().fg(Color::DarkGray)))
            .collect();
        let list = List::new(items)
            .block(parent_block)
            .highlight_style(parent_highlight_style)
            // Show highlight symbol in parent to indicate where we came from
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, layout[0], &mut parent_list_state);
    }

    // 2. Middle Pane (Active)
    let middle_block = Block::default()
        .title("Commands")
        .borders(Borders::ALL)
        .style(block_style);
    
    let current_items = app.current_items();
    let items: Vec<ListItem> = current_items
        .iter()
        .map(|node| {
            let prefix = match node {
                Node::Group { .. } => "📁 ",
                Node::Command { .. } => "⚡ ",
                Node::Form { .. } => "📝 ",
            };
            ListItem::new(format!("{}{}", prefix, node.name()))
        })
        .collect();

    let middle_list = List::new(items)
        .block(middle_block)
        .highlight_style(highlight_style);

    let mut middle_list_state = ListState::default();
    if !current_items.is_empty() {
        middle_list_state.select(Some(app.cursor_position()));
    }
    
    frame.render_stateful_widget(middle_list, layout[1], &mut middle_list_state);

    // 3. Right Pane (Preview)
    let right_block = Block::default()
        .title("Preview")
        .borders(Borders::ALL)
        .style(block_style);

    match app.selected_node() {
        Some(Node::Group { children, .. }) => {
            let items: Vec<ListItem> = children
                .iter()
                .map(|node| ListItem::new(node.name().to_string()))
                .collect();
            let preview_list = List::new(items).block(right_block);
            frame.render_widget(preview_list, layout[2]);
        }
        Some(Node::Command { executable, args, description, .. }) => {
            let full_cmd = format!("{} {}", executable, args.join(" "));
            
            let text = vec![
                Line::from(vec![
                    Span::styled("Description: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(description),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::styled("Command: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(full_cmd),
                ]),
            ];

            let preview_paragraph = Paragraph::new(text)
                .block(right_block)
                .wrap(Wrap { trim: true });
            frame.render_widget(preview_paragraph, layout[2]);
        }
        Some(Node::Form { executable, args, description, inputs, .. }) => {
            let full_cmd = format!("{} {}", executable, args.join(" "));
            
            let mut text = vec![
                Line::from(vec![
                    Span::styled("Description: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(description),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::styled("Command (Template): ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(full_cmd),
                ]),
                Line::from(""),
                Line::from(vec![
                    Span::styled("Inputs required: ", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw(inputs.len().to_string()),
                ]),
            ];

            for input in inputs {
                let req_indicator = if input.required { "[*]" } else { "[ ]" };
                text.push(Line::from(format!("  {} {} - {}", req_indicator, input.name, input.description.as_deref().unwrap_or(""))));
            }

            let preview_paragraph = Paragraph::new(text)
                .block(right_block)
                .wrap(Wrap { trim: true });
            frame.render_widget(preview_paragraph, layout[2]);
        }
        None => {
            frame.render_widget(Paragraph::new("").block(right_block), layout[2]);
        }
    }

    // 4. Form Pop-up Overlay
    if let Some(form_state) = &app.active_form {
        if let Node::Form { name, inputs, .. } = &form_state.form_node {
            let area = centered_rect(60, 60, frame.area());
            frame.render_widget(Clear, area);

            let block = Block::default()
                .title(format!(" {} ", name))
                .borders(Borders::ALL)
                .style(Style::default().fg(Color::Reset));
            
            let inner_area = block.inner(area);
            frame.render_widget(block, area);

            let mut constraints = Vec::new();
            for _ in inputs {
                constraints.push(Constraint::Length(4)); // Title line + top border + text + bottom border
            }
            constraints.push(Constraint::Min(0));

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints(constraints)
                .split(inner_area);

            for (i, input) in inputs.iter().enumerate() {
                if i >= chunks.len() - 1 {
                    break;
                }
                
                let is_focused = i == form_state.focused_index;
                let has_error = form_state.validation_errors.contains(&i);
                
                let color = if has_error {
                    Color::Red
                } else if is_focused { 
                    Color::Yellow 
                } else { 
                    Color::DarkGray 
                };

                let mut input_title = if let Some(desc) = &input.description {
                    format!("{} ({})", input.name, desc)
                } else {
                    input.name.clone()
                };
                
                if has_error {
                    input_title.push_str(" - REQUIRED");
                }

                let display_text = if is_focused {
                    format!("{}█", input.value)
                } else {
                    input.value.clone()
                };

                let p = Paragraph::new(display_text)
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title(input_title)
                            .border_style(Style::default().fg(color))
                    )
                    .style(Style::default().fg(Color::Reset));
                
                frame.render_widget(p, chunks[i]);
            }
        }
    }
}
