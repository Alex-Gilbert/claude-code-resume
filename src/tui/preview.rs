use crate::index::SearchIndex;
use crate::types::MessageRef;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub fn render(
    f: &mut Frame,
    area: Rect,
    index: &SearchIndex,
    msg_ref: &MessageRef,
    _match_indices: &[u32],
    scroll: u16,
    query: &str,
) {
    let msg = index.get_message(msg_ref);
    let conv = index.get_conversation(msg_ref.conversation_idx);

    let mut lines: Vec<Line> = Vec::new();

    // Header: project name + cwd.
    lines.push(Line::from(vec![
        Span::styled(
            conv.project_name.to_string(),
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}", conv.cwd),
            Style::default().fg(Color::DarkGray),
        ),
    ]));
    lines.push(Line::from(""));

    let highlight_style = Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD);

    // User message with search term highlighting.
    lines.push(Line::from(Span::styled(
        "\u{25b6} You:",
        Style::default()
            .fg(Color::Blue)
            .add_modifier(Modifier::BOLD),
    )));
    let user_style = Style::default().fg(Color::White);
    for text_line in msg.text.lines() {
        lines.push(highlight_line(text_line, query, user_style, highlight_style));
    }

    lines.push(Line::from(""));

    // Assistant reply with search term highlighting.
    if !msg.reply.is_empty() {
        lines.push(Line::from(Span::styled(
            "\u{25b6} Claude:",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )));
        let reply_style = Style::default().fg(Color::Rgb(120, 124, 153));
        for text_line in msg.reply.lines() {
            lines.push(highlight_line(text_line, query, reply_style, highlight_style));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" Preview ")
        .title_bottom(Line::from(
            Span::styled(" ctrl-u/d ", Style::default().fg(Color::DarkGray)),
        ));

    let preview = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0));

    f.render_widget(preview, area);
}

/// Highlight occurrences of each query word (case-insensitive) in a line of text.
fn highlight_line(
    text: &str,
    query: &str,
    base_style: Style,
    highlight_style: Style,
) -> Line<'static> {
    if query.trim().is_empty() {
        return Line::from(Span::styled(text.to_string(), base_style));
    }

    let words: Vec<String> = query
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .collect();

    if words.is_empty() {
        return Line::from(Span::styled(text.to_string(), base_style));
    }

    // Work at character level for Unicode correctness.
    let text_chars: Vec<char> = text.chars().collect();
    let lower_chars: Vec<char> = text_chars
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();

    let mut highlighted = vec![false; text_chars.len()];

    for word in &words {
        let word_chars: Vec<char> = word.chars().collect();
        if word_chars.is_empty() {
            continue;
        }
        for i in 0..text_chars.len().saturating_sub(word_chars.len().saturating_sub(1)) {
            let matches = word_chars
                .iter()
                .enumerate()
                .all(|(j, wc)| i + j < lower_chars.len() && lower_chars[i + j] == *wc);
            if matches {
                for j in 0..word_chars.len() {
                    if i + j < highlighted.len() {
                        highlighted[i + j] = true;
                    }
                }
            }
        }
    }

    // Build spans from consecutive runs of same highlight state.
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut current_hl = false;
    let mut current = String::new();

    for (i, &ch) in text_chars.iter().enumerate() {
        let is_hl = highlighted[i];
        if is_hl != current_hl && !current.is_empty() {
            let style = if current_hl {
                highlight_style
            } else {
                base_style
            };
            spans.push(Span::styled(std::mem::take(&mut current), style));
        }
        current_hl = is_hl;
        current.push(ch);
    }

    if !current.is_empty() {
        let style = if current_hl {
            highlight_style
        } else {
            base_style
        };
        spans.push(Span::styled(current, style));
    }

    if spans.is_empty() {
        Line::from(Span::styled(text.to_string(), base_style))
    } else {
        Line::from(spans)
    }
}
