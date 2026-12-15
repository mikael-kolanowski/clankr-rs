use std::path::PathBuf;
use clap::{Parser};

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

fn main() {
    let cli = Cli::parse();

    if let Some(session) = cli.session.as_deref() {
        println!("session arg: {session}");
    }

    if let Some(config) = cli.config.as_deref() {
        println!("config arg: {}", config.display());
    }
    println!("Hello, world!");
}
