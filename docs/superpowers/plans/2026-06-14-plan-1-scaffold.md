# ruutaccess — Plan 1: Project Scaffold & Core Shell

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bootstrap a runnable Rust + Ratatui TUI application with a synthwave-themed main menu and navigation stubs for all top-level screens.

**Architecture:** The Elm Architecture (TEA) — a single `App` struct holds all state, an `Event` enum carries input, and `app.update()` produces the next state. Ratatui rerenders on every state change. All screens are pure functions `(frame, app) → ()`. No screen imports from any other screen.

**Tech Stack:** Rust (stable), ratatui 0.29, crossterm 0.28, anyhow 1, serde 1 + toml 0.8 (for later plans), dirs 6.

**Plans in this series:**
- **Plan 1 (this):** Scaffold, theme, TEA loop, main menu, screen stubs
- Plan 2: Vim engine (modal editor, motions, operators, registers, macros)
- Plan 3: Mission system (TOML loader, phase runner, screens)
- Plan 4: Progression (XP, ranks, skill tree, achievements, save/load)
- Plan 5: Built-in mission content (30 TOML files)

---

## File Map

```
ruutaccess/
├── Cargo.toml
├── .gitignore
└── src/
    ├── main.rs                    — terminal setup/teardown, run_app(), event loop
    ├── app.rs                     — App struct, Screen enum, Event enum, update()
    └── ui/
        ├── mod.rs                 — render() dispatcher + centered_rect() helper
        ├── theme.rs               — Color constants from synthwave palette
        └── screens/
            ├── mod.rs             — re-exports
            ├── main_menu.rs       — fully styled main menu
            ├── mission_board.rs   — stub
            ├── skill_tree.rs      — stub
            └── achievements.rs    — stub
```

---

## Task 1: Init Cargo Project

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`

- [ ] **Step 1: Scaffold the project**

```bash
cd /Users/craigsutton/Development/ruutaccess
cargo init --name ruutaccess
```

Expected: `src/main.rs` created with hello-world stub.

- [ ] **Step 2: Replace Cargo.toml with project dependencies**

Replace the entire contents of `Cargo.toml`:

```toml
[package]
name = "ruutaccess"
version = "0.1.0"
edition = "2021"
description = "A hacker-themed VIM training game"
license = "MIT"

[[bin]]
name = "ruutaccess"
path = "src/main.rs"

[dependencies]
ratatui = "0.29"
crossterm = { version = "0.28", features = ["event-stream"] }
anyhow = "1"
serde = { version = "1", features = ["derive"] }
toml = "0.8"
dirs = "6"

[dev-dependencies]
```

- [ ] **Step 3: Create .gitignore**

```
/target
.env
*.toml.bak
.superpowers/
```

- [ ] **Step 4: Verify it compiles**

```bash
cargo build
```

Expected: Compiles successfully (hello-world stub).

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock .gitignore
git commit -m "chore: init cargo project with dependencies"
```

---

## Task 2: Theme Module

**Files:**
- Create: `src/ui/mod.rs`
- Create: `src/ui/theme.rs`

- [ ] **Step 1: Write a test that imports theme constants**

Create `src/ui/theme.rs`:

```rust
use ratatui::style::Color;

pub const BACKGROUND: Color = Color::Rgb(13, 0, 21);
pub const PRIMARY: Color = Color::Rgb(255, 0, 255);
pub const SECONDARY: Color = Color::Rgb(0, 255, 255);
pub const TERTIARY: Color = Color::Rgb(189, 147, 249);
pub const TEXT: Color = Color::Rgb(248, 248, 242);
pub const PINK: Color = Color::Rgb(255, 121, 198);
pub const SUCCESS: Color = Color::Rgb(80, 250, 123);
pub const DANGER: Color = Color::Rgb(255, 85, 85);
pub const DIM: Color = Color::Rgb(68, 71, 90);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_is_dark() {
        if let Color::Rgb(r, g, b) = BACKGROUND {
            assert!(r < 50 && g < 50 && b < 50, "background must be very dark");
        } else {
            panic!("BACKGROUND must be Color::Rgb");
        }
    }

    #[test]
    fn primary_is_magenta() {
        assert_eq!(PRIMARY, Color::Rgb(255, 0, 255));
    }
}
```

- [ ] **Step 2: Create `src/ui/mod.rs` (placeholder for now)**

```rust
pub mod theme;
pub mod screens;
```

- [ ] **Step 3: Create `src/ui/screens/mod.rs`**

```rust
pub mod main_menu;
pub mod mission_board;
pub mod skill_tree;
pub mod achievements;
```

- [ ] **Step 4: Create four stub screen files**

`src/ui/screens/main_menu.rs`:
```rust
use ratatui::Frame;
use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let _ = frame.area();
    // implemented in Task 6
}
```

