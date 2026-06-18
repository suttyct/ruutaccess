use ratatui::{
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

const MENU_ITEMS: &[(&str, &str)] = &[
    ("[1]", "MISSION BOARD"),
    ("[2]", "SKILL TREE"),
    ("[3]", "ACHIEVEMENTS"),
    ("[4]", "DARKNET IRC"),
    ("[q]", "DISCONNECT"),
];

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    // Fill background
    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    // Outer vertical layout
    let chunks = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(2), // title
        Constraint::Length(1), // tagline
        Constraint::Length(1), // spacer
        Constraint::Length(1), // stats bar
        Constraint::Length(1), // spacer
        Constraint::Length(MENU_ITEMS.len() as u16 + 1), // menu label + items
        Constraint::Fill(1),
    ])
    .split(area);

    // Title: spaced letters for visual weight
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "R U U T A C C E S S",
            Style::default()
                .fg(theme::PRIMARY)
                .add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        chunks[1],
    );

    // Tagline
    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "VIM TRAINING SYSTEM  //  UNAUTHORIZED ACCESS GRANTED",
            Style::default().fg(theme::SECONDARY),
        )]))
        .alignment(Alignment::Center),
        chunks[2],
    );

    // Stats bar
    let rank = app.player.rank();
    let xp = app.player.xp;
    let progress_text = match app.player.xp_to_next_rank() {
        Some(needed) => format!("({} to next rank)", needed),
        None => "(MAX RANK)".to_string(),
    };
    let missions_done = app.player.completed_missions.len();
    let stats_line = Line::from(vec![
        Span::styled("RANK ", Style::default().fg(theme::SECONDARY)),
        Span::styled(rank.display_name(), Style::default().fg(theme::TEXT)),
        Span::raw("   "),
        Span::styled("XP ", Style::default().fg(theme::SECONDARY)),
        Span::styled(format!("{}", xp), Style::default().fg(theme::PINK)),
        Span::raw("  "),
        Span::styled(progress_text, Style::default().fg(theme::DIM)),
        Span::raw("   "),
        Span::styled("MISSIONS ", Style::default().fg(theme::SECONDARY)),
        Span::styled(format!("{} / 30", missions_done), Style::default().fg(theme::TEXT)),
    ]);
    frame.render_widget(
        Paragraph::new(stats_line).alignment(Alignment::Center),
        chunks[4],
    );

    // Menu label + items
    let menu_area = chunks[6];
    let menu_rows = Layout::vertical(
        std::iter::once(Constraint::Length(1))
            .chain(MENU_ITEMS.iter().map(|_| Constraint::Length(1)))
            .collect::<Vec<_>>(),
    )
    .split(menu_area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "// SELECT OPTION",
            Style::default().fg(theme::PRIMARY),
        )]))
        .alignment(Alignment::Center),
        menu_rows[0],
    );

    for (i, (key, label)) in MENU_ITEMS.iter().enumerate() {
        let is_selected = app.menu_selection == i;
        let prefix = if is_selected { "▶ " } else { "   " };
        let key_style = if is_selected {
            Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme::DIM)
        };
        let label_style = if is_selected {
            Style::default().fg(theme::TEXT).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme::DIM)
        };

        let line = Line::from(vec![
            Span::raw(prefix),
            Span::styled(*key, key_style),
            Span::raw("  "),
            Span::styled(*label, label_style),
        ]);
        frame.render_widget(
            Paragraph::new(line).alignment(Alignment::Center),
            menu_rows[i + 1],
        );
    }
}
