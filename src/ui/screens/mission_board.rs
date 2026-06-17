use ratatui::{
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

fn tier_display(tier: &str) -> &'static str {
    match tier {
        "script_kiddie" => "SCRIPT KIDDIE",
        "rookie"        => "ROOKIE",
        "black_hat"     => "BLACK HAT",
        "grey_hat"      => "GREY HAT",
        "white_hat"     => "WHITE HAT",
        "elite"         => "ELITE",
        _               => "UNKNOWN",
    }
}

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    // Background
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Layout: header(1) + subheader(1) + spacer(1) + list(Fill) + footer(1)
    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);

    // Header
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "◈ MISSION BOARD",
            Style::default()
                .fg(theme::PRIMARY)
                .add_modifier(Modifier::BOLD),
        )])),
        chunks[0],
    );

    // Subheader
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "  Select a mission. ENTER to begin, q to return.",
            Style::default().fg(theme::DIM),
        )])),
        chunks[1],
    );

    // Spacer (chunks[2]) — empty, background fills it

    // Mission list
    let list_area = chunks[3];
    let list_height = list_area.height as usize;
    let selected = app.menu_selection;

    if app.mission_list.is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(vec![Span::styled(
                "  No missions loaded.",
                Style::default().fg(theme::DIM),
            )])),
            list_area,
        );
    } else {
        let completed = &app.player.completed_missions;
        let mut lines: Vec<Line> = Vec::new();
        let mut row_starts: Vec<usize> = Vec::new();
        let mut last_tier = "";

        for (i, mission) in app.mission_list.iter().enumerate() {
            let meta = &mission.mission;

            // Tier section header when tier changes
            if meta.tier.as_str() != last_tier {
                last_tier = meta.tier.as_str();
                if !lines.is_empty() {
                    lines.push(Line::from(""));
                }
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("  \u{2500}\u{2500} {} \u{2500}\u{2500}", tier_display(last_tier)),
                        Style::default().fg(theme::PRIMARY).add_modifier(Modifier::BOLD),
                    ),
                ]));
                lines.push(Line::from(""));
            }

            row_starts.push(lines.len());

            let is_selected = i == selected;
            let is_done = completed.iter().any(|c| c == &meta.id);

            let prefix = if is_selected { "  \u{25b8} " } else { "    " };
            let fg = if is_selected { theme::PRIMARY } else { theme::TEXT };
            let title_style = if is_selected {
                Style::default().fg(fg).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };

            let done_span = if is_done {
                Span::styled(" \u{2713}", Style::default().fg(theme::SUCCESS).add_modifier(Modifier::BOLD))
            } else {
                Span::raw("  ")
            };

            let tier_label = format!("[{}]  ", meta.tier);
            let xp_label = format!("  {} XP", meta.xp_reward);
            let par_label = format!("  {}s par", meta.time_par);

            let title_line = Line::from(vec![
                Span::styled(prefix, title_style),
                done_span,
                Span::styled(" ", Style::default()),
                Span::styled(tier_label, Style::default().fg(theme::SECONDARY)),
                Span::styled(meta.title.clone(), title_style),
                Span::styled(xp_label, Style::default().fg(theme::TERTIARY)),
                Span::styled(par_label, Style::default().fg(theme::DIM)),
            ]);

            let id_line = Line::from(vec![Span::styled(
                format!("      {}", meta.id),
                Style::default().fg(theme::TERTIARY),
            )]);

            lines.push(title_line);
            lines.push(id_line);
            lines.push(Line::from(""));
        }

        let selected_start = row_starts.get(selected).copied().unwrap_or(0);
        let scroll_offset = if selected_start + 3 > list_height {
            selected_start + 3 - list_height
        } else {
            0
        };

        frame.render_widget(
            Paragraph::new(lines).scroll((scroll_offset as u16, 0)),
            list_area,
        );
    }

    // Footer: DIM brackets, SECONDARY+BOLD keys
    let footer_line = Line::from(vec![
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled(
            "j/k",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(": navigate ", Style::default().fg(theme::DIM)),
        Span::styled("]", Style::default().fg(theme::DIM)),
        Span::styled("  ", Style::default()),
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled(
            "ENTER",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(": begin ", Style::default().fg(theme::DIM)),
        Span::styled("]", Style::default().fg(theme::DIM)),
        Span::styled("  ", Style::default()),
        Span::styled("[ ", Style::default().fg(theme::DIM)),
        Span::styled(
            "q",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(": back ", Style::default().fg(theme::DIM)),
        Span::styled("]", Style::default().fg(theme::DIM)),
    ]);

    frame.render_widget(Paragraph::new(footer_line), chunks[4]);
}
