pub mod modes;
pub mod motions;
pub mod operators;
pub mod registers;
pub mod validator;
pub mod widget;

pub use modes::Mode;

use crossterm::event::KeyEvent;
use std::collections::HashMap;
use std::collections::VecDeque;

/// Contents + whether the yank is linewise.
pub(crate) type RegEntry = (Vec<String>, bool);

#[derive(Debug, PartialEq)]
pub enum EngineEvent {
    None,
    WriteQuit,
    Quit,
}

#[derive(Clone)]
pub(crate) struct Snapshot {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor: (usize, usize),
}

pub struct Editor {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor: (usize, usize), // (row, col), char-indexed
    pub(crate) mode: Mode,
    pub(crate) yank_buf: Vec<String>,
    pub(crate) yank_linewise: bool,
    pub(crate) named_regs: HashMap<char, RegEntry>,
    pub(crate) undo_stack: VecDeque<Snapshot>,
    pub(crate) redo_stack: VecDeque<Snapshot>,
    pub(crate) pending_op: Option<char>,
    pub(crate) count_buf: String,
    pub(crate) find_state: Option<(char, bool, bool)>,
    pub(crate) cmd_buf: String,
    pub(crate) visual_anchor: Option<(usize, usize)>,
    pub(crate) visual_line: bool,
    pub(crate) status: String,
    pub(crate) pending_find_op: Option<(bool, bool)>,
    pub(crate) pending_text_obj: Option<char>,
}

impl Editor {
    pub fn new(content: &str) -> Self {
        let lines: Vec<String> = content.split('\n').map(|s| s.to_string()).collect();
        let lines = if lines.is_empty() {
            vec![String::new()]
        } else {
            lines
        };

        Self {
            lines,
            cursor: (0, 0),
            mode: Mode::Normal,
            yank_buf: Vec::new(),
            yank_linewise: false,
            named_regs: HashMap::new(),
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            pending_op: None,
            count_buf: String::new(),
            find_state: None,
            cmd_buf: String::new(),
            visual_anchor: None,
            visual_line: false,
            status: String::new(),
            pending_find_op: None,
            pending_text_obj: None,
        }
    }

    pub fn handle_key(&mut self, _key: KeyEvent) -> EngineEvent {
        EngineEvent::None
    }

