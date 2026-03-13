use crate::index::SearchIndex;
use crate::types::MessageRef;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, List, ListItem};
use ratatui::Frame;
use std::collections::{HashMap, HashSet};

pub fn render(
    f: &mut Frame,
    area: Rect,
    index: &SearchIndex,
    results: &[(MessageRef, Vec<u32>)],
    selected: usize,
) {
    // Pre-compute match counts per conversation.
    let mut conv_counts: HashMap<usize, usize> = HashMap::new();
    for (msg_ref, _) in results {
        *conv_counts.entry(msg_ref.conversation_idx).or_insert(0) += 1;
    }

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Available width for message text: area minus borders, prefix (" N: "), and margin.
    let max_text_width = (area.width as usize).saturating_sub(8);

    let mut items: Vec<ListItem> = Vec::new();
    let mut current_conv_idx: Option<usize> = None;
    let mut visual_selected: usize = 0;

    for (ri, (msg_ref, match_indices)) in results.iter().enumerate() {
        // Conversation header.
        if current_conv_idx != Some(msg_ref.conversation_idx) {
            current_conv_idx = Some(msg_ref.conversation_idx);
            let conv = index.get_conversation(msg_ref.conversation_idx);
            let time = relative_time(conv.timestamp, now);
            let count = conv_counts.get(&msg_ref.conversation_idx).copied().unwrap_or(0);
            let header = format!("── {} ({}) \u{00b7} {} ──", conv.project_name, time, count);
            items.push(ListItem::new(Line::from(Span::styled(
                header,
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            ))));
        }

        if ri == selected {
            visual_selected = items.len();
        }

        let msg = index.get_message(msg_ref);
        // Single-line: collapse newlines.
        let text_chars: Vec<char> = msg.text.replace('\n', " ").chars().collect();
        let total = text_chars.len();
        let prefix = format!(" {:>2}: ", msg.index);

        // Center the visible window on the first match.
        let first_match = match_indices.iter().min().copied().unwrap_or(0) as usize;
        let (window_start, window_end) = if total <= max_text_width {
            (0, total)
        } else {
            let half = max_text_width / 2;
            let start = if first_match <= half {
                0
            } else if first_match + half >= total {
                total.saturating_sub(max_text_width)
            } else {
                first_match.saturating_sub(half)
            };
            (start, (start + max_text_width).min(total))
        };

        let has_prefix_ellipsis = window_start > 0;
        let has_suffix_ellipsis = window_end < total;

        // Dim unmatched text when there's a query so highlights pop.
        let base_style = if match_indices.is_empty() {
            Style::default().fg(Color::White)
        } else {
            Style::default().fg(Color::Rgb(100, 100, 120))
        };
        let highlight_style = Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD);
        let match_set: HashSet<u32> = match_indices.iter().copied().collect();

        let mut spans = vec![Span::styled(prefix, Style::default().fg(Color::Magenta))];

        if has_prefix_ellipsis {
            spans.push(Span::styled("\u{2026}", Style::default().fg(Color::DarkGray)));
        }

        for (i, &ch) in text_chars.iter().enumerate().take(window_end).skip(window_start) {
            let style = if match_set.contains(&(i as u32)) {
                highlight_style
            } else {
                base_style
            };
            spans.push(Span::styled(ch.to_string(), style));
        }

        if has_suffix_ellipsis {
            spans.push(Span::styled("\u{2026}", Style::default().fg(Color::DarkGray)));
        }

        let mut item = ListItem::new(Line::from(spans));
        if ri == selected {
            item = item.style(Style::default().bg(Color::Rgb(40, 52, 87)));
        }
        items.push(item);
    }

    let visible_height = area.height.saturating_sub(2) as usize;
    let offset = if visual_selected >= visible_height {
        visual_selected - visible_height + 1
    } else {
        0
    };

    let has_more_below = items.len() > offset + visible_height;
    let has_more_above = offset > 0;

    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" Results ");

    if has_more_below {
        block = block.title_bottom(
            Line::from(Span::styled(
                " \u{25bc} ",
                Style::default().fg(Color::DarkGray),
            ))
            .alignment(Alignment::Right),
        );
    }
    if has_more_above {
        block = block.title(
            Line::from(Span::styled(
                " \u{25b2} ",
                Style::default().fg(Color::DarkGray),
            ))
            .alignment(Alignment::Right),
        );
    }

    let list = List::new(items.into_iter().skip(offset).collect::<Vec<_>>()).block(block);

    f.render_widget(list, area);
}

fn relative_time(timestamp: u64, now: u64) -> String {
    let diff = now.saturating_sub(timestamp);

    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 86400 * 2 {
        "yesterday".to_string()
    } else if diff < 86400 * 7 {
        format!("{}d ago", diff / 86400)
    } else if diff < 86400 * 30 {
        format!("{}w ago", diff / (86400 * 7))
    } else {
        // Fall back to absolute date.
        let secs = timestamp as i64;
        let days = secs / 86400;
        let (_year, month, day) = unix_days_to_date(days as i32);
        format!("{:02}/{:02}", month, day)
    }
}

fn unix_days_to_date(days: i32) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i32 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
