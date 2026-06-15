use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Gauge, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, app: &mut App) {
    let Some(runner) = &app.runner else { return; };
    let area = frame.area();

    // Background
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Centre vertically: 3 chunks
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(8),
            Constraint::Fill(1),
        ])
        .split(area);

    // Centre horizontally within vert[1]
    let horiz = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(50),
            Constraint::Fill(1),
        ])
        .split(vert[1]);

    let centre = horiz[1];

    // Split centre into: header + spacer + label + spacer + gauge
    let inner = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(3),
        ])
        .split(centre);

    // Header
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "◈ RUUTACCESS",
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        inner[0],
    );

    // Status line
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "SEVERING CONNECTION...",
            Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        inner[2],
    );

    // Progress gauge
    let progress = (runner.exfil_progress * 100.0) as u16;
    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::PRIMARY)),
        )
        .gauge_style(Style::default().fg(theme::PRIMARY).bg(theme::BACKGROUND))
        .percent(progress.min(100));
    frame.render_widget(gauge, inner[4]);
}
