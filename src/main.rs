mod cli;
mod commands;
mod protocol;
mod transport;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();

    if let Err(error) = commands::run(cli.command) {
        eprintln!("carsonadb: error: {error}");
        std::process::exit(1);
    }
}
