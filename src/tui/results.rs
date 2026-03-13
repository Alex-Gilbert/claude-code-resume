use crate::index::SearchIndex;
use crate::types::MessageRef;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem};
use ratatui::Frame;

pub fn render(
    f: &mut Frame,
    area: Rect,
    index: &SearchIndex,
    results: &[(MessageRef, Vec<u32>)],
    selected: usize,
) {
    let mut items: Vec<ListItem> = Vec::new();
    let mut current_conv_idx: Option<usize> = None;
    let mut visual_selected: usize = 0;

    for (ri, (msg_ref, match_indices)) in results.iter().enumerate() {
        if current_conv_idx != Some(msg_ref.conversation_idx) {
            current_conv_idx = Some(msg_ref.conversation_idx);
            let conv = index.get_conversation(msg_ref.conversation_idx);
            let date = chrono_lite_format(conv.timestamp);
            let header = format!("── {} ({}) ──", conv.project_name, date);
            items.push(ListItem::new(Line::from(Span::styled(
                header,
                Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD),
            ))));
        }

        if ri == selected {
            visual_selected = items.len();
        }

        let msg = index.get_message(msg_ref);
        let truncated: String = msg.text.chars().take(80).collect();
        let prefix = format!(" {:>2}: ", msg.index);

        let mut spans = vec![Span::styled(prefix, Style::default().fg(Color::Magenta))];

        let match_set: std::collections::HashSet<u32> = match_indices.iter().copied().collect();

        for (ci, ch) in truncated.chars().enumerate() {
            let style = if match_set.contains(&(ci as u32)) {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(ch.to_string(), style));
        }

        let is_selected = ri == selected;
        let mut item = ListItem::new(Line::from(spans));
        if is_selected {
            item = item.style(Style::default().bg(Color::Rgb(40, 52, 87)).fg(Color::White));
        }
        items.push(item);
    }

    let visible_height = area.height.saturating_sub(2) as usize;
    let offset = if visual_selected >= visible_height {
        visual_selected - visible_height + 1
    } else {
        0
    };

    let list = List::new(items.into_iter().skip(offset).collect::<Vec<_>>())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Results "),
        );

    f.render_widget(list, area);
}

fn chrono_lite_format(timestamp: u64) -> String {
    let secs = timestamp as i64;
    let days = secs / 86400;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;

    let (_year, month, day) = unix_days_to_date(days as i32);
    format!("{:02}/{:02} {:02}:{:02}", month, day, hours, minutes)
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
