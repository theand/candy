mod browse;
mod cli;
mod inspect;
mod launcher;
mod terminal;
use clap::Parser;

// Filenames and diagnostics are terminal text. Preserve the original path for I/O.
fn display_text(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { '\u{fffd}' } else { c })
        .collect()
}

fn main() {
    if let Err(error) = cli::run(cli::Cli::parse()) {
        eprintln!("candy: {}", display_text(&format!("{error:#}")));
        std::process::exit(1);
    }
}
