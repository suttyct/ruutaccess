use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::progression::ACHIEVEMENTS;
use crate::ui::theme;

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "◈ ACHIEVEMENTS",
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        )))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[0],
    );

    let earned_count = app.player.earned_achievements.len();
    let total = ACHIEVEMENTS.len();
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!("  {}/{} earned", earned_count, total),
            Style::default().fg(theme::DIM),
        )))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[1],
    );

    let earned = &app.player.earned_achievements;
    let mut lines: Vec<Line> = Vec::new();

    for ach in ACHIEVEMENTS.iter() {
        let is_earned = ach.is_earned(earned);
        let (icon, label_color, modifier) = if is_earned {
            ("★ ", theme::SUCCESS, Modifier::BOLD)
        } else {
            ("☆ ", theme::DIM, Modifier::empty())
        };
        let desc_color = if is_earned { theme::TEXT } else { theme::DIM };

        lines.push(Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(icon, Style::default().fg(label_color).add_modifier(modifier)),
            Span::styled(
                ach.label,
                Style::default().fg(label_color).add_modifier(modifier),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("       ", Style::default()),
            Span::styled(
                if is_earned { ach.description } else { ach.condition_hint },
                Style::default().fg(desc_color),
            ),
        ]));
        lines.push(Line::from(""));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .scroll((app.achievements_scroll as u16, 0))
            .style(Style::default().bg(theme::BACKGROUND)),
        chunks[3],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  [ ", Style::default().fg(theme::DIM)),
            Span::styled("j/k", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
            Span::styled(": scroll   ", Style::default().fg(theme::DIM)),
            Span::styled("q", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
            Span::styled(": back ]", Style::default().fg(theme::DIM)),
        ]))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[4],
    );
}
