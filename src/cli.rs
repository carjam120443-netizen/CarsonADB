use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "carsonadb",
    version,
    about = "An experimental ADB-compatible Android device client",
    long_about = "CarsonADB is a Rust implementation of an ADB host client. It communicates with Android's existing adbd service; it does not provide root access."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show client and protocol implementation status.
    Version,

    /// List Android devices visible to CarsonADB.
    Devices,

    /// Open an ADB shell on a connected device.
    Shell {
        /// Optional command to execute after the shell service is implemented.
        #[arg(trailing_var_arg = true, num_args = 0..)]
        command: Vec<String>,
    },
}
