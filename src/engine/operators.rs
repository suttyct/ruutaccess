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

    /// Delete characters from `from` to `to` inclusive on a single line,
    /// or whole lines if `linewise` is true.
    /// Returns the deleted content.
    pub(crate) fn delete_range(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        linewise: bool,
    ) -> Vec<String> {
        let start = from.min(to);
        let end = from.max(to);
        let (r1, c1) = start;
        let (r2, c2) = end;
        if linewise || r1 != r2 {
            let deleted: Vec<String> = self.lines[r1..=r2].to_vec();
            for _ in r1..=r2 {
                if self.lines.len() > 1 {
                    self.lines.remove(r1);
                } else {
                    self.lines[0] = String::new();
                }
            }
            let last = self.lines.len().saturating_sub(1);
            self.cursor = (r1.min(last), 0);
            self.clamp_col();
            deleted
        } else {
            // Same line
            let chars: Vec<char> = self.lines[r1].chars().collect();
            let end_col = (c2 + 1).min(chars.len());
            let deleted: String = chars[c1..end_col].iter().collect();
            let new_line: String = chars[..c1].iter()
                .chain(chars[end_col..].iter())
                .copied()
                .collect();
            self.lines[r1] = new_line;
            self.cursor = (r1, c1);
            self.clamp_col();
            vec![deleted]
        }
    }

    /// Yank characters from `from` to `to` without deleting.
    pub(crate) fn yank_range(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        linewise: bool,
    ) {
        let start = from.min(to);
        let end = from.max(to);
        let (r1, c1) = start;
        let (r2, c2) = end;
        if linewise || r1 != r2 {
            self.yank_buf = self.lines[r1..=r2].to_vec();
        } else {
            let chars: Vec<char> = self.lines[r1].chars().collect();
            let end_col = (c2 + 1).min(chars.len());
            self.yank_buf = vec![chars[c1..end_col].iter().collect()];
        }
        self.yank_linewise = linewise;
        self.status = "yanked".to_string();
    }

    /// Find (start_col, end_col) of a surrounding pair on the current line.
    /// `inner=true` returns the range INSIDE the delimiters.
    /// `inner=false` returns the range INCLUDING the delimiters.
    /// Returns None if the pair cannot be found around the cursor.
    pub(crate) fn find_pair_range(
        &self,
        open: char,
        close: char,
        inner: bool,
    ) -> Option<(usize, usize)> {
        let (row, col) = self.cursor;
        let chars: Vec<char> = self.lines[row].chars().collect();
        let same_delim = open == close; // for quotes

        // For quotes: find the enclosing pair by scanning both sides
        // For brackets: find the innermost open before cursor, then matching close
        let open_pos = if same_delim {
            // Find the nearest quote to the left (at or before col)
            chars[..=col.min(chars.len().saturating_sub(1))]
                .iter()
                .rposition(|&c| c == open)
        } else {
            chars[..=col.min(chars.len().saturating_sub(1))]
                .iter()
                .rposition(|&c| c == open)
        }?;

        // Find the closing delimiter after open_pos
        let search_start = if same_delim { open_pos + 1 } else { open_pos + 1 };
        let close_pos = chars[search_start..]
            .iter()
            .position(|&c| c == close)
            .map(|p| search_start + p)?;

        // The cursor must be between open_pos and close_pos (inclusive)
        if col < open_pos || col > close_pos {
            return None;
        }

        if inner {
            if open_pos + 1 > close_pos { return None; }
            let inner_end = close_pos.saturating_sub(1);
            if open_pos + 1 > inner_end + 1 { return None; }
            Some((open_pos + 1, inner_end))
        } else {
            Some((open_pos, close_pos))
        }
    }

    /// Apply operator to a character text object (quote or bracket pair).
    pub(crate) fn op_text_object(
        &mut self,
        op: char,
        open: char,
        close: char,
        inner: bool,
    ) {
        let range = self.find_pair_range(open, close, inner);
        if let Some((start_col, end_col)) = range {
            let row = self.cursor.0;
            let start = (row, start_col);
            let end = (row, end_col);
            self.push_undo();
            match op {
                'd' | 'c' => {
                    let deleted = self.delete_range(start, end, false);
                    self.yank_buf = deleted;
                    self.yank_linewise = false;
                    if op == 'c' {
                        self.mode = super::modes::Mode::Insert;
                    }
                }
                'y' => {
                    // For yank, undo the push_undo (we don't want a yank to be undoable)
                    self.undo_stack.pop_back();
                    self.yank_range(start, end, false);
                }
                _ => {}
            }
        }
    }

    /// ciw — change inner word (deletes word under cursor, enters Insert)
    pub(crate) fn op_ciw(&mut self) {
        let (row, col) = self.cursor;
        let chars: Vec<char> = self.lines[row].chars().collect();
        if chars.is_empty() {
            self.mode = super::modes::Mode::Insert;
            return;
        }
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let at_col = col.min(chars.len().saturating_sub(1));
        let at_word = is_word(chars[at_col]);
        let mut start = at_col;
        while start > 0 && is_word(chars[start - 1]) == at_word {
            start -= 1;
        }
        let mut end = at_col;
        while end + 1 < chars.len() && is_word(chars[end + 1]) == at_word {
            end += 1;
        }
        self.push_undo();
        let new_line: String = chars[..start].iter()
            .chain(chars[end + 1..].iter())
            .copied()
            .collect();
        self.lines[row] = new_line;
        self.cursor = (row, start);
        self.clamp_col();
        self.mode = super::modes::Mode::Insert;
    }
}
