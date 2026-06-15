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
}
