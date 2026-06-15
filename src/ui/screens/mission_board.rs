use ratatui::{
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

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
        // Build all lines for the mission list
        let mut lines: Vec<Line> = Vec::new();

        for (i, mission) in app.mission_list.iter().enumerate() {
            let is_selected = i == selected;
            let meta = &mission.mission;

            let prefix = if is_selected { "  ▸ " } else { "    " };
            let fg = if is_selected { theme::PRIMARY } else { theme::TEXT };
            let title_style = if is_selected {
                Style::default().fg(fg).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg)
            };

            // Title row: prefix + [TIER] + title + N XP + Ns par
            let tier_label = format!("[{}]  ", meta.tier);
            let xp_label = format!("  {} XP", meta.xp_reward);
            let par_label = format!("  {}s par", meta.time_par);

            let title_line = Line::from(vec![
                Span::styled(prefix, title_style),
                Span::styled(tier_label, Style::default().fg(theme::SECONDARY)),
                Span::styled(meta.title.clone(), title_style),
                Span::styled(xp_label, Style::default().fg(theme::TERTIARY)),
                Span::styled(par_label, Style::default().fg(theme::DIM)),
            ]);

            // ID row
            let id_line = Line::from(vec![Span::styled(
                format!("      {}", meta.id),
                Style::default().fg(theme::TERTIARY),
            )]);

            // Blank row
            let blank_line = Line::from("");

            lines.push(title_line);
            lines.push(id_line);
            lines.push(blank_line);
        }

        // Compute scroll offset so selected mission stays in view
        // Selected mission occupies rows: selected*3, selected*3+1, selected*3+2
        // We want selected*3+3 (end of selected entry) to be visible
        let scroll_offset = if selected * 3 + 3 > list_height {
            selected * 3 + 3 - list_height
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
