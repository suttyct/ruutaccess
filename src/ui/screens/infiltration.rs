use ratatui::{
    layout::{Constraint, Layout},
    style::Style,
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

    // Split: editor 60% | info 40%
    let cols = Layout::horizontal([
        Constraint::Percentage(60),
        Constraint::Percentage(40),
    ])
    .split(area);

    // Info pane placeholder (mission system connects this in Plan 3)
    let info = Paragraph::new(vec![
        Line::from(Span::styled(
            "◈ OBJECTIVE",
            Style::default().fg(theme::SECONDARY),
        )),
        Line::from(Span::styled(
            "(mission system — Plan 3)",
            Style::default().fg(theme::DIM),
        )),
    ])
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(info, cols[1]);

    // Editor pane — only rendered if an editor is active
    // Note: render_stateful_widget requires &mut state, but App holds Option<Editor>
    // We render a placeholder here; Plan 3 will pass mutable editor reference properly
    if app.infiltration_editor.is_none() {
        let placeholder = Paragraph::new(Line::from(Span::styled(
            "No mission loaded",
            Style::default().fg(theme::DIM),
        )))
        .style(Style::default().bg(theme::BACKGROUND));
        frame.render_widget(placeholder, cols[0]);
    }
    // When editor IS present, Plan 3's mission runner calls frame.render_stateful_widget
    // directly since it holds &mut Editor. Stub is sufficient for Task 12.
}
