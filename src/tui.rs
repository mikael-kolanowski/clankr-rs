use std::io;
use std::path::PathBuf;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::palette::tailwind::SLATE;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use ratatui_textarea::TextArea;

/// State for the terminal user interface.
pub struct App<'a> {
    /// ID of the session to resume, if one was given on the command line.
    session: Option<String>,

    /// Config override, if one was given on the command line.
    config: Option<PathBuf>,

    textarea: TextArea<'a>,

    messages: Vec<String>,

    should_quit: bool,
}

impl<'a> App<'a> {
    pub fn new(session: Option<String>, config: Option<PathBuf>) -> Self {
        Self {
            session,
            config,
            textarea: TextArea::default(),
            messages: Vec::new(),
            should_quit: false,
        }
    }

    /// Runs the event loop until the user quits, restoring the terminal on exit.
    pub fn run(self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut app = self;
        while !app.should_quit {
            terminal.draw(|frame| app.draw(frame))?;
            app.handle_event(event::read()?)?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let [main, editor, footer] = Layout::vertical([
            Constraint::Min(0),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(frame.area())[..] else {
            return;
        };

        let block = Block::bordered().title(" clankr ").border_style(SLATE.c700);

        let lines: Vec<Line<'_>> = self
            .messages
            .iter()
            .map(|message| Line::from(vec![Span::styled(message, Style::default())]))
            .collect();
        let text = Text::from(lines);

        frame.render_widget(Paragraph::new(text).block(block).centered(), main);
        frame.render_widget(&self.editor(), editor);
        frame.render_widget(self.footer(), footer);
    }

    fn editor(&self) -> TextArea<'a> {
        let mut textarea = self.textarea.clone();
        textarea.set_block(Block::bordered().title(" editor ").border_style(SLATE.c700));
        textarea
    }

    fn footer(&self) -> Line<'static> {
        let key = Style::new().fg(SLATE.c300).add_modifier(Modifier::BOLD);
        let hint = Style::new().fg(SLATE.c400);
        let separator = Span::styled(" │ ", hint);

        // Each item is a list of spans; separators are inserted between items.
        let mut items = vec![vec![Span::styled(" q ", key), Span::styled(" quit", hint)]];

        if let Some(session) = &self.session {
            items.push(vec![
                Span::styled(" session: ", hint),
                Span::styled(session.clone(), key),
            ]);
        }
        if let Some(config) = &self.config {
            items.push(vec![
                Span::styled(" config: ", hint),
                Span::styled(config.display().to_string(), key),
            ]);
        }

        let mut spans = Vec::new();
        for item in items {
            if !spans.is_empty() {
                spans.push(separator.clone());
            }
            spans.extend(item);
        }

        Line::from(spans).centered()
    }

    fn handle_event(&mut self, event: Event) -> io::Result<()> {
        if let Event::Key(key) = event
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.should_quit = true;
                }
                KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {
                    self.textarea.input(key);
                }
                KeyCode::Enter => {
                    self.submit_message();
                }
               KeyCode::Esc => self.should_quit = true,
                _ => {
                    self.textarea.input(key);
                }
            }
        }
        Ok(())
    }

    fn submit_message(&mut self) {
        let lines = self.textarea.lines();
        self.messages.push(lines.join("\n"));

        self.textarea.clear();
    }
}