`src/ui/screens/mission_board.rs`:
```rust
use ratatui::Frame;
use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let _ = frame.area();
}
```

`src/ui/screens/skill_tree.rs`:
```rust
use ratatui::Frame;
use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let _ = frame.area();
}
```

`src/ui/screens/achievements.rs`:
```rust
use ratatui::Frame;
use crate::app::App;

pub fn render(frame: &mut Frame, _app: &App) {
    let _ = frame.area();
}
```

- [ ] **Step 5: Run theme tests**

```bash
cargo test ui::theme
```

Expected: 2 tests pass.

- [ ] **Step 6: Commit**

```bash
git add src/ui/
git commit -m "feat: add synthwave theme constants and ui module scaffold"
```

---

## Task 3: App State and Event Types

**Files:**
- Create: `src/app.rs`
- Modify: `src/main.rs` — add `mod app;`

- [ ] **Step 1: Write failing tests for App state transitions**

Create `src/app.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    MainMenu,
    MissionBoard,
    SkillTree,
    Achievements,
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
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            should_quit: false,
            menu_selection: 0,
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
            | Screen::Achievements => self.handle_stub_screen_key(key),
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
            KeyCode::Enter => {
                self.screen = match self.menu_selection {
                    0 => Screen::MissionBoard,
                    1 => Screen::SkillTree,
                    2 => Screen::Achievements,
                    _ => Screen::MainMenu,
                };
            }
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
}
```

- [ ] **Step 2: Add `mod app;` and `mod ui;` to main.rs**

Replace `src/main.rs` with:

```rust
mod app;
mod ui;

fn main() {
    println!("ruutaccess");
}
```

- [ ] **Step 3: Run tests to verify they all pass**

```bash
cargo test app::tests
```

Expected: 10 tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/app.rs src/main.rs
git commit -m "feat: app state, event types, and navigation tests"
```

---

## Task 4: Terminal Lifecycle (main.rs)

**Files:**
- Modify: `src/main.rs` — replace stub with full terminal setup/teardown and event loop

- [ ] **Step 1: Replace main.rs with the full terminal lifecycle**

```rust
mod app;
mod ui;

use std::{io, time::{Duration, Instant}};
use anyhow::Result;
use crossterm::{
    event::{self, Event as CrosstermEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use app::{App, Event};

fn main() -> Result<()> {
    let mut terminal = setup_terminal()?;
    let result = run_app(&mut terminal);
    restore_terminal(&mut terminal)?;
    result
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    Ok(Terminal::new(backend)?)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let tick_rate = Duration::from_millis(50);
    let mut last_tick = Instant::now();
    let mut app = App::new();

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            if let CrosstermEvent::Key(key) = event::read()? {
                app.update(Event::Key(key));
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.update(Event::Tick);
            last_tick = Instant::now();
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}
```

- [ ] **Step 2: Add the render dispatcher to `src/ui/mod.rs`**

```rust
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
```

- [ ] **Step 3: Verify it compiles**

```bash
cargo build
```

Expected: Compiles with no errors. (The app will run but show a blank screen — that's fixed in Task 5.)

- [ ] **Step 4: Commit**

```bash
git add src/main.rs src/ui/mod.rs
git commit -m "feat: terminal setup/teardown and TEA event loop"
```

---

## Task 5: Stub Screens with Background Fill

**Files:**
- Modify: `src/ui/screens/mission_board.rs`
- Modify: `src/ui/screens/skill_tree.rs`
- Modify: `src/ui/screens/achievements.rs`

These are the "back to main menu with q" stub screens. Each shows a title and a "press q to return" message so the navigation is testable visually.

- [ ] **Step 1: Update mission_board.rs**

```rust
use ratatui::{
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    let chunks = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "MISSION BOARD",
            Style::default()
                .fg(theme::PRIMARY)
                .add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "[ coming in Plan 3 ]  press q to return",
            Style::default().fg(theme::DIM),
        )]))
        .alignment(Alignment::Center),
        chunks[2],
    );
}
```

- [ ] **Step 2: Update skill_tree.rs**

```rust
use ratatui::{
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    let chunks = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "SKILL TREE",
            Style::default()
                .fg(theme::SECONDARY)
                .add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "[ coming in Plan 4 ]  press q to return",
            Style::default().fg(theme::DIM),
        )]))
        .alignment(Alignment::Center),
        chunks[2],
    );
}
```

- [ ] **Step 3: Update achievements.rs**

```rust
use ratatui::{
    layout::{Alignment, Constraint, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

pub fn render(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    frame.render_widget(
        Block::default().style(Style::default().bg(theme::BACKGROUND)),
        area,
    );

    let chunks = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .split(area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "ACHIEVEMENTS",
            Style::default()
                .fg(theme::PINK)
                .add_modifier(Modifier::BOLD),
        )]))
        .alignment(Alignment::Center),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![Span::styled(
            "[ coming in Plan 4 ]  press q to return",
            Style::default().fg(theme::DIM),
        )]))
        .alignment(Alignment::Center),
        chunks[2],
    );
}
```

- [ ] **Step 4: Build and verify**

```bash
cargo build
```

Expected: Compiles cleanly.

- [ ] **Step 5: Smoke test — run the app and navigate**

```bash
cargo run
```

Expected: Black screen (main menu not yet rendered). Press `1`, `2`, `3` — each should show a stub screen with its title. Press `q` to return to main menu, `q` again to quit.

- [ ] **Step 6: Commit**

```bash
git add src/ui/screens/
git commit -m "feat: stub screens for mission board, skill tree, achievements"
```

---

## Task 6: Main Menu Screen

**Files:**
- Modify: `src/ui/screens/main_menu.rs`

The main menu renders:
1. Synthwave background
2. `R U U T A C C E S S` title centred with PRIMARY glow
3. Subtitle tagline in SECONDARY
4. Stats bar: RANK / XP / MISSIONS (hardcoded placeholders for now — wired up in Plan 4)
5. Menu items list; the currently selected item is highlighted in SECONDARY

- [ ] **Step 1: Implement the main menu renderer**

```rust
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
    ("[q]", "DISCONNECT"),
];

