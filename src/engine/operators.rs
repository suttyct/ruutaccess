use super::Editor;

impl Editor {
    /// x — delete char under cursor
    pub(crate) fn op_x(&mut self) {
        self.push_undo();
        let (row, col) = self.cursor;
        let len = self.line_char_len(row);
        if len == 0 {
            return;
        }
        let chars: Vec<char> = self.lines[row].chars().collect();
        let deleted: String = std::iter::once(chars[col]).collect();
        self.yank_buf = vec![deleted];
        self.yank_linewise = false;
        let mut new_chars = chars;
        new_chars.remove(col);
        self.lines[row] = new_chars.into_iter().collect();
        self.clamp_col();
    }

    /// dd — delete current line(s), count lines
    pub(crate) fn op_dd(&mut self, count: usize) {
        self.push_undo();
        let row = self.cursor.0;
        let end = (row + count).min(self.lines.len());
        self.yank_buf = self.lines[row..end].to_vec();
        self.yank_linewise = true;
        for _ in 0..(end - row) {
            if self.lines.len() > 1 {
                self.lines.remove(row);
            } else {
                self.lines[0] = String::new();
            }
        }
        let last_row = self.lines.len().saturating_sub(1);
        self.cursor.0 = self.cursor.0.min(last_row);
        self.clamp_col();
    }

    /// yy — yank current line(s)
    pub(crate) fn op_yy(&mut self, count: usize) {
        let row = self.cursor.0;
        let end = (row + count).min(self.lines.len());
        self.yank_buf = self.lines[row..end].to_vec();
        self.yank_linewise = true;
        self.status = format!("{} line{} yanked", count, if count == 1 { "" } else { "s" });
    }

    /// p — paste after cursor
    pub(crate) fn op_p(&mut self) {
        self.push_undo();
        if self.yank_linewise {
            let row = self.cursor.0;
            for (i, line) in self.yank_buf.iter().enumerate() {
                self.lines.insert(row + 1 + i, line.clone());
            }
            self.cursor = (row + 1, 0);
            self.clamp_col();
        } else {
            let (row, col) = self.cursor;
            let chars: Vec<char> = self.lines[row].chars().collect();
            let paste_chars: Vec<char> = self.yank_buf
                .first()
                .map(|s| s.chars().collect())
                .unwrap_or_default();
            let insert_at = (col + 1).min(chars.len());
            let mut new_chars = chars;
            for (i, &ch) in paste_chars.iter().enumerate() {
                new_chars.insert(insert_at + i, ch);
            }
            self.lines[row] = new_chars.into_iter().collect();
            if !paste_chars.is_empty() {
                self.cursor.1 = insert_at + paste_chars.len() - 1;
            }
        }
    }

    /// P — paste before cursor
    #[allow(non_snake_case)]
    pub(crate) fn op_P(&mut self) {
        self.push_undo();
        if self.yank_linewise {
            let row = self.cursor.0;
            for (i, line) in self.yank_buf.iter().enumerate() {
                self.lines.insert(row + i, line.clone());
            }
            self.cursor = (row, 0);
            self.clamp_col();
        } else {
            let (row, col) = self.cursor;
            let chars: Vec<char> = self.lines[row].chars().collect();
            let paste_chars: Vec<char> = self.yank_buf
                .first()
                .map(|s| s.chars().collect())
                .unwrap_or_default();
            let mut new_chars = chars;
            for (i, &ch) in paste_chars.iter().enumerate() {
                new_chars.insert(col + i, ch);
            }
            self.lines[row] = new_chars.into_iter().collect();
        }
    }

    /// u — undo
    pub(crate) fn op_undo(&mut self) {
        if let Some(snap) = self.undo_stack.pop_back() {
            self.redo_stack.push_back(super::Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor,
            });
            self.lines = snap.lines;
            self.cursor = snap.cursor;
            self.clamp_col();
        } else {
            self.status = "Already at oldest change".to_string();
        }
    }

    /// Ctrl-r — redo
    pub(crate) fn op_redo(&mut self) {
        if let Some(snap) = self.redo_stack.pop_back() {
            self.undo_stack.push_back(super::Snapshot {
                lines: self.lines.clone(),
                cursor: self.cursor,
            });
            self.lines = snap.lines;
            self.cursor = snap.cursor;
            self.clamp_col();
        }
    }
}
