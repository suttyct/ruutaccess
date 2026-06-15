use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, app: &mut App) {
    let Some(runner) = &app.runner else { return; };
    let mission = &runner.mission;
    let area = frame.area();

    // Background fill
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Vertical layout: header(1) + tier(1) + spacer(1) + content(Fill) + footer(1)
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

    // Header
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "◈ MISSION: ",
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            mission.mission.title.as_str(),
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        ),
    ]))
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(header, chunks[0]);

    // Tier bar
    let tier_line = format!(
        "  TIER: {}   XP: {}   PAR: {}s",
        mission.mission.tier.to_uppercase(),
        mission.mission.xp_reward,
        mission.mission.time_par,
    );
    let tier = Paragraph::new(tier_line)
        .style(Style::default().fg(theme::SECONDARY).bg(theme::BACKGROUND));
    frame.render_widget(tier, chunks[1]);

    // chunks[2] is the spacer — nothing rendered

    // Content area: split into transmission (60%) + objective (fill)
    let content_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(60),
            Constraint::Fill(1),
        ])
        .split(chunks[3]);

    // Transmission box — contact name in PINK, briefing text in TEXT
    let contact = mission.story.contact.as_str();
    let briefing_text = mission.story.briefing.trim();
    let transmission_body = Line::from(vec![
        Span::styled(
            format!("{}: ", contact),
            Style::default().fg(theme::PINK),
        ),
        Span::styled(briefing_text, Style::default().fg(theme::TEXT)),
    ]);
    let transmission = Paragraph::new(transmission_body)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::PRIMARY))
                .title(Span::styled(
                    " INCOMING TRANSMISSION ",
                    Style::default()
                        .fg(theme::SECONDARY)
                        .add_modifier(Modifier::BOLD),
                )),
        )
        .style(Style::default().bg(theme::BACKGROUND))
        .wrap(Wrap { trim: false });
    frame.render_widget(transmission, content_chunks[0]);

    // Objective box
    let objective = Paragraph::new(mission.objective.description.as_str())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme::SECONDARY))
                .title(Span::styled(
                    " OBJECTIVE ",
                    Style::default()
                        .fg(theme::PRIMARY)
                        .add_modifier(Modifier::BOLD),
                )),
        )
        .style(Style::default().fg(theme::TEXT).bg(theme::BACKGROUND))
        .wrap(Wrap { trim: false });
    frame.render_widget(objective, content_chunks[1]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled(
            "ENTER",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(": Begin Mission ]", Style::default().fg(theme::DIM)),
        Span::styled("  [ ", Style::default().fg(theme::DIM)),
        Span::styled(
            "q",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(": Abort ]", Style::default().fg(theme::DIM)),
    ]))
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(footer, chunks[4]);
}
