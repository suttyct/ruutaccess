use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph, Wrap},
    Frame,
};
use crate::app::App;
use crate::progression::ACHIEVEMENTS;
use crate::ui::theme;

pub fn render(frame: &mut Frame, app: &mut App) {
    let Some(runner) = &app.runner else { return; };
    let area = frame.area();

    // Background
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Outer: header(3) + content(Fill) + footer(1)
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area);

    // Header block
    let mission_title = &runner.mission.mission.title;
    let status_label = if runner.succeeded { "MISSION COMPLETE" } else { "MISSION FAILED" };
    let status_color = if runner.succeeded { theme::SUCCESS } else { theme::DANGER };
    let header = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("◈ {}", mission_title),
            Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            status_label,
            Style::default().fg(status_color).add_modifier(Modifier::BOLD),
        )),
    ])
    .alignment(Alignment::Center)
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(header, outer[0]);

    // Content: 3 stat cards side by side + optional achievements + contact message below
    let ach_height = if app.last_earned_achievements.is_empty() {
        0
    } else {
        (app.last_earned_achievements.len() as u16 + 2).min(8)
    };
    let content = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),          // stat cards row
            Constraint::Length(1),          // spacer
            Constraint::Length(ach_height), // achievements (0 when empty)
            Constraint::Fill(1),            // contact message
        ])
        .split(outer[1]);

    // Stat cards: Time | XP | Hints — three equal columns
    let cards = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33),
        ])
        .split(content[0]);

    // Time card
    let elapsed = runner.elapsed_display();
    let par = runner.mission.mission.time_par;
    let time_color = if runner.elapsed_secs <= par as f64 { theme::SUCCESS } else { theme::DANGER };
    let speed_bonus = if runner.elapsed_secs <= par as f64 { " (+20% speed)" } else { "" };
    let time_card = Paragraph::new(vec![
        Line::from(Span::styled(
            elapsed,
            Style::default().fg(time_color).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("par: {}s{}", par, speed_bonus),
            Style::default().fg(theme::DIM),
        )),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::DIM))
            .title(Span::styled(
                " TIME ",
                Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
            )),
    )
    .style(Style::default().bg(theme::BACKGROUND))
    .alignment(Alignment::Center);
    frame.render_widget(time_card, cards[0]);

    // XP card
    let ghost_bonus = if runner.hints_used == 0 { " (+10% ghost)" } else { "" };
    let hint_penalty = runner.hints_used * 50;
    let xp_card = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("{} XP", runner.xp_earned),
            Style::default().fg(theme::SUCCESS).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("base: {}{}  -{}", runner.xp_base, ghost_bonus, hint_penalty),
            Style::default().fg(theme::DIM),
        )),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::DIM))
            .title(Span::styled(
                " XP EARNED ",
                Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
            )),
    )
    .style(Style::default().bg(theme::BACKGROUND))
    .alignment(Alignment::Center);
    frame.render_widget(xp_card, cards[1]);

    // Hints card
    let ghost_label = if runner.hints_used == 0 { "GHOST RUN!" } else { "" };
    let ghost_color = if runner.hints_used == 0 { theme::SUCCESS } else { theme::TEXT };
    let hints_card = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("{} used", runner.hints_used),
            Style::default().fg(if runner.hints_used == 0 { theme::SUCCESS } else { theme::DANGER }).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            ghost_label,
            Style::default().fg(ghost_color),
        )),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::DIM))
            .title(Span::styled(
                " HINTS ",
                Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
            )),
    )
    .style(Style::default().bg(theme::BACKGROUND))
    .alignment(Alignment::Center);
    frame.render_widget(hints_card, cards[2]);

    // Achievements unlocked section (only when non-empty)
    if !app.last_earned_achievements.is_empty() {
        let ach_lines: Vec<Line> = app.last_earned_achievements.iter()
            .filter_map(|id| ACHIEVEMENTS.iter().find(|a| a.id == id))
            .map(|a| {
                Line::from(vec![
                    Span::styled("  \u{2605} ", Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("{} \u{2014} {}", a.label, a.description),
                        Style::default().fg(theme::SECONDARY),
                    ),
                ])
            })
            .collect();

        let ach_block = Block::default()
            .title(Span::styled(
                " ACHIEVEMENTS UNLOCKED ",
                Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::PRIMARY))
            .style(Style::default().bg(theme::BACKGROUND));

        frame.render_widget(
            Paragraph::new(ach_lines)
                .block(ach_block)
                .style(Style::default().bg(theme::BACKGROUND)),
            content[2],
        );
    }

    // Contact message area
    let msg = if runner.succeeded {
        runner.mission.story.success_msg.as_str()
    } else {
        runner.mission.story.fail_msg.as_str()
    };
    let contact = &runner.mission.story.contact;
    let contact_msg = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(format!("{}: ", contact), Style::default().fg(theme::PINK).add_modifier(Modifier::BOLD)),
            Span::styled(msg, Style::default().fg(theme::TEXT)),
        ]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::PRIMARY))
            .title(Span::styled(
                " TRANSMISSION ",
                Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD),
            )),
    )
    .style(Style::default().bg(theme::BACKGROUND))
    .wrap(Wrap { trim: false });
    frame.render_widget(contact_msg, content[3]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled("ENTER", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": Next Mission ]", Style::default().fg(theme::DIM)),
        Span::styled("  [ ", Style::default().fg(theme::DIM)),
        Span::styled("q", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": Mission Board ]", Style::default().fg(theme::DIM)),
    ]))
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(footer, outer[2]);
}
