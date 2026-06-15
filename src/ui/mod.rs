pub mod theme;
pub mod screens;

use ratatui::{
    layout::{Constraint, Layout, Rect},
    Frame,
};
use crate::app::{App, Screen};

pub fn render(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::MainMenu => screens::main_menu::render(frame, app),
        Screen::MissionBoard => screens::mission_board::render(frame, app),
        Screen::SkillTree => screens::skill_tree::render(frame, app),
        Screen::Achievements => screens::achievements::render(frame, app),
        Screen::Infiltration => screens::infiltration::render(frame, app),
    }
}

/// Returns a centered sub-Rect of `r`, sized by percentage of the parent.
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Percentage((100 - percent_y) / 2),
        Constraint::Percentage(percent_y),
        Constraint::Percentage((100 - percent_y) / 2),
    ])
    .split(r);

    Layout::horizontal([
        Constraint::Percentage((100 - percent_x) / 2),
        Constraint::Percentage(percent_x),
        Constraint::Percentage((100 - percent_x) / 2),
    ])
    .split(vertical[1])[1]
}
