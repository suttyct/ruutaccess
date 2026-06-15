use ratatui::{
    buffer::Buffer as TuiBuffer,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, StatefulWidget, Widget},
};
use super::{Editor, Mode};
use crate::ui::theme;

pub struct EditorWidget;

impl StatefulWidget for EditorWidget {
    type State = Editor;

    fn render(self, area: Rect, buf: &mut TuiBuffer, editor: &mut Editor) {
        // Fill background
        Block::default()
            .style(Style::default().bg(theme::BACKGROUND))
            .render(area, buf);

        // Layout: filename header (1) | content (fill) | statusbar (1)
        let chunks = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area);

        // Filename header
        let filename_line = Line::from(vec![
            Span::styled("◈ ", Style::default().fg(theme::PRIMARY)),
            Span::styled(
                "editor",
                Style::default()
                    .fg(theme::PINK)
                    .add_modifier(Modifier::BOLD),
            ),
        ]);
        Paragraph::new(filename_line).render(chunks[0], buf);

        // Content with cursor highlight
        let content_height = chunks[1].height as usize;
        let (cursor_row, cursor_col) = editor.cursor();
        let scroll_offset = if cursor_row >= content_height {
            cursor_row - content_height + 1
        } else {
            0
        };

        let visible_lines: Vec<Line> = editor
            .lines()
            .iter()
            .enumerate()
            .skip(scroll_offset)
            .take(content_height)
            .map(|(line_idx, line)| {
                let line_num = Span::styled(
                    format!("{:02} ", line_idx + 1),
                    Style::default().fg(theme::TERTIARY),
                );
                if line_idx == cursor_row {
                    let chars: Vec<char> = line.chars().collect();
                    let col = cursor_col.min(chars.len().saturating_sub(1));
                    let before: String = chars[..col].iter().collect();
                    let cursor_ch = chars.get(col).copied().unwrap_or(' ');
                    let after: String = if col + 1 <= chars.len() {
                        chars[col + 1..].iter().collect()
                    } else {
                        String::new()
                    };
                    Line::from(vec![
                        line_num,
                        Span::styled(before, Style::default().fg(theme::TEXT)),
                        Span::styled(
                            cursor_ch.to_string(),
                            Style::default()
                                .bg(theme::PRIMARY)
                                .fg(theme::BACKGROUND)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(after, Style::default().fg(theme::TEXT)),
                    ])
                } else {
                    Line::from(vec![
                        line_num,
                        Span::styled(line.clone(), Style::default().fg(theme::TEXT)),
                    ])
                }
            })
            .collect();

        Paragraph::new(visible_lines)
            .style(Style::default().bg(theme::BACKGROUND))
            .render(chunks[1], buf);

        // Statusbar
        let status_line = if editor.mode() == &Mode::Command {
            Line::from(vec![Span::styled(
                format!(":{}", editor.cmd_buf()),
                Style::default().fg(theme::SECONDARY),
            )])
        } else {
            Line::from(vec![
                Span::styled(
                    format!("-- {} --  ", editor.mode().display_name()),
                    Style::default()
                        .fg(theme::SECONDARY)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{},{}", cursor_row + 1, cursor_col + 1),
                    Style::default().fg(theme::DIM),
                ),
                if !editor.status().is_empty() {
                    Span::styled(
                        format!("  {}", editor.status()),
                        Style::default().fg(theme::SUCCESS),
                    )
                } else {
                    Span::raw("")
                },
            ])
        };
        Paragraph::new(status_line)
            .style(Style::default().bg(theme::BACKGROUND))
            .render(chunks[2], buf);
    }
}
