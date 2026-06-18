use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};
use crate::app::App;
use crate::ui::theme;

fn nick_color(nick: &str) -> Color {
    match nick {
        "ghost_r00t"   => theme::PRIMARY,
        "nullbyte"     => theme::SECONDARY,
        "_static_"     => theme::TERTIARY,
        "k3rn3l_p4nic" => Color::Yellow,
        "void*"        => Color::DarkGray,
        _              => theme::TEXT,
    }
}

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    // Outer block: double border titled DARKNET IRC
    let outer_block = Block::default()
        .title("  ▓▒░ DARKNET IRC ░▒▓  ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(theme::PRIMARY))
        .style(Style::default().bg(theme::BACKGROUND));

    let inner_area = outer_block.inner(area);
    frame.render_widget(outer_block, area);

    // Vertical split: body | footer (1 line)
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Fill(1), Constraint::Length(1)])
        .split(inner_area);

    let body_area = vertical[0];
    let footer_area = vertical[1];

    // Horizontal split of body: channel list (26 wide) | message panel
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(26), Constraint::Fill(1)])
        .split(body_area);

    let channel_list_area = horizontal[0];
    let message_area = horizontal[1];

    // --- Channel list panel ---
    let channels = super::irc_data::IRC_CHANNELS;

    let channel_block = Block::default()
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(theme::PRIMARY))
        .style(Style::default().bg(theme::BACKGROUND));

    let channel_inner = channel_block.inner(channel_list_area);
    frame.render_widget(channel_block, channel_list_area);

    let channel_lines: Vec<Line> = channels
        .iter()
        .enumerate()
        .map(|(i, ch)| {
            if i == app.irc_channel {
                Line::from(Span::styled(
                    format!(" ▸ {}", ch.name),
                    Style::default()
                        .fg(theme::PRIMARY)
                        .add_modifier(Modifier::BOLD),
                ))
            } else {
                Line::from(Span::styled(
                    format!("   {}", ch.name),
                    Style::default().fg(theme::DIM),
                ))
            }
        })
        .collect();

    frame.render_widget(
        Paragraph::new(channel_lines)
            .style(Style::default().bg(theme::BACKGROUND)),
        channel_inner,
    );

    // --- Message panel ---
    let selected_channel = channels
        .get(app.irc_channel)
        .unwrap_or(&channels[0]);

    // Build lines: topic + blank + messages
    let mut msg_lines: Vec<Line> = Vec::new();

    // Topic line
    msg_lines.push(Line::from(Span::styled(
        selected_channel.topic,
        Style::default()
            .fg(theme::DIM)
            .add_modifier(Modifier::ITALIC),
    )));

    // Blank line
    msg_lines.push(Line::from(""));

    // Message lines
    for msg in selected_channel.messages.iter() {
        let line = Line::from(vec![
            Span::styled(
                format!("{} ", msg.time),
                Style::default().fg(theme::DIM),
            ),
            Span::styled("<", Style::default().fg(theme::DIM)),
            Span::styled(
                msg.nick,
                Style::default()
                    .fg(nick_color(msg.nick))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("> ", Style::default().fg(theme::DIM)),
            Span::styled(msg.content, Style::default().fg(theme::TEXT)),
        ]);
        msg_lines.push(line);
    }

    frame.render_widget(
        Paragraph::new(msg_lines)
            .scroll((app.irc_scroll as u16, 0))
            .style(Style::default().bg(theme::BACKGROUND)),
        message_area,
    );

    // --- Footer ---
    let footer = Line::from(vec![
        Span::styled("  [ ", Style::default().fg(theme::DIM)),
        Span::styled("j/k", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": scroll  ", Style::default().fg(theme::DIM)),
        Span::styled("Tab", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": channel  ", Style::default().fg(theme::DIM)),
        Span::styled("q", Style::default().fg(theme::SECONDARY).add_modifier(Modifier::BOLD)),
        Span::styled(": back ]", Style::default().fg(theme::DIM)),
    ]);

    frame.render_widget(
        Paragraph::new(footer).style(Style::default().bg(theme::BACKGROUND)),
        footer_area,
    );
}
