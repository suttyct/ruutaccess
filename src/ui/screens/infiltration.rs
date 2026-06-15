use ratatui::{
    layout::{Constraint, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, _app: &mut App) {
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

    // Info pane placeholder — real objective data wired in Task 5
    let info = Paragraph::new(vec![
        Line::from(Span::styled(
            "◈ OBJECTIVE",
            Style::default().fg(theme::SECONDARY),
        )),
        Line::from(Span::styled(
            "(mission system — Task 5)",
            Style::default().fg(theme::DIM),
        )),
    ])
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(info, cols[1]);

    // Editor pane placeholder — Real editor rendering implemented in Task 5
    let placeholder = Paragraph::new(Line::from(Span::styled(
        "No mission loaded",
        Style::default().fg(theme::DIM),
    )))
    .style(Style::default().bg(theme::BACKGROUND));
    frame.render_widget(placeholder, cols[0]);
}
