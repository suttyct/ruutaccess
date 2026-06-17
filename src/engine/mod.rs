pub mod modes;
pub mod motions;
pub mod operators;
pub mod registers;
pub mod validator;
pub mod widget;

pub use modes::Mode;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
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
#[derive(Debug)]
pub(crate) struct Snapshot {
    pub(crate) lines: Vec<String>,
    pub(crate) cursor: (usize, usize),
}

#[derive(Debug)]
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
    pub(crate) pending_replace: bool,
    pub(crate) pending_reg_key: bool,
    pub(crate) active_reg: Option<char>,
    pub(crate) dot_buf: Vec<crossterm::event::KeyEvent>,
    pub(crate) last_dot: Vec<crossterm::event::KeyEvent>,
    pub(crate) dot_recording: bool,
    pub(crate) is_dot_replay: bool,
    pub(crate) macro_regs: HashMap<char, Vec<crossterm::event::KeyEvent>>,
    pub(crate) pending_macro_record: bool,
    pub(crate) macro_recording: Option<char>,
    pub(crate) macro_buf: Vec<crossterm::event::KeyEvent>,
    pub(crate) pending_macro_play: bool,
    pub(crate) last_macro_reg: Option<char>,
    pub skills_used: Vec<String>,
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
            pending_replace: false,
            pending_reg_key: false,
            active_reg: None,
            dot_buf: Vec::new(),
            last_dot: Vec::new(),
            dot_recording: false,
            is_dot_replay: false,
            macro_regs: HashMap::new(),
            pending_macro_record: false,
            macro_recording: None,
            macro_buf: Vec::new(),
            pending_macro_play: false,
            last_macro_reg: None,
            skills_used: Vec::new(),
        }
    }

    pub fn track_skill(&mut self, id: &str) {
        if !self.skills_used.iter().any(|s| s == id) {
            self.skills_used.push(id.to_string());
        }
    }

    fn dot_change_complete(&self) -> bool {
        self.mode == Mode::Normal
            && self.pending_op.is_none()
            && self.pending_find_op.is_none()
            && self.pending_text_obj.is_none()
            && !self.pending_replace
    }

    fn replay_dot(&mut self) -> EngineEvent {
        if self.last_dot.is_empty() {
            return EngineEvent::None;
        }
        let keys = self.last_dot.clone();
        self.is_dot_replay = true;
        let mut result = EngineEvent::None;
        for key in keys {
            result = match self.mode.clone() {
                Mode::Normal => self.handle_normal(key),
                Mode::Insert => self.handle_insert(key),
                Mode::Visual | Mode::VisualLine => self.handle_visual(key),
                Mode::Command => self.handle_command(key),
            };
            if result != EngineEvent::None {
                break;
            }
        }
        self.is_dot_replay = false;
        result
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> EngineEvent {
        // Capture keys into macro_buf while recording ('q' to stop handled in handle_normal)
        if self.macro_recording.is_some() {
            let is_stop = self.mode == Mode::Normal && key.code == KeyCode::Char('q');
            if !is_stop {
                self.macro_buf.push(key);
            }
        }

        // '.' in Normal mode → replay last change
        if self.mode == Mode::Normal
            && key.code == KeyCode::Char('.')
            && !self.is_dot_replay
        {
            return self.replay_dot();
        }

        // Accumulate into dot_buf while recording (pre-dispatch)
        if self.dot_recording && !self.is_dot_replay {
            self.dot_buf.push(key);
        }

        let was_normal = self.mode == Mode::Normal;

        let result = match self.mode.clone() {
            Mode::Normal => self.handle_normal(key),
            Mode::Insert => self.handle_insert(key),
            Mode::Visual | Mode::VisualLine => self.handle_visual(key),
            Mode::Command => self.handle_command(key),
        };

        // Post-dispatch: update dot recording state
        if !self.is_dot_replay {
            if was_normal && !self.dot_recording {
                // Start recording if this key initiates a change
                let starts = matches!(
                    key.code,
                    KeyCode::Char('x')
                        | KeyCode::Char('X')
                        | KeyCode::Char('D')
                        | KeyCode::Char('d')
                        | KeyCode::Char('c')
                        | KeyCode::Char('i')
                        | KeyCode::Char('a')
                        | KeyCode::Char('o')
                        | KeyCode::Char('I')
                        | KeyCode::Char('A')
                        | KeyCode::Char('O')
                        | KeyCode::Char('p')
                        | KeyCode::Char('P')
                        | KeyCode::Char('r')
                );
                if starts {
                    self.dot_recording = true;
                    self.dot_buf = vec![key];
                    if self.dot_change_complete() {
                        // Single-key change (x, p, etc.) — complete immediately
                        self.last_dot = std::mem::take(&mut self.dot_buf);
                        self.dot_recording = false;
                    }
                }
            } else if self.dot_recording && self.dot_change_complete() {
                // Multi-key change complete (e.g., dw, iHello Esc)
                self.last_dot = std::mem::take(&mut self.dot_buf);
                self.dot_recording = false;
            }
        }

        result
    }

    fn handle_normal(&mut self, key: KeyEvent) -> EngineEvent {
        // Consume pending replace character
        if self.pending_replace {
            self.pending_replace = false;
            if let KeyCode::Char(ch) = key.code {
                let (row, col) = self.cursor;
                let chars: Vec<char> = self.lines[row].chars().collect();
                if col < chars.len() {
                    self.push_undo();
                    let mut new_chars = chars;
                    new_chars[col] = ch;
                    self.lines[row] = new_chars.into_iter().collect();
                    self.track_skill("r");
                }
            }
            return EngineEvent::None;
        }

        // Stop macro recording on 'q' while recording
        if self.macro_recording.is_some() && key.code == KeyCode::Char('q') {
            let reg = self.macro_recording.take().unwrap();
            let keys = std::mem::take(&mut self.macro_buf);
            self.macro_regs.insert(reg, keys);
            return EngineEvent::None;
        }

        // Start macro recording: 'q' → pending_macro_record → next char = register
        if self.pending_macro_record {
            self.pending_macro_record = false;
            if let KeyCode::Char(c) = key.code {
                if c.is_ascii_lowercase() {
                    self.macro_recording = Some(c);
                    self.macro_buf = Vec::new();
                    self.track_skill("macros");
                }
            }
            return EngineEvent::None;
        }

        // Macro playback: '@' → pending_macro_play → next char = register (or '@' = repeat last)
        if self.pending_macro_play {
            self.pending_macro_play = false;
            let reg = match key.code {
                KeyCode::Char('@') => self.last_macro_reg,
                KeyCode::Char(c) if c.is_ascii_lowercase() => Some(c),
                _ => None,
            };
            if let Some(r) = reg {
                self.last_macro_reg = Some(r);
                self.track_skill("macros");
                if let Some(keys) = self.macro_regs.get(&r).cloned() {
                    for k in keys {
                        let ev = match self.mode.clone() {
                            Mode::Normal => self.handle_normal(k),
                            Mode::Insert => self.handle_insert(k),
                            Mode::Visual | Mode::VisualLine => self.handle_visual(k),
                            Mode::Command => self.handle_command(k),
                        };
                        if ev != EngineEvent::None {
                            return ev;
                        }
                    }
                }
            }
            return EngineEvent::None;
        }

        // Consume register name after '"'
        if self.pending_reg_key {
            self.pending_reg_key = false;
            if let KeyCode::Char(c) = key.code {
                if c.is_ascii_lowercase() {
                    self.active_reg = Some(c);
                    self.track_skill("named_regs");
                }
            }
            return EngineEvent::None;
        }

        // If we're waiting for a find character, consume this key as the target char
        if let Some((forward, till)) = self.pending_find_op.take() {
            if let KeyCode::Char(ch) = key.code {
                let count = self.get_count();
                for _ in 0..count {
                    self.motion_find(ch, forward, till);
                }
                self.track_skill("fFtT");
            }
            return EngineEvent::None;
        }

        // Digit accumulation (not '0' unless count_buf already has digits)
        if let KeyCode::Char(c) = key.code {
            if c.is_ascii_digit() && (c != '0' || !self.count_buf.is_empty()) {
                self.count_buf.push(c);
                return EngineEvent::None;
            }
        }

        // Text object: pending_op + 'i'/'a' → pending_text_obj; then one more key completes
        if let Some(scope) = self.pending_text_obj.take() {
            if let Some(op) = self.pending_op.take() {
                match (scope, key.code) {
                    ('i', KeyCode::Char('w')) => {
                        self.track_skill("ciw");
                        match op {
                            'c' => self.op_ciw(),
                            'd' => {
                                // diw: same as ciw but stay in Normal mode
                                self.op_ciw();
                                self.mode = Mode::Normal;
                            }
                            'y' => {
                                // yiw: yank inner word
                                let (row, col) = self.cursor;
                                let chars: Vec<char> = self.lines[row].chars().collect();
                                if !chars.is_empty() {
                                    let at_col = col.min(chars.len().saturating_sub(1));
                                    let is_word = |c: char| c.is_alphanumeric() || c == '_';
                                    let at_word = is_word(chars[at_col]);
                                    let mut start = at_col;
                                    while start > 0 && is_word(chars[start - 1]) == at_word { start -= 1; }
                                    let mut end = at_col;
                                    while end + 1 < chars.len() && is_word(chars[end + 1]) == at_word { end += 1; }
                                    self.yank_range((row, start), (row, end), false);
                                }
                            }
                            _ => {}
                        }
                    }
                    ('i', KeyCode::Char('"'))  => { self.track_skill("text_objects"); self.op_text_object(op, '"', '"', true); }
                    ('a', KeyCode::Char('"'))  => { self.track_skill("text_objects"); self.op_text_object(op, '"', '"', false); }
                    ('i', KeyCode::Char('\'')) => { self.track_skill("text_objects"); self.op_text_object(op, '\'', '\'', true); }
                    ('a', KeyCode::Char('\'')) => { self.track_skill("text_objects"); self.op_text_object(op, '\'', '\'', false); }
                    ('i', KeyCode::Char('{')) => { self.track_skill("text_objects"); self.op_text_object(op, '{', '}', true); }
                    ('i', KeyCode::Char('}')) => { self.track_skill("text_objects"); self.op_text_object(op, '{', '}', true); }
                    ('a', KeyCode::Char('{')) => { self.track_skill("text_objects"); self.op_text_object(op, '{', '}', false); }
                    ('a', KeyCode::Char('}')) => { self.track_skill("text_objects"); self.op_text_object(op, '{', '}', false); }
                    ('i', KeyCode::Char('(')) => { self.track_skill("text_objects"); self.op_text_object(op, '(', ')', true); }
                    ('i', KeyCode::Char(')')) => { self.track_skill("text_objects"); self.op_text_object(op, '(', ')', true); }
                    ('a', KeyCode::Char('(')) => { self.track_skill("text_objects"); self.op_text_object(op, '(', ')', false); }
                    ('a', KeyCode::Char(')')) => { self.track_skill("text_objects"); self.op_text_object(op, '(', ')', false); }
                    ('i', KeyCode::Char('[')) => { self.track_skill("text_objects"); self.op_text_object(op, '[', ']', true); }
                    ('i', KeyCode::Char(']')) => { self.track_skill("text_objects"); self.op_text_object(op, '[', ']', true); }
                    ('a', KeyCode::Char('[')) => { self.track_skill("text_objects"); self.op_text_object(op, '[', ']', false); }
                    ('a', KeyCode::Char(']')) => { self.track_skill("text_objects"); self.op_text_object(op, '[', ']', false); }
                    _ => {}
                }
            }
            return EngineEvent::None;
        }

        // When pending_op is set, 'i' or 'a' sets pending_text_obj
        if let Some(_op) = self.pending_op {
            match key.code {
                KeyCode::Char('i') => {
                    self.pending_text_obj = Some('i');
                    return EngineEvent::None;
                }
                KeyCode::Char('a') => {
                    self.pending_text_obj = Some('a');
                    return EngineEvent::None;
                }
                _ => {}
            }
        }

        // Operator + motion: if pending_op is set and a motion key arrives, apply operator over range
        if let Some(op) = self.pending_op {
            let start = self.cursor;
            let motion_key = key.code;
            let motion_consumed = match motion_key {
                KeyCode::Char('w') => { self.motion_w(); true }
                KeyCode::Char('b') => { self.motion_b(); true }
                KeyCode::Char('e') => { self.motion_e(); true }
                KeyCode::Char('$') => { self.motion_dollar(); true }
                KeyCode::Char('0') => { self.motion_0(); true }
                KeyCode::Char('j') => { self.motion_j(); true }
                KeyCode::Char('k') => { self.motion_k(); true }
                _ => false,
            };
            if motion_consumed {
                self.pending_op = None;
                let mut end = self.cursor;
                let linewise = matches!(motion_key, KeyCode::Char('j') | KeyCode::Char('k'));
                // 'w' lands on first char of next word — range is exclusive of landing pos
                // Adjust end to be inclusive of last deleted char
                if motion_key == KeyCode::Char('w') && end.0 == start.0 && end.1 > start.1 {
                    end.1 -= 1;
                }
                match op {
                    'd' => {
                        self.cursor = start;
                        self.push_undo();
                        let deleted = self.delete_range(start, end, linewise);
                        self.yank_buf = deleted;
                        self.yank_linewise = linewise;
                    }
                    'c' => {
                        self.cursor = start;
                        self.push_undo();
                        let deleted = self.delete_range(start, end, false);
                        self.yank_buf = deleted;
                        self.yank_linewise = false;
                        self.mode = Mode::Insert;
                    }
                    'y' => {
                        self.cursor = start; // restore cursor for yank
                        self.yank_range(start, end, linewise);
                    }
                    _ => {}
                }
                return EngineEvent::None;
            }
            // Unrecognised key while op is pending — fall through to normal handling
            // (d/y key handlers below will reset pending_op on second press)
        }

        // Esc clears everything
        if key.code == KeyCode::Esc {
            self.pending_op = None;
            self.pending_find_op = None;
            self.pending_text_obj = None;
            self.pending_replace = false;
            self.active_reg = None;
            self.pending_reg_key = false;
            self.pending_macro_record = false;
            self.pending_macro_play = false;
            self.count_buf.clear();
            return EngineEvent::None;
        }

        let count = self.get_count();
        if count > 1 {
            self.track_skill("count_prefix");
        }
        match key.code {
            KeyCode::Char('h') | KeyCode::Left  => { self.track_skill("hjkl"); for _ in 0..count { self.motion_h(); } }
            KeyCode::Char('l') | KeyCode::Right => { self.track_skill("hjkl"); for _ in 0..count { self.motion_l(); } }
            KeyCode::Char('j') | KeyCode::Down  => { self.track_skill("hjkl"); for _ in 0..count { self.motion_j(); } }
            KeyCode::Char('k') | KeyCode::Up    => { self.track_skill("hjkl"); for _ in 0..count { self.motion_k(); } }
            KeyCode::Char('0') => { self.track_skill("zero_dollar"); self.motion_0(); }
            KeyCode::Char('$') => { self.track_skill("zero_dollar"); self.motion_dollar(); }
            KeyCode::Char('g') => { self.track_skill("gg_G"); self.motion_gg(); }
            KeyCode::Char('G') => {
                self.track_skill("gg_G");
                if count > 1 {
                    let target = (count - 1).min(self.lines.len().saturating_sub(1));
                    self.cursor.0 = target;
                    self.clamp_col();
                } else {
                    self.motion_G();
                }
            }
            // Mode switches
            KeyCode::Char('i') => { self.track_skill("insert"); self.mode = Mode::Insert; }
            KeyCode::Char('a') => {
                self.track_skill("insert");
                let max = self.line_char_len(self.cursor.0);
                self.cursor.1 = (self.cursor.1 + 1).min(max);
                self.mode = Mode::Insert;
            }
            KeyCode::Char('I') => { self.track_skill("I_A_O"); self.motion_0(); self.mode = Mode::Insert; }
            KeyCode::Char('A') => { self.track_skill("I_A_O"); self.motion_dollar_insert(); self.mode = Mode::Insert; }
            KeyCode::Char('o') => {
                self.track_skill("insert");
                self.push_undo();
                self.open_line_below();
                self.mode = Mode::Insert;
            }
            KeyCode::Char('O') => {
                self.track_skill("I_A_O");
                self.push_undo();
                self.open_line_above();
                self.mode = Mode::Insert;
            }
            KeyCode::Char('w') => { self.track_skill("w_b_e"); for _ in 0..count { self.motion_w(); } }
            KeyCode::Char('b') => { self.track_skill("w_b_e"); for _ in 0..count { self.motion_b(); } }
            KeyCode::Char('e') => { self.track_skill("w_b_e"); for _ in 0..count { self.motion_e(); } }
            KeyCode::Char('f') => { self.track_skill("fFtT"); self.pending_find_op = Some((true, false)); }
            KeyCode::Char('F') => { self.track_skill("fFtT"); self.pending_find_op = Some((false, false)); }
            KeyCode::Char('t') => { self.track_skill("fFtT"); self.pending_find_op = Some((true, true)); }
            KeyCode::Char('T') => { self.track_skill("fFtT"); self.pending_find_op = Some((false, true)); }
            KeyCode::Char(';') => { self.track_skill("semicolon"); for _ in 0..count { self.motion_semicolon(); } }
            KeyCode::Char(',') => { self.track_skill("semicolon"); for _ in 0..count { self.motion_comma(); } }
            KeyCode::Char('x') => {
                self.track_skill("x");
                for _ in 0..count { self.op_x(); }
            }
            KeyCode::Char('X') => {
                // delete char before cursor
                self.push_undo();
                if self.cursor.1 > 0 {
                    self.cursor.1 -= 1;
                    self.op_x();
                }
            }
            KeyCode::Char('d') => {
                if self.pending_op == Some('d') {
                    self.pending_op = None;
                    self.track_skill("dd_yy_p");
                    let reg = self.active_reg.take();
                    self.op_dd(count);
                    if let Some(r) = reg {
                        self.named_regs.insert(r, (self.yank_buf.clone(), self.yank_linewise));
                    }
                } else {
                    self.pending_op = Some('d');
                }
            }
            KeyCode::Char('y') => {
                if self.pending_op == Some('y') {
                    self.pending_op = None;
                    self.track_skill("dd_yy_p");
                    let reg = self.active_reg.take();
                    self.op_yy(count);
                    if let Some(r) = reg {
                        self.named_regs.insert(r, (self.yank_buf.clone(), self.yank_linewise));
                    }
                } else {
                    self.pending_op = Some('y');
                }
            }
            KeyCode::Char('c') => {
                if self.pending_op == Some('c') {
                    // cc — change line: delete line content, enter insert
                    self.pending_op = None;
                    self.push_undo();
                    let row = self.cursor.0;
                    self.yank_buf = vec![self.lines[row].clone()];
                    self.yank_linewise = false;
                    self.lines[row] = String::new();
                    self.cursor = (row, 0);
                    self.mode = Mode::Insert;
                } else {
                    self.pending_op = Some('c');
                }
            }
            KeyCode::Char('D') => {
                // delete from cursor to end of line
                self.push_undo();
                let (row, col) = self.cursor;
                let chars: Vec<char> = self.lines[row].chars().collect();
                self.yank_buf = vec![chars[col..].iter().collect()];
                self.yank_linewise = false;
                self.lines[row] = chars[..col].iter().collect();
                self.clamp_col();
            }
            KeyCode::Char('p') => {
                self.track_skill("dd_yy_p");
                let reg = self.active_reg.take();
                if let Some(r) = reg {
                    if let Some(entry) = self.named_regs.get(&r).cloned() {
                        let saved_buf = std::mem::replace(&mut self.yank_buf, entry.0);
                        let saved_lw = std::mem::replace(&mut self.yank_linewise, entry.1);
                        for _ in 0..count { self.op_p(); }
                        self.yank_buf = saved_buf;
                        self.yank_linewise = saved_lw;
                    }
                } else {
                    for _ in 0..count { self.op_p(); }
                }
            }
            KeyCode::Char('P') => {
                self.track_skill("dd_yy_p");
                let reg = self.active_reg.take();
                if let Some(r) = reg {
                    if let Some(entry) = self.named_regs.get(&r).cloned() {
                        let saved_buf = std::mem::replace(&mut self.yank_buf, entry.0);
                        let saved_lw = std::mem::replace(&mut self.yank_linewise, entry.1);
                        for _ in 0..count { self.op_P(); }
                        self.yank_buf = saved_buf;
                        self.yank_linewise = saved_lw;
                    }
                } else {
                    for _ in 0..count { self.op_P(); }
                }
            }
            KeyCode::Char('u') => { self.track_skill("undo"); self.op_undo(); }
            KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.op_redo();
            }
            KeyCode::Char('r') => {
                self.track_skill("r");
                self.pending_replace = true;
            }
            KeyCode::Char('v') => {
                self.track_skill("visual");
                self.mode = Mode::Visual;
                self.visual_anchor = Some(self.cursor);
                self.visual_line = false;
            }
            KeyCode::Char('V') => {
                self.track_skill("visual");
                self.mode = Mode::VisualLine;
                self.visual_anchor = Some(self.cursor);
                self.visual_line = true;
            }
            KeyCode::Char(':') => {
                self.mode = Mode::Command;
                self.cmd_buf.clear();
            }
            KeyCode::Char('"') => {
                self.pending_reg_key = true;
            }
            KeyCode::Char('q') => {
                self.pending_macro_record = true;
            }
            KeyCode::Char('@') => {
                self.pending_macro_play = true;
            }
            _ => {}
        }
        EngineEvent::None
    }

    fn handle_insert(&mut self, key: KeyEvent) -> EngineEvent {
        match key.code {
            KeyCode::Esc => {
                self.track_skill("escape");
                self.mode = Mode::Normal;
                // vim moves cursor back one after leaving insert (if possible)
                if self.cursor.1 > 0 {
                    self.cursor.1 -= 1;
                }
                self.clamp_col();
            }
            KeyCode::Enter => {
                self.insert_newline();
            }
            KeyCode::Backspace => {
                self.backspace();
            }
            KeyCode::Char(c) => {
                self.insert_char(c);
            }
            KeyCode::Left  => self.motion_h(),
            KeyCode::Right => {
                let max = self.line_char_len(self.cursor.0);
                if self.cursor.1 < max { self.cursor.1 += 1; }
            }
            KeyCode::Up    => self.motion_k(),
            KeyCode::Down  => self.motion_j(),
            _ => {}
        }
        EngineEvent::None
    }
    fn handle_visual(&mut self, key: KeyEvent) -> EngineEvent {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.visual_anchor = None;
            }
            // Motions extend the selection
            KeyCode::Char('h') | KeyCode::Left  => self.motion_h(),
            KeyCode::Char('l') | KeyCode::Right => self.motion_l(),
            KeyCode::Char('j') | KeyCode::Down  => self.motion_j(),
            KeyCode::Char('k') | KeyCode::Up    => self.motion_k(),
            KeyCode::Char('w') => self.motion_w(),
            KeyCode::Char('b') => self.motion_b(),
            KeyCode::Char('e') => self.motion_e(),
            KeyCode::Char('0') => self.motion_0(),
            KeyCode::Char('$') => self.motion_dollar(),
            KeyCode::Char('G') => self.motion_G(),
            KeyCode::Char('g') => self.motion_gg(),

            // Operators on the selection
            KeyCode::Char('d') | KeyCode::Char('x') => {
                if let Some(anchor) = self.visual_anchor.take() {
                    let linewise = self.visual_line;
                    let (start, end) = if anchor <= self.cursor {
                        (anchor, self.cursor)
                    } else {
                        (self.cursor, anchor)
                    };
                    self.push_undo();
                    let deleted = self.delete_range(start, end, linewise);
                    self.yank_buf = deleted;
                    self.yank_linewise = linewise;
                }
                self.mode = Mode::Normal;
            }
            KeyCode::Char('y') => {
                if let Some(anchor) = self.visual_anchor.take() {
                    let linewise = self.visual_line;
                    let (start, end) = if anchor <= self.cursor {
                        (anchor, self.cursor)
                    } else {
                        (self.cursor, anchor)
                    };
                    self.yank_range(start, end, linewise);
                }
                self.mode = Mode::Normal;
            }
            KeyCode::Char('c') => {
                if let Some(anchor) = self.visual_anchor.take() {
                    let (start, end) = if anchor <= self.cursor {
                        (anchor, self.cursor)
                    } else {
                        (self.cursor, anchor)
                    };
                    self.push_undo();
                    let deleted = self.delete_range(start, end, false);
                    self.yank_buf = deleted;
                    self.yank_linewise = false;
                }
                self.mode = Mode::Insert;
            }
            _ => {}
        }
        EngineEvent::None
    }
    fn handle_command(&mut self, key: KeyEvent) -> EngineEvent {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.cmd_buf.clear();
            }
            KeyCode::Backspace => {
                self.cmd_buf.pop();
                if self.cmd_buf.is_empty() {
                    self.mode = Mode::Normal;
                }
            }
            KeyCode::Enter => {
                let cmd = self.cmd_buf.trim().to_string();
                self.cmd_buf.clear();
                self.mode = Mode::Normal;
                return self.execute_command(&cmd);
            }
            KeyCode::Char(c) => {
                self.cmd_buf.push(c);
            }
            _ => {}
        }
        EngineEvent::None
    }

    fn execute_command(&mut self, cmd: &str) -> EngineEvent {
        match cmd {
            "wq" | "wq!" | "x" => {
                self.track_skill("wq");
                EngineEvent::WriteQuit
            }
            "q!" | "q" => {
                self.track_skill("wq");
                EngineEvent::Quit
            }
            "w" => {
                self.status = "written".to_string();
                EngineEvent::None
            }
            _ if cmd.starts_with("s/") || cmd.starts_with("%s/") => {
                if cmd.starts_with("%s/") {
                    self.track_skill("global_sub");
                } else {
                    self.track_skill("substitute");
                }
                self.execute_substitute(cmd);
                EngineEvent::None
            }
            _ => {
                self.status = format!("E492: Not an editor command: {}", cmd);
                EngineEvent::None
            }
        }
    }

    fn execute_substitute(&mut self, cmd: &str) {
        let global_range = cmd.starts_with('%');
        let cmd = if global_range { &cmd[1..] } else { cmd };
        // cmd now starts with "s/"
        if cmd.len() < 2 { return; }
        let parts: Vec<&str> = cmd[2..].splitn(3, '/').collect();
        if parts.len() < 2 { return; }
        let find = parts[0];
        let replace = parts[1];
        let flags = if parts.len() > 2 { parts[2] } else { "" };
        let replace_all = flags.contains('g');

        if find.is_empty() { return; }

        let rows = if global_range {
            0..self.lines.len()
        } else {
            self.cursor.0..self.cursor.0 + 1
        };

        let mut changed = 0usize;
        for row in rows {
            if replace_all {
                let count = self.lines[row].matches(find).count();
                if count > 0 {
                    changed += count;
                    self.lines[row] = self.lines[row].replace(find, replace);
                }
            } else if let Some(pos) = self.lines[row].find(find) {
                let before = self.lines[row][..pos].to_string();
                let after = self.lines[row][pos + find.len()..].to_string();
                self.lines[row] = before + replace + &after;
                changed += 1;
            }
        }
        if changed > 0 {
            self.status = format!(
                "{} substitution{}",
                changed,
                if changed == 1 { "" } else { "s" }
            );
        }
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

    fn press(ed: &mut Editor, code: KeyCode) -> EngineEvent {
        ed.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn cmd(ed: &mut Editor, text: &str) -> EngineEvent {
        press(ed, KeyCode::Char(':'));
        for c in text.chars() {
            press(ed, KeyCode::Char(c));
        }
        press(ed, KeyCode::Enter)
    }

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

    #[test]
    fn h_moves_left() {
        let mut ed = Editor::new("hello");
        ed.cursor = (0, 2);
        press(&mut ed, KeyCode::Char('h'));
        assert_eq!(ed.cursor(), (0, 1));
    }

    #[test]
    fn h_does_not_go_before_col_zero() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('h'));
        assert_eq!(ed.cursor(), (0, 0));
    }

    #[test]
    fn l_moves_right() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('l'));
        assert_eq!(ed.cursor(), (0, 1));
    }

    #[test]
    fn l_does_not_go_past_last_char() {
        let mut ed = Editor::new("hi");
        ed.cursor = (0, 1);
        press(&mut ed, KeyCode::Char('l'));
        assert_eq!(ed.cursor(), (0, 1));
    }

    #[test]
    fn j_moves_down_and_clamps_col() {
        let mut ed = Editor::new("hello\nhi");
        ed.cursor = (0, 4);
        press(&mut ed, KeyCode::Char('j'));
        assert_eq!(ed.cursor(), (1, 1)); // "hi" only has col 0-1
    }

    #[test]
    fn k_moves_up() {
        let mut ed = Editor::new("a\nb");
        ed.cursor = (1, 0);
        press(&mut ed, KeyCode::Char('k'));
        assert_eq!(ed.cursor(), (0, 0));
    }

    #[test]
    fn zero_goes_to_col_zero() {
        let mut ed = Editor::new("hello");
        ed.cursor = (0, 3);
        press(&mut ed, KeyCode::Char('0'));
        assert_eq!(ed.cursor(), (0, 0));
    }

    #[test]
    fn dollar_goes_to_last_char() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('$'));
        assert_eq!(ed.cursor(), (0, 4));
    }

    #[test]
    fn G_goes_to_last_line() {
        let mut ed = Editor::new("a\nb\nc");
        press(&mut ed, KeyCode::Char('G'));
        assert_eq!(ed.cursor.0, 2);
    }

    #[test]
    fn g_goes_to_first_line() {
        let mut ed = Editor::new("a\nb\nc");
        ed.cursor = (2, 0);
        press(&mut ed, KeyCode::Char('g'));
        assert_eq!(ed.cursor.0, 0);
    }

    #[test]
    fn count_prefix_repeats_motion() {
        let mut ed = Editor::new("hello world");
        // type '3' then 'l' — should move 3 right
        press(&mut ed, KeyCode::Char('3'));
        press(&mut ed, KeyCode::Char('l'));
        assert_eq!(ed.cursor(), (0, 3));
    }

    #[test]
    fn i_enters_insert_mode() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('i'));
        assert_eq!(ed.mode(), &Mode::Insert);
        assert_eq!(ed.cursor(), (0, 0));
    }

    #[test]
    fn a_enters_insert_after_cursor() {
        let mut ed = Editor::new("hello");
        ed.cursor = (0, 2);
        press(&mut ed, KeyCode::Char('a'));
        assert_eq!(ed.mode(), &Mode::Insert);
        assert_eq!(ed.cursor(), (0, 3));
    }

    #[test]
    fn w_moves_to_next_word() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.cursor(), (0, 6));
    }

    #[test]
    fn w_skips_whitespace() {
        let mut ed = Editor::new("foo   bar");
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.cursor(), (0, 6));
    }

    #[test]
    fn b_moves_to_start_of_word() {
        let mut ed = Editor::new("hello world");
        ed.cursor = (0, 9);
        press(&mut ed, KeyCode::Char('b'));
        assert_eq!(ed.cursor(), (0, 6));
    }

    #[test]
    fn e_moves_to_end_of_word() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('e'));
        assert_eq!(ed.cursor(), (0, 4));
    }

    #[test]
    fn two_w_skips_two_words() {
        let mut ed = Editor::new("one two three");
        press(&mut ed, KeyCode::Char('2'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.cursor(), (0, 8));
    }

    #[test]
    fn f_moves_to_char() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('f'));
        press(&mut ed, KeyCode::Char('o'));
        assert_eq!(ed.cursor(), (0, 4));
    }

    #[test]
    fn t_moves_till_before_char() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('t'));
        press(&mut ed, KeyCode::Char('o'));
        assert_eq!(ed.cursor(), (0, 3));
    }

    #[test]
    #[allow(non_snake_case)]
    fn F_moves_backward_to_char() {
        let mut ed = Editor::new("hello world");
        ed.cursor = (0, 10);
        press(&mut ed, KeyCode::Char('F'));
        press(&mut ed, KeyCode::Char('o'));
        assert_eq!(ed.cursor(), (0, 7));
    }

    #[test]
    fn semicolon_repeats_find() {
        let mut ed = Editor::new("abcabc");
        press(&mut ed, KeyCode::Char('f'));
        press(&mut ed, KeyCode::Char('b'));
        assert_eq!(ed.cursor(), (0, 1));
        press(&mut ed, KeyCode::Char(';'));
        assert_eq!(ed.cursor(), (0, 4));
    }

    #[test]
    fn comma_reverses_find() {
        let mut ed = Editor::new("aXaXa");
        ed.cursor = (0, 2);
        // f forward from col 2 should find 'X' at col 3
        press(&mut ed, KeyCode::Char('f'));
        press(&mut ed, KeyCode::Char('X'));
        assert_eq!(ed.cursor(), (0, 3));
        // comma should reverse: find 'X' going backward from col 3 → finds col 1
        press(&mut ed, KeyCode::Char(','));
        assert_eq!(ed.cursor(), (0, 1));
    }

    #[test]
    fn x_deletes_char_under_cursor() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('x'));
        assert_eq!(ed.lines()[0], "ello");
    }

    #[test]
    fn dd_deletes_current_line() {
        let mut ed = Editor::new("foo\nbar\nbaz");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines(), &["bar", "baz"]);
    }

    #[test]
    fn dd_on_last_line_leaves_empty_line() {
        let mut ed = Editor::new("only");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines(), &[""]);
    }

    #[test]
    fn yy_then_p_pastes_below() {
        let mut ed = Editor::new("foo\nbar");
        press(&mut ed, KeyCode::Char('y'));
        press(&mut ed, KeyCode::Char('y'));
        press(&mut ed, KeyCode::Char('p'));
        assert_eq!(ed.lines(), &["foo", "foo", "bar"]);
    }

    #[test]
    fn u_undoes_last_change() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines(), &[""]);
        press(&mut ed, KeyCode::Char('u'));
        assert_eq!(ed.lines(), &["hello"]);
    }

    #[test]
    fn ctrl_r_redoes() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('u'));
        assert_eq!(ed.lines(), &["hello"]);
        ed.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL));
        assert_eq!(ed.lines(), &[""]);
    }

    #[test]
    fn typing_chars_inserts_into_buffer() {
        let mut ed = Editor::new("hllo");
        ed.cursor = (0, 0);
        press(&mut ed, KeyCode::Char('a')); // enter insert at col 1
        press(&mut ed, KeyCode::Char('e'));
        assert_eq!(ed.lines()[0], "hello");
    }

    #[test]
    fn esc_returns_to_normal_mode() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('i'));
        assert_eq!(ed.mode(), &Mode::Insert);
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn esc_from_insert_moves_cursor_back_one() {
        let mut ed = Editor::new("hello");
        ed.cursor = (0, 3);
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.cursor(), (0, 2));
    }

    #[test]
    fn enter_in_insert_mode_splits_line() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('i'));
        ed.cursor = (0, 2);
        press(&mut ed, KeyCode::Enter);
        assert_eq!(ed.lines(), &["he", "llo"]);
    }

    #[test]
    fn backspace_in_insert_deletes_previous_char() {
        let mut ed = Editor::new("hello");
        ed.mode = Mode::Insert;
        ed.cursor = (0, 5);
        press(&mut ed, KeyCode::Backspace);
        assert_eq!(ed.lines()[0], "hell");
    }

    #[test]
    fn o_opens_line_below_and_enters_insert() {
        let mut ed = Editor::new("foo\nbar");
        press(&mut ed, KeyCode::Char('o'));
        assert_eq!(ed.lines().len(), 3);
        assert_eq!(ed.lines()[1], "");
        assert_eq!(ed.mode(), &Mode::Insert);
        assert_eq!(ed.cursor(), (1, 0));
    }

    #[test]
    #[allow(non_snake_case)]
    fn O_opens_line_above_and_enters_insert() {
        let mut ed = Editor::new("foo\nbar");
        ed.cursor = (1, 0);
        press(&mut ed, KeyCode::Char('O'));
        assert_eq!(ed.lines().len(), 3);
        assert_eq!(ed.lines()[1], "");
        assert_eq!(ed.mode(), &Mode::Insert);
        assert_eq!(ed.cursor(), (1, 0));
    }

    #[test]
    fn dw_deletes_word_forward() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.lines()[0], "world");
    }

    #[test]
    fn cw_deletes_word_and_enters_insert() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('c'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.mode(), &Mode::Insert);
        assert_eq!(ed.lines()[0], "world");
    }

    #[test]
    fn yw_yanks_word_without_deleting() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('y'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.lines()[0], "hello world"); // unchanged
        assert_eq!(ed.yank_buf[0], "hello ");
    }

    #[test]
    fn ciw_changes_inner_word() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('c'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.lines()[0], " world");
        assert_eq!(ed.mode(), &Mode::Insert);
    }

    #[test]
    fn diw_deletes_inner_word_stays_normal() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('w'));
        assert_eq!(ed.lines()[0], " world");
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn ci_double_quote_changes_inside_quotes() {
        let mut ed = Editor::new(r#"say "hello" there"#);
        ed.cursor = (0, 6); // inside the quotes
        press(&mut ed, KeyCode::Char('c'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('"'));
        assert_eq!(ed.lines()[0], r#"say "" there"#);
        assert_eq!(ed.mode(), &Mode::Insert);
    }

    #[test]
    fn di_parens_deletes_inside_parens() {
        let mut ed = Editor::new("fn(arg1, arg2)");
        ed.cursor = (0, 5);
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('('));
        assert_eq!(ed.lines()[0], "fn()");
    }

    #[test]
    fn da_braces_deletes_including_braces() {
        let mut ed = Editor::new("x = {a: 1}");
        ed.cursor = (0, 6);
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('a'));
        press(&mut ed, KeyCode::Char('{'));
        assert_eq!(ed.lines()[0], "x = ");
    }

    #[test]
    fn ci_parens_enters_insert_mode() {
        let mut ed = Editor::new("foo(bar)");
        ed.cursor = (0, 5);
        press(&mut ed, KeyCode::Char('c'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('('));
        assert_eq!(ed.lines()[0], "foo()");
        assert_eq!(ed.mode(), &Mode::Insert);
    }

    #[test]
    fn v_enters_visual_mode() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('v'));
        assert_eq!(ed.mode(), &Mode::Visual);
        assert_eq!(ed.visual_anchor, Some((0, 0)));
    }

    #[test]
    fn visual_d_deletes_selection() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('v'));
        press(&mut ed, KeyCode::Char('l'));
        press(&mut ed, KeyCode::Char('l'));
        press(&mut ed, KeyCode::Char('l'));
        press(&mut ed, KeyCode::Char('l')); // anchor=col0, cursor=col4 → selects "hello"
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines()[0], " world");
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    #[allow(non_snake_case)]
    fn V_selects_line_and_delete_removes_it() {
        let mut ed = Editor::new("foo\nbar\nbaz");
        press(&mut ed, KeyCode::Char('V'));
        assert_eq!(ed.mode(), &Mode::VisualLine);
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines(), &["bar", "baz"]);
    }

    #[test]
    fn visual_y_yanks_without_deleting() {
        let mut ed = Editor::new("hello world");
        press(&mut ed, KeyCode::Char('v'));
        press(&mut ed, KeyCode::Char('$'));
        press(&mut ed, KeyCode::Char('y'));
        assert_eq!(ed.lines()[0], "hello world"); // unchanged
        assert!(!ed.yank_buf.is_empty());
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn visual_esc_returns_to_normal() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('v'));
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.mode(), &Mode::Normal);
        assert_eq!(ed.visual_anchor, None);
    }

    #[test]
    fn wq_returns_write_quit_event() {
        let mut ed = Editor::new("hello");
        let event = cmd(&mut ed, "wq");
        assert_eq!(event, EngineEvent::WriteQuit);
    }

    #[test]
    fn q_bang_returns_quit_event() {
        let mut ed = Editor::new("hello");
        let event = cmd(&mut ed, "q!");
        assert_eq!(event, EngineEvent::Quit);
    }

    #[test]
    fn substitute_replaces_first_on_line() {
        let mut ed = Editor::new("foo foo foo");
        cmd(&mut ed, "s/foo/bar");
        assert_eq!(ed.lines()[0], "bar foo foo");
    }

    #[test]
    fn substitute_g_flag_replaces_all() {
        let mut ed = Editor::new("foo foo foo");
        cmd(&mut ed, "s/foo/bar/g");
        assert_eq!(ed.lines()[0], "bar bar bar");
    }

    #[test]
    fn percent_substitute_replaces_on_all_lines() {
        let mut ed = Editor::new("foo\nfoo\nfoo");
        cmd(&mut ed, "%s/foo/bar/g");
        assert_eq!(ed.lines(), &["bar", "bar", "bar"]);
    }

    #[test]
    fn esc_in_command_mode_returns_to_normal() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char(':'));
        assert_eq!(ed.mode(), &Mode::Command);
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn track_skill_deduplicates() {
        let mut ed = Editor::new("hello");
        ed.track_skill("hjkl");
        ed.track_skill("hjkl");
        ed.track_skill("w_b_e");
        assert_eq!(ed.skills_used.len(), 2);
        assert!(ed.skills_used.contains(&"hjkl".to_string()));
        assert!(ed.skills_used.contains(&"w_b_e".to_string()));
    }

    #[test]
    fn hjkl_usage_tracked() {
        let mut ed = Editor::new("line one\nline two\n");
        press(&mut ed, KeyCode::Char('j'));
        assert!(ed.skills_used.contains(&"hjkl".to_string()));
    }

    #[test]
    fn dd_tracks_dd_yy_p() {
        let mut ed = Editor::new("line one\nline two\n");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        assert!(ed.skills_used.contains(&"dd_yy_p".to_string()));
    }

    #[test]
    fn substitute_command_tracked() {
        let mut ed = Editor::new("hello world\n");
        cmd(&mut ed, "s/hello/hi");
        assert!(ed.skills_used.contains(&"substitute".to_string()));
    }

    #[test]
    fn global_sub_command_tracked() {
        let mut ed = Editor::new("foo\nfoo\n");
        cmd(&mut ed, "%s/foo/bar/g");
        assert!(ed.skills_used.contains(&"global_sub".to_string()));
    }

    #[test]
    fn r_replaces_char_under_cursor() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('r'));
        press(&mut ed, KeyCode::Char('H'));
        assert_eq!(ed.lines()[0], "Hello");
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn r_at_end_of_line_replaces_last_char() {
        let mut ed = Editor::new("hi");
        // move to column 1 using 'l'
        press(&mut ed, KeyCode::Char('l'));
        press(&mut ed, KeyCode::Char('r'));
        press(&mut ed, KeyCode::Char('!'));
        assert_eq!(ed.lines()[0], "h!");
    }

    #[test]
    fn r_esc_cancels_replace() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('r'));
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.lines()[0], "hello");
        assert_eq!(ed.mode(), &Mode::Normal);
    }

    #[test]
    fn named_register_yank_and_paste() {
        let mut ed = Editor::new("foo\nbar\nbaz");
        // "ayy — yank current line into register 'a'
        press(&mut ed, KeyCode::Char('"'));
        press(&mut ed, KeyCode::Char('a'));
        press(&mut ed, KeyCode::Char('y'));
        press(&mut ed, KeyCode::Char('y'));
        // move to line 3 (baz)
        press(&mut ed, KeyCode::Char('j'));
        press(&mut ed, KeyCode::Char('j'));
        // "ap — paste from register 'a' after line 3
        press(&mut ed, KeyCode::Char('"'));
        press(&mut ed, KeyCode::Char('a'));
        press(&mut ed, KeyCode::Char('p'));
        // "foo" should now appear after "baz"
        assert_eq!(ed.lines()[3], "foo");
    }

    #[test]
    fn named_register_dd_stores_to_reg() {
        let mut ed = Editor::new("foo\nbar\nbaz");
        press(&mut ed, KeyCode::Char('"'));
        press(&mut ed, KeyCode::Char('b'));
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        // "foo" should be deleted
        assert!(!ed.lines().contains(&"foo".to_string()));
        // and stored in named reg 'b'
        assert!(ed.named_regs.contains_key(&'b'));
    }

    #[test]
    fn dot_repeats_x_deletion() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('x')); // delete 'h'
        assert_eq!(ed.lines()[0], "ello");
        press(&mut ed, KeyCode::Char('.')); // repeat: delete 'e'
        assert_eq!(ed.lines()[0], "llo");
    }

    #[test]
    fn dot_repeats_dd() {
        let mut ed = Editor::new("foo\nbar\nbaz");
        press(&mut ed, KeyCode::Char('d'));
        press(&mut ed, KeyCode::Char('d'));
        assert_eq!(ed.lines(), &["bar", "baz"]);
        press(&mut ed, KeyCode::Char('.'));
        assert_eq!(ed.lines(), &["baz"]);
    }

    #[test]
    fn dot_repeats_insert_sequence() {
        let mut ed = Editor::new("__\n__");
        // iHi Esc — insert "Hi" before cursor on line 1
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Char('H'));
        press(&mut ed, KeyCode::Char('i'));
        press(&mut ed, KeyCode::Esc);
        assert_eq!(ed.lines()[0], "Hi__");
        // move to line 2
        press(&mut ed, KeyCode::Char('j'));
        press(&mut ed, KeyCode::Char('0'));
        // dot repeat
        press(&mut ed, KeyCode::Char('.'));
        assert_eq!(ed.lines()[1], "Hi__");
    }

    #[test]
    fn dot_does_nothing_with_no_last_change() {
        let mut ed = Editor::new("hello");
        press(&mut ed, KeyCode::Char('.')); // no last change
        assert_eq!(ed.lines()[0], "hello"); // unchanged
    }

    #[test]
    fn macro_record_and_play() {
        let mut ed = Editor::new("hello\nworld");
        // qq x q — record: delete one char; play on line 2
        press(&mut ed, KeyCode::Char('q'));
        press(&mut ed, KeyCode::Char('q'));
        press(&mut ed, KeyCode::Char('x')); // delete 'h'
        press(&mut ed, KeyCode::Char('q')); // stop recording
        assert_eq!(ed.lines()[0], "ello");
        // move to line 2
        press(&mut ed, KeyCode::Char('j'));
        // @q — play back
        press(&mut ed, KeyCode::Char('@'));
        press(&mut ed, KeyCode::Char('q'));
        assert_eq!(ed.lines()[1], "orld");
    }

    #[test]
    fn macro_at_at_replays_last_macro() {
        let mut ed = Editor::new("aaa\nbbb");
        // Record 'x' into register 'a'
        press(&mut ed, KeyCode::Char('q'));
        press(&mut ed, KeyCode::Char('a'));
        press(&mut ed, KeyCode::Char('x'));
        press(&mut ed, KeyCode::Char('q'));
        // Play @a
        press(&mut ed, KeyCode::Char('@'));
        press(&mut ed, KeyCode::Char('a'));
        assert_eq!(ed.lines()[0], "a");
        // @@ replays the same macro (deletes another 'a')
        press(&mut ed, KeyCode::Char('@'));
        press(&mut ed, KeyCode::Char('@'));
        assert_eq!(ed.lines()[0], "");
    }

    #[test]
    fn macro_stored_in_register() {
        let mut ed = Editor::new("test");
        press(&mut ed, KeyCode::Char('q'));
        press(&mut ed, KeyCode::Char('z'));
        press(&mut ed, KeyCode::Char('x'));
        press(&mut ed, KeyCode::Char('q'));
        assert!(ed.macro_regs.contains_key(&'z'));
        assert_eq!(ed.macro_regs[&'z'].len(), 1);
    }
}
