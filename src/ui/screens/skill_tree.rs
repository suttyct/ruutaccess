use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::progression::SKILL_NODES;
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
            "◈ SKILL TREE",
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        )))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[0],
    );

    let unlocked_count = SKILL_NODES.iter().filter(|n| n.is_unlocked(&app.player.unlocked_skills)).count();
    let total_skills = SKILL_NODES.len();
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!("  {}/{} skills unlocked \u{2014} use vim motions in missions to unlock more.",
                unlocked_count, total_skills),
            Style::default().fg(theme::DIM),
        )))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[1],
    );

    let unlocked = &app.player.unlocked_skills;
    let mut lines: Vec<Line> = Vec::new();

    for node in SKILL_NODES.iter() {
        let is_unlocked = node.is_unlocked(unlocked);
        let is_available = node.is_available(unlocked);

        let (icon, label_color, desc_color, modifier) = if is_unlocked {
            ("◆ ", theme::SECONDARY, theme::TEXT, Modifier::BOLD)
        } else if is_available {
            ("◇ ", theme::TERTIARY, theme::TERTIARY, Modifier::empty())
        } else {
            ("· ", theme::DIM, theme::DIM, Modifier::empty())
        };

        lines.push(Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(icon, Style::default().fg(label_color).add_modifier(modifier)),
            Span::styled(
                format!("{:<22}", node.label),
                Style::default().fg(label_color).add_modifier(modifier),
            ),
            Span::styled(
                node.description,
                Style::default().fg(desc_color),
            ),
        ]));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .scroll((app.skill_tree_scroll as u16, 0))
            .style(Style::default().bg(theme::BACKGROUND)),
        chunks[3],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("  ◆ ", Style::default().fg(theme::SECONDARY)),
            Span::styled("unlocked   ", Style::default().fg(theme::DIM)),
            Span::styled("◇ ", Style::default().fg(theme::TERTIARY)),
            Span::styled("available   ", Style::default().fg(theme::DIM)),
            Span::styled("· ", Style::default().fg(theme::DIM)),
            Span::styled("locked    ", Style::default().fg(theme::DIM)),
            Span::styled("[ ", Style::default().fg(theme::DIM)),
            Span::styled("j/k", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
            Span::styled(": scroll   ", Style::default().fg(theme::DIM)),
            Span::styled("q", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
            Span::styled(": back ]", Style::default().fg(theme::DIM)),
        ]))
        .style(Style::default().bg(theme::BACKGROUND)),
        chunks[4],
    );
}
