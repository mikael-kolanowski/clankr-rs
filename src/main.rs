use std::io;
use std::path::PathBuf;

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
    ratatui::run(|terminal| app.run(terminal))
}
