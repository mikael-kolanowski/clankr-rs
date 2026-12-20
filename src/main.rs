use std::io;
use std::path::PathBuf;
use ratatui::crossterm::{
    execute,
    event::{KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags},
};

use clap::Parser;

use crate::tui::App;

mod tui;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// ID of the session to resume
    #[arg(long)]
    session: Option<String>,

    /// Config override
    #[arg(long)]
    config: Option<PathBuf>,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    let app = App::new(cli.session, cli.config);
    ratatui::run(|terminal| {
        let _ = execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
            )
        );
        let res = app.run(terminal);
        let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
        res
    })
}
