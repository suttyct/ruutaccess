use super::Editor;
use super::modes::Mode;

impl Editor {
    // ── Horizontal ────────────────────────────────────────────────────────

    pub(crate) fn motion_h(&mut self) {
        if self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        }
    }

    pub(crate) fn motion_l(&mut self) {
        let max = self.line_char_len(self.cursor.0).saturating_sub(1);
        if self.cursor.1 < max {
            self.cursor.1 += 1;
        }
    }

    pub(crate) fn motion_0(&mut self) {
        self.cursor.1 = 0;
    }

    pub(crate) fn motion_dollar(&mut self) {
        let len = self.line_char_len(self.cursor.0);
        self.cursor.1 = len.saturating_sub(1);
    }

    // ── Vertical ──────────────────────────────────────────────────────────

    pub(crate) fn motion_j(&mut self) {
        if self.cursor.0 + 1 < self.lines.len() {
            self.cursor.0 += 1;
            self.clamp_col();
        }
    }

    pub(crate) fn motion_k(&mut self) {
        if self.cursor.0 > 0 {
            self.cursor.0 -= 1;
            self.clamp_col();
        }
    }

    pub(crate) fn motion_gg(&mut self) {
        self.cursor.0 = 0;
        self.clamp_col();
    }

    pub(crate) fn motion_G(&mut self) {
        self.cursor.0 = self.lines.len().saturating_sub(1);
        self.clamp_col();
    }

    /// $ in insert mode — cursor goes after last char
    pub(crate) fn motion_dollar_insert(&mut self) {
        self.cursor.1 = self.line_char_len(self.cursor.0);
    }

    /// o — open new line below current
    pub(crate) fn open_line_below(&mut self) {
        let row = self.cursor.0;
        self.lines.insert(row + 1, String::new());
        self.cursor = (row + 1, 0);
    }

    /// O — open new line above current
    pub(crate) fn open_line_above(&mut self) {
        let row = self.cursor.0;
        self.lines.insert(row, String::new());
        self.cursor = (row, 0);
    }

    // ── Word motions ──────────────────────────────────────────────────────

    fn is_word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_'
    }

    /// w — move forward to start of next word
    pub(crate) fn motion_w(&mut self) {
        let (mut row, mut col) = self.cursor;
        loop {
            let chars: Vec<char> = self.lines[row].chars().collect();
            let len = chars.len();
            // skip current word/punctuation block
            if col < len {
                let is_word = Self::is_word_char(chars[col]);
                while col < len && Self::is_word_char(chars[col]) == is_word {
                    col += 1;
                }
            }
            // skip whitespace
            while col < len && chars[col] == ' ' {
                col += 1;
            }
            if col < len {
                self.cursor = (row, col);
                return;
            }
            // move to next line
            if row + 1 >= self.lines.len() {
                self.cursor = (row, len.saturating_sub(1));
                return;
            }
            row += 1;
            col = 0;
            let chars: Vec<char> = self.lines[row].chars().collect();
            while col < chars.len() && chars[col] == ' ' {
                col += 1;
            }
            if col < chars.len() {
                self.cursor = (row, col);
                return;
            }
        }
    }

    /// b — move backward to start of previous word
    pub(crate) fn motion_b(&mut self) {
        let (mut row, mut col) = self.cursor;
        loop {
            if col > 0 {
                col -= 1;
                let chars: Vec<char> = self.lines[row].chars().collect();
                // skip whitespace backwards
                while col > 0 && chars[col] == ' ' {
                    col -= 1;
                }
                // skip the word backwards
                let is_word = Self::is_word_char(chars[col]);
                while col > 0 && Self::is_word_char(chars[col - 1]) == is_word {
                    col -= 1;
                }
                self.cursor = (row, col);
                return;
            }
            if row == 0 {
                return;
            }
            row -= 1;
            col = self.line_char_len(row).saturating_sub(1);
        }
    }

    // ── Find motions ──────────────────────────────────────────────────────

    /// f{char} — move to next/prev occurrence of char on current line
    /// forward=true for f/t, false for F/T
    /// till=true means stop one before the char (t/T variants)
    pub(crate) fn motion_find(&mut self, ch: char, forward: bool, till: bool) {
        let (row, col) = self.cursor;
        let chars: Vec<char> = self.lines[row].chars().collect();
        if forward {
            let start = col + 1;
            if start >= chars.len() { return; }
            if let Some(offset) = chars[start..].iter().position(|&c| c == ch) {
                let mut target = start + offset;
                if till && target > 0 { target -= 1; }
                self.cursor.1 = target;
            }
        } else {
            if col == 0 { return; }
            let end = col;
            if let Some(offset) = chars[..end].iter().rposition(|&c| c == ch) {
                let mut target = offset;
                if till && target + 1 < chars.len() { target += 1; }
                self.cursor.1 = target;
            }
        }
        // Save state for ; and ,
        self.find_state = Some((ch, forward, till));
    }

    /// ; — repeat last find in same direction
    pub(crate) fn motion_semicolon(&mut self) {
        if let Some((ch, forward, till)) = self.find_state {
            self.motion_find(ch, forward, till);
        }
    }

    /// , — repeat last find in opposite direction
    pub(crate) fn motion_comma(&mut self) {
        if let Some((ch, forward, till)) = self.find_state {
            self.motion_find(ch, !forward, till);
        }
    }

    /// e — move to end of current/next word
    pub(crate) fn motion_e(&mut self) {
        let (mut row, mut col) = self.cursor;
        loop {
            let chars: Vec<char> = self.lines[row].chars().collect();
            let len = chars.len();
            if col + 1 < len {
                col += 1;
                // skip whitespace
                while col < len && chars[col] == ' ' {
                    col += 1;
                }
                if col < len {
                    let is_word = Self::is_word_char(chars[col]);
                    while col + 1 < len && Self::is_word_char(chars[col + 1]) == is_word {
                        col += 1;
                    }
                    self.cursor = (row, col);
                    return;
                }
            }
            if row + 1 >= self.lines.len() {
                self.cursor = (row, len.saturating_sub(1));
                return;
            }
            row += 1;
            col = 0;
            let chars: Vec<char> = self.lines[row].chars().collect();
            while col < chars.len() && chars[col] == ' ' {
                col += 1;
            }
            if !chars.is_empty() {
                let is_word = Self::is_word_char(chars[col]);
                while col + 1 < chars.len() && Self::is_word_char(chars[col + 1]) == is_word {
                    col += 1;
                }
                self.cursor = (row, col);
                return;
            }
        }
    }
}
