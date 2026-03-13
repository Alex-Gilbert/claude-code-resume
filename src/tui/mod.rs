mod input;
mod preview;
mod results;

use crate::index::SearchIndex;
use crate::output::format_resume_command;
use crate::types::MessageRef;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::Terminal;
use std::io;

pub struct App {
    index: SearchIndex,
    query: String,
    cursor_pos: usize,
    results: Vec<(MessageRef, Vec<u32>)>,
    selected: usize,
    preview_scroll: u16,
    should_quit: bool,
    selected_result: Option<(String, String)>, // (cwd, session_id)
}

impl App {
    pub fn new(index: SearchIndex, initial_query: Option<String>) -> Self {
        let query = initial_query.unwrap_or_default();
        let results = index.search(&query);
        let cursor_pos = query.chars().count();
        Self {
            index,
            query,
            cursor_pos,
            results,
            selected: 0,
            preview_scroll: 0,
            should_quit: false,
            selected_result: None,
        }
    }

    fn update_results(&mut self) {
        self.results = self.index.search(&self.query);
        self.selected = 0;
        self.preview_scroll = 0;
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            // Quit
            (_, KeyCode::Esc) => self.should_quit = true,
            (KeyModifiers::CONTROL, KeyCode::Char('c')) => self.should_quit = true,

            // Navigate
            (KeyModifiers::CONTROL, KeyCode::Char('n')) | (_, KeyCode::Down) => {
                if !self.results.is_empty() {
                    self.selected = (self.selected + 1).min(self.results.len() - 1);
                    self.preview_scroll = 0;
                }
            }
            (KeyModifiers::CONTROL, KeyCode::Char('p')) | (_, KeyCode::Up) => {
                self.selected = self.selected.saturating_sub(1);
                self.preview_scroll = 0;
            }

            // Scroll preview
            (KeyModifiers::CONTROL, KeyCode::Char('d')) => {
                self.preview_scroll = self.preview_scroll.saturating_add(5);
            }
            (KeyModifiers::CONTROL, KeyCode::Char('u')) => {
                self.preview_scroll = self.preview_scroll.saturating_sub(5);
            }

            // Accept
            (_, KeyCode::Enter) | (KeyModifiers::CONTROL, KeyCode::Char('y')) => {
                if let Some((msg_ref, _)) = self.results.get(self.selected) {
                    let conv = self.index.get_conversation(msg_ref.conversation_idx);
                    self.selected_result =
                        Some((conv.cwd.clone(), conv.session_id.clone()));
                }
                self.should_quit = true;
            }

            // Typing
            (_, KeyCode::Char(c))
                if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
            {
                let byte_pos = self
                    .query
                    .char_indices()
                    .nth(self.cursor_pos)
                    .map(|(i, _)| i)
                    .unwrap_or(self.query.len());
                self.query.insert(byte_pos, c);
                self.cursor_pos += 1;
                self.update_results();
            }
            (_, KeyCode::Backspace) => {
                if self.cursor_pos > 0 {
                    self.cursor_pos -= 1;
                    let byte_pos = self
                        .query
                        .char_indices()
                        .nth(self.cursor_pos)
                        .map(|(i, _)| i)
                        .unwrap_or(self.query.len());
                    self.query.remove(byte_pos);
                    self.update_results();
                }
            }

            _ => {}
        }
    }
}

pub fn run(index: SearchIndex, initial_query: Option<String>) -> io::Result<Option<String>> {
    terminal::enable_raw_mode()?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(index, initial_query);

    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(1),
                    Constraint::Length(1),
                ])
                .split(f.area());

            input::render(f, chunks[0], &app.query, app.cursor_pos);

            let main_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
                .split(chunks[1]);

            results::render(f, main_chunks[0], &app.index, &app.results, app.selected);

            if let Some((msg_ref, indices)) = app.results.get(app.selected) {
                preview::render(
                    f,
                    main_chunks[1],
                    &app.index,
                    msg_ref,
                    indices,
                    app.preview_scroll,
                    &app.query,
                );
            }

            let status_line = if app.results.is_empty() {
                Line::from(Span::styled(
                    " no matches",
                    Style::default().fg(Color::White),
                ))
            } else if let Some((msg_ref, _)) = app.results.get(app.selected) {
                let conv = app.index.get_conversation(msg_ref.conversation_idx);
                let sep =
                    || Span::styled(" \u{2502} ", Style::default().fg(Color::Rgb(80, 80, 80)));
                Line::from(vec![
                    Span::styled(
                        format!(" {}/{}", app.selected + 1, app.results.len()),
                        Style::default().fg(Color::White),
                    ),
                    sep(),
                    Span::styled(
                        conv.project_name.clone(),
                        Style::default().fg(Color::Blue),
                    ),
                    sep(),
                    Span::styled(
                        conv.cwd.clone(),
                        Style::default().fg(Color::Rgb(160, 160, 160)),
                    ),
                    sep(),
                    Span::styled(
                        "\u{23ce} resume",
                        Style::default().fg(Color::Green),
                    ),
                ])
            } else {
                Line::from("")
            };
            let status_widget = ratatui::widgets::Paragraph::new(status_line).style(
                ratatui::style::Style::default()
                    .bg(ratatui::style::Color::Rgb(30, 30, 46)),
            );
            f.render_widget(status_widget, chunks[2]);
        })?;

        if app.should_quit {
            break;
        }

        if event::poll(std::time::Duration::from_millis(50))?
            && let Event::Key(key) = event::read()?
        {
            app.handle_key(key);
        }
    }

    terminal::disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    if app.selected_result.is_some() {
        eprintln!("\x1b[1;34mResuming conversation...\x1b[0m");
    }

    Ok(app.selected_result.map(|(cwd, sid)| format_resume_command(&cwd, &sid)))
}
