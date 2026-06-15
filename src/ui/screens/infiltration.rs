use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;
use crate::engine::widget::EditorWidget;
use crate::ui::theme;

pub fn render(frame: &mut Frame, app: &mut App) {
    let Some(runner) = &mut app.runner else { return; };
    let area = frame.area();

    // Background fill
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Extract values before stateful widget borrow to avoid borrow checker issues
    let objective_desc = runner.mission.objective.description.clone();
    let elapsed = runner.elapsed_display();
    let time_par = runner.mission.mission.time_par;
    let elapsed_secs = runner.elapsed_secs;
    let show_hint = runner.show_hint;
    let hints_used = runner.hints_used;
    let next_cost = runner.next_hint_cost();
    let hint_text = runner.current_hint().map(|h| h.to_string());

    // Outer: content + footer
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(1)])
        .split(area);

    // Horizontal: editor (60%) | right panel (40%)
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(outer[0]);

    // Render editor via StatefulWidget
    frame.render_stateful_widget(EditorWidget, cols[0], &mut runner.editor);

    // Right panel layout
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Length(4),
            Constraint::Fill(1),
        ])
        .split(cols[1]);

    // Objective
    let objective = Paragraph::new(objective_desc.as_str())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::SECONDARY))
                .title(Span::styled(
                    " OBJECTIVE ",
                    Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
                )),
        )
        .style(Style::default().fg(theme::TEXT).bg(theme::BACKGROUND))
        .wrap(Wrap { trim: false });
    frame.render_widget(objective, right[0]);

    // Timer
    let timer_color = if elapsed_secs > time_par as f64 {
        theme::DANGER
    } else {
        theme::PINK
    };
    let timer = Paragraph::new(Line::from(Span::styled(
        elapsed,
        Style::default().fg(timer_color).add_modifier(Modifier::BOLD),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::DIM))
            .title(Span::styled(
                " TIMER ",
                Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
            )),
    )
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(timer, right[1]);

    // Hints panel
    let hint_lines: Vec<Line> = if show_hint {
        if let Some(text) = hint_text {
            vec![
                Line::from(Span::styled(text, Style::default().fg(theme::TEXT))),
                Line::from(""),
                Line::from(Span::styled(
                    format!("Hints used: {}", hints_used),
                    Style::default().fg(theme::DIM),
                )),
            ]
        } else {
            vec![Line::from(Span::styled(
                "No more hints available.",
                Style::default().fg(theme::DIM),
            ))]
        }
    } else {
        vec![
            Line::from(Span::styled(
                "Press ? to reveal a hint.",
                Style::default().fg(theme::DIM),
            )),
            Line::from(""),
            Line::from(Span::styled(
                format!("Hints used: {}", hints_used),
                Style::default().fg(theme::DIM),
            )),
        ]
    };

    let hints_title = if let Some(cost) = next_cost {
        if cost > 0 {
            format!(" HINTS  [-{}xp] ", cost)
        } else {
            " HINTS ".to_string()
        }
    } else {
        " HINTS ".to_string()
    };
    let hints = Paragraph::new(hint_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::DIM))
                .title(Span::styled(
                    hints_title,
                    Style::default().fg(theme::TERTIARY).add_modifier(Modifier::BOLD),
                )),
        )
        .style(Style::default().bg(theme::BACKGROUND))
        .wrap(Wrap { trim: false });
    frame.render_widget(hints, right[2]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled("?", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": hint ]", Style::default().fg(theme::DIM)),
        Span::styled("  [ ", Style::default().fg(theme::DIM)),
        Span::styled(":wq", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": submit ]", Style::default().fg(theme::DIM)),
        Span::styled("  [ ", Style::default().fg(theme::DIM)),
        Span::styled(":q!", Style::default().fg(theme::DANGER).add_modifier(Modifier::BOLD)),
        Span::styled(": abort ]", Style::default().fg(theme::DIM)),
    ]))
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(footer, outer[1]);
}
