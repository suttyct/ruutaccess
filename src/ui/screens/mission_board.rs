use ratatui::Frame;
use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let _ = frame.area();
}