    // --- Public read-only API ---

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }

    pub fn mode(&self) -> &Mode {
        &self.mode
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn cmd_buf(&self) -> &str {
        &self.cmd_buf
    }

    /// Returns (start, end) with start <= end (both inclusive endpoints).
    pub fn visual_range(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.visual_anchor?;
        let cursor = self.cursor;
        if anchor <= cursor {
            Some((anchor, cursor))
        } else {
            Some((cursor, anchor))
        }
    }

    pub fn buffer_content(&self) -> String {
        self.lines.join("\n")
    }

    // --- Internal pub(crate) helpers ---

    pub(crate) fn line_char_len(&self, row: usize) -> usize {
        self.lines.get(row).map(|l| l.chars().count()).unwrap_or(0)
    }

    pub(crate) fn clamp_col(&mut self) {
        if self.lines.is_empty() {
            return;
        }
        let row = self.cursor.0.min(self.lines.len().saturating_sub(1));
        self.cursor.0 = row;
        let len = self.line_char_len(row);
        let max = match self.mode {
            Mode::Insert => len,
            _ => len.saturating_sub(1),
        };
        self.cursor.1 = self.cursor.1.min(max);
    }

    pub(crate) fn push_undo(&mut self) {
        self.undo_stack.push_back(Snapshot {
            lines: self.lines.clone(),
            cursor: self.cursor,
        });
        self.redo_stack.clear();
        if self.undo_stack.len() > 200 {
            self.undo_stack.pop_front();
        }
    }

    pub(crate) fn get_count(&mut self) -> usize {
        let n: usize = self.count_buf.parse().unwrap_or(1).max(1);
        self.count_buf.clear();
        n
    }

    pub(crate) fn char_at(&self, row: usize, col: usize) -> Option<char> {
        self.lines.get(row)?.chars().nth(col)
    }

    pub(crate) fn insert_char(&mut self, ch: char) {
        let (row, col) = self.cursor;
        if let Some(line) = self.lines.get_mut(row) {
            // Convert char index to byte index
            let byte_idx = line.char_indices().nth(col).map(|(i, _)| i).unwrap_or(line.len());
            line.insert(byte_idx, ch);
        }
        self.cursor.1 += 1;
    }

    pub(crate) fn backspace(&mut self) {
        let (row, col) = self.cursor;
        if col == 0 {
            if row == 0 {
                // Nothing to do
                return;
            }
            // Join with previous line
            let current_line = self.lines.remove(row);
            let prev_line = &mut self.lines[row - 1];
            let join_col = prev_line.chars().count();
            prev_line.push_str(&current_line);
            self.cursor = (row - 1, join_col);
        } else {
            if let Some(line) = self.lines.get_mut(row) {
                // Find byte index of the char at col-1
                let byte_idx = line
                    .char_indices()
                    .nth(col - 1)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                line.remove(byte_idx);
            }
            self.cursor.1 -= 1;
        }
    }

    pub(crate) fn insert_newline(&mut self) {
        let (row, col) = self.cursor;
        let rest = if let Some(line) = self.lines.get_mut(row) {
            let byte_idx = line.char_indices().nth(col).map(|(i, _)| i).unwrap_or(line.len());
            line.split_off(byte_idx)
        } else {
            String::new()
        };
        self.lines.insert(row + 1, rest);
        self.cursor = (row + 1, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyModifiers};

    #[test]
    fn new_with_content() {
        let ed = Editor::new("hello\nworld");
        assert_eq!(ed.lines(), &["hello", "world"]);
        assert_eq!(ed.cursor(), (0, 0));
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn new_empty_gives_one_empty_line() {
        let ed = Editor::new("");
        assert_eq!(ed.lines().len(), 1);
        assert_eq!(ed.lines()[0], "");
    }

    #[test]
    fn buffer_content_joins_with_newline() {
        let ed = Editor::new("a\nb\nc");
        assert_eq!(ed.buffer_content(), "a\nb\nc");
    }

    #[test]
    fn insert_char_inserts_at_cursor() {
        let mut ed = Editor::new("hllo");
        ed.mode = Mode::Insert;
        ed.cursor = (0, 1);
        ed.insert_char('e');
        assert_eq!(ed.lines()[0], "hello");
        assert_eq!(ed.cursor(), (0, 2));
    }

    #[test]
    fn backspace_removes_char_before_cursor() {
        let mut ed = Editor::new("hello");
        ed.mode = Mode::Insert;
        ed.cursor = (0, 5);
        ed.backspace();
        assert_eq!(ed.lines()[0], "hell");
        assert_eq!(ed.cursor(), (0, 4));
    }

    #[test]
    fn backspace_at_start_of_line_joins_with_previous() {
        let mut ed = Editor::new("foo\nbar");
        ed.mode = Mode::Insert;
        ed.cursor = (1, 0);
        ed.backspace();
        assert_eq!(ed.lines().len(), 1);
        assert_eq!(ed.lines()[0], "foobar");
        assert_eq!(ed.cursor(), (0, 3));
    }

    #[test]
    fn insert_newline_splits_line() {
        let mut ed = Editor::new("hello");
        ed.mode = Mode::Insert;
        ed.cursor = (0, 2);
        ed.insert_newline();
        assert_eq!(ed.lines(), &["he", "llo"]);
        assert_eq!(ed.cursor(), (1, 0));
    }

    #[test]
    fn clamp_col_in_normal_mode() {
        let mut ed = Editor::new("hi");
        ed.cursor = (0, 10);
        ed.clamp_col();
        assert_eq!(ed.cursor.1, 1); // max is len-1 = 1
    }

    #[test]
    fn visual_range_returns_sorted_endpoints() {
        let mut ed = Editor::new("hello");
        ed.visual_anchor = Some((0, 3));
        ed.cursor = (0, 1);
        let range = ed.visual_range();
        assert_eq!(range, Some(((0, 1), (0, 3))));
    }
}
