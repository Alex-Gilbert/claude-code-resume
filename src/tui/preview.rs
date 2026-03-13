use crate::index::SearchIndex;
use crate::types::MessageRef;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub fn render(
    f: &mut Frame,
    area: Rect,
    index: &SearchIndex,
    msg_ref: &MessageRef,
    _match_indices: &[u32],
    scroll: u16,
) {
    let msg = index.get_message(msg_ref);
    let conv = index.get_conversation(msg_ref.conversation_idx);

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(vec![
        Span::styled(
            format!("{}", conv.project_name),
            Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}", conv.cwd),
            Style::default().fg(Color::DarkGray),
        ),
    ]));
    lines.push(Line::from(""));

    lines.push(Line::from(Span::styled(
        "▶ You:",
        Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
    )));
    for text_line in msg.text.lines() {
        lines.push(Line::from(Span::styled(
            text_line.to_string(),
            Style::default().fg(Color::White),
        )));
    }

    lines.push(Line::from(""));

    if !msg.reply.is_empty() {
        lines.push(Line::from(Span::styled(
            "▶ Claude:",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )));
        for text_line in msg.reply.lines() {
            lines.push(Line::from(Span::styled(
                text_line.to_string(),
                Style::default().fg(Color::Rgb(120, 124, 153)),
            )));
        }
    }

    let preview = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Preview "),
        )
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0));

    f.render_widget(preview, area);
}