pub fn render(frame: &mut Frame, app: &App) {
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
    let stats_line = Line::from(vec![
        Span::styled("RANK ", Style::default().fg(theme::SECONDARY)),
        Span::styled("SCRIPT KIDDIE", Style::default().fg(theme::TEXT)),
        Span::raw("   "),
        Span::styled("XP ", Style::default().fg(theme::SECONDARY)),
        Span::styled("0", Style::default().fg(theme::PINK)),
        Span::raw("   "),
        Span::styled("MISSIONS ", Style::default().fg(theme::SECONDARY)),
        Span::styled("0 / 30", Style::default().fg(theme::TEXT)),
    ]);
    frame.render_widget(
        Paragraph::new(stats_line).alignment(Alignment::Center),
        chunks[4],
    );

    // Menu label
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
```

- [ ] **Step 2: Run the app and verify the main menu**

```bash
cargo run
```

Expected:
- Deep purple-black background
- `R U U T A C C E S S` in bright magenta, centred
- Cyan tagline below
- Stats bar showing hardcoded placeholder values
- Four menu items, first one highlighted with `▶` and brighter text
- Arrow keys cycle the highlight
- `1`/`2`/`3`/`q` navigate as before

- [ ] **Step 3: Commit**

```bash
git add src/ui/screens/main_menu.rs
git commit -m "feat: synthwave main menu with selection highlight"
```

---

## Task 7: All Tests Green + Final Smoke Test

- [ ] **Step 1: Run the full test suite**

```bash
cargo test
```

Expected: All tests pass. Output should show:
- `app::tests::starts_on_main_menu` ✓
- `app::tests::pressing_1_navigates_to_mission_board` ✓
- `app::tests::pressing_2_navigates_to_skill_tree` ✓
- `app::tests::pressing_3_navigates_to_achievements` ✓
- `app::tests::pressing_q_on_main_menu_quits` ✓
- `app::tests::pressing_q_on_stub_screen_returns_to_main_menu` ✓
- `app::tests::esc_on_stub_screen_returns_to_main_menu` ✓
- `app::tests::down_arrow_increments_menu_selection` ✓
- `app::tests::up_arrow_does_not_go_below_zero` ✓
- `app::tests::enter_navigates_to_selected_menu_item` ✓
- `ui::theme::tests::background_is_dark` ✓
- `ui::theme::tests::primary_is_magenta` ✓

- [ ] **Step 2: Full navigation smoke test**

```bash
cargo run
```

Manually verify:
- Main menu renders with synthwave styling
- `↑` / `↓` moves the selection highlight
- `Enter` on item 0 → Mission Board stub → `q` → back to main menu
- `1` → Mission Board, `2` → Skill Tree, `3` → Achievements
- `Esc` on any stub screen returns to main menu
- `q` on main menu quits cleanly (terminal is fully restored — cursor visible, raw mode off)

- [ ] **Step 3: Final commit**

```bash
git add -A
git commit -m "feat: Plan 1 complete — scaffold, theme, TEA loop, main menu"
```

---

## What's Next

**Plan 2: Vim Engine** — the modal editor component. Covers:
- `Editor` struct with buffer and cursor
- Normal, Insert, Visual, Command modes
- All motions (`hjkl`, `wbe`, `fFtT`, `0$`, `ggG`)
- Operators (`dcy`, text objects `ci"`, `ca{`, `di(`)
- Registers and macros
- Win condition validator
- Comprehensive unit tests for all motion/operator combinations

Plan 2 produces a standalone `EditorWidget` that can be embedded into the infiltration screen in Plan 3.
