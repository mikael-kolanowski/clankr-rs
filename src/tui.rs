use std::io;
use std::path::PathBuf;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::palette::tailwind::{GREEN, SLATE};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};

/// State for the terminal user interface.
pub struct App {
    /// ID of the session to resume, if one was given on the command line.
    session: Option<String>,

    /// Config override, if one was given on the command line.
    config: Option<PathBuf>,

    should_quit: bool,
}

impl App {
    pub fn new(session: Option<String>, config: Option<PathBuf>) -> Self {
        Self {
            session,
            config,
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
        let [main, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).split(frame.area())[..]
        else {
            return;
        };

        let block = Block::bordered().title(" clankr ").border_style(SLATE.c700);

        let greeting = Line::from("Hello, world!")
            .centered()
            .style(Style::new().fg(GREEN.c400).add_modifier(Modifier::BOLD));

        frame.render_widget(Paragraph::new(greeting).block(block).centered(), main);
        frame.render_widget(self.footer(), footer);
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
                KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
                _ => {}
            }
        }
        Ok(())
    }
}
