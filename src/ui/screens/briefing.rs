use ratatui::{style::Style, widgets::Paragraph, Frame};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, _app: &mut App) {
    frame.render_widget(
        Paragraph::new("BRIEFING — implementing next")
            .style(Style::default().fg(theme::PRIMARY).bg(theme::BACKGROUND)),
        frame.area(),
    );
}
