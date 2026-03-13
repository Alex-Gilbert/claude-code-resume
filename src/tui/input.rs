use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

pub fn render(f: &mut Frame, area: Rect, query: &str, cursor_pos: usize) {
    let display = format!("> {}", query);
    let input = Paragraph::new(display)
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Blue))
                .title(" ccr "),
        );
    f.render_widget(input, area);
    f.set_cursor_position((area.x + 3 + cursor_pos as u16, area.y + 1));
}
