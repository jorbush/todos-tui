use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::app::{App, InputMode};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Min(1),
                Constraint::Length(if matches!(app.input_mode, InputMode::Editing) { 3 } else { 0 }),
                Constraint::Length(1),
            ]
            .as_ref(),
        )
        .split(f.area());

    let tasks: Vec<ListItem> = app
        .tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let prefix = if task.completed { "[x]" } else { "[ ]" };
            let style = if i == app.selected_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else if task.completed {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default().fg(Color::White)
            };

            let content = format!("{} {}", prefix, task.description);
            ListItem::new(Line::from(Span::styled(content, style)))
        })
        .collect();

    let tasks_list = List::new(tasks)
        .block(Block::default().borders(Borders::ALL).title(" Todos "))
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD));

    f.render_widget(tasks_list, chunks[0]);

    if matches!(app.input_mode, InputMode::Editing) {
        let input_text = Paragraph::new(app.input.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title(" New Task "));
        f.render_widget(input_text, chunks[1]);

        #[allow(deprecated)]
        f.set_cursor_position(ratatui::layout::Position {
            x: chunks[1].x + app.input.len() as u16 + 1,
            y: chunks[1].y + 1,
        });
    }

    let help_msg = match app.input_mode {
        InputMode::Normal => "q: quit | a: add task | j/k: down/up | space: toggle | d: delete",
        InputMode::Editing => "enter: save | esc: cancel",
    };
    let help_paragraph = Paragraph::new(help_msg).style(Style::default().fg(Color::Gray));
    f.render_widget(help_paragraph, chunks[2]);
}
