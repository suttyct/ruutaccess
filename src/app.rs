use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    MainMenu,
    MissionBoard,
    SkillTree,
    Achievements,
    Infiltration,
}

#[derive(Debug)]
pub enum Event {
    Key(KeyEvent),
    Tick,
}

#[derive(Debug)]
pub struct App {
    pub screen: Screen,
    pub should_quit: bool,
    pub menu_selection: usize,
    pub infiltration_editor: Option<crate::engine::Editor>,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            should_quit: false,
            menu_selection: 0,
            infiltration_editor: None,
        }
    }

    pub fn update(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Tick => {}
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.screen {
            Screen::MainMenu => self.handle_main_menu_key(key),
            Screen::MissionBoard
            | Screen::SkillTree
            | Screen::Achievements
            | Screen::Infiltration => self.handle_stub_screen_key(key),
        }
    }

    fn handle_main_menu_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('1') => self.screen = Screen::MissionBoard,
            KeyCode::Char('2') => self.screen = Screen::SkillTree,
            KeyCode::Char('3') => self.screen = Screen::Achievements,
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Up => {
                self.menu_selection = self.menu_selection.saturating_sub(1);
            }
            KeyCode::Down => {
                self.menu_selection = (self.menu_selection + 1).min(3);
            }
            KeyCode::Enter => match self.menu_selection {
                0 => self.screen = Screen::MissionBoard,
                1 => self.screen = Screen::SkillTree,
                2 => self.screen = Screen::Achievements,
                _ => self.should_quit = true,
            },
            _ => {}
        }
    }

    fn handle_stub_screen_key(&mut self, key: KeyEvent) {
        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
            self.screen = Screen::MainMenu;
            self.menu_selection = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn starts_on_main_menu() {
        let app = App::new();
        assert_eq!(app.screen, Screen::MainMenu);
        assert!(!app.should_quit);
    }

    #[test]
    fn pressing_1_navigates_to_mission_board() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1')));
        assert_eq!(app.screen, Screen::MissionBoard);
    }

    #[test]
    fn pressing_2_navigates_to_skill_tree() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('2')));
        assert_eq!(app.screen, Screen::SkillTree);
    }

    #[test]
    fn pressing_3_navigates_to_achievements() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('3')));
        assert_eq!(app.screen, Screen::Achievements);
    }

    #[test]
    fn pressing_q_on_main_menu_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('q')));
        assert!(app.should_quit);
    }

    #[test]
    fn pressing_q_on_stub_screen_returns_to_main_menu() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('1'))); // go to mission board
        app.update(key(KeyCode::Char('q'))); // back
        assert_eq!(app.screen, Screen::MainMenu);
        assert!(!app.should_quit);
    }

    #[test]
    fn esc_on_stub_screen_returns_to_main_menu() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('2'))); // go to skill tree
        app.update(key(KeyCode::Esc));
        assert_eq!(app.screen, Screen::MainMenu);
    }

    #[test]
    fn down_arrow_increments_menu_selection() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        assert_eq!(app.menu_selection, 1);
        app.update(key(KeyCode::Down));
        assert_eq!(app.menu_selection, 2);
    }

    #[test]
    fn up_arrow_does_not_go_below_zero() {
        let mut app = App::new();
        app.update(key(KeyCode::Up));
        assert_eq!(app.menu_selection, 0);
    }

    #[test]
    fn enter_navigates_to_selected_menu_item() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down)); // selection = 2 → Achievements
        app.update(key(KeyCode::Enter));
        assert_eq!(app.screen, Screen::Achievements);
    }

    #[test]
    fn enter_on_disconnect_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down));
        app.update(key(KeyCode::Down)); // selection = 3 → Disconnect
        app.update(key(KeyCode::Enter));
        assert!(app.should_quit);
    }

    #[test]
    fn uppercase_q_on_main_menu_quits() {
        let mut app = App::new();
        app.update(key(KeyCode::Char('Q')));
        assert!(app.should_quit);
    }
}
