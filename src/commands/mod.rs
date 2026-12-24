mod devices;
mod shell;

use crate::cli::Command;

pub fn run(command: Command) -> Result<(), String> {
    match command {
        Command::Version => {
            println!("CarsonADB {}", env!("CARGO_PKG_VERSION"));
            println!("ADB packet framing: implemented");
            println!("USB transport: not implemented");
            println!("ADB authentication: not implemented");
            println!("Shell service: not implemented");
            Ok(())
        }
        Command::Devices => devices::run(),
        Command::Shell { command } => shell::run(&command),
    }
}
