use std::fmt;
use anyhow::Result;
use clap_complete::{generate, Shell};
use clap_complete_nushell::Nushell;
use clap::{Parser, Subcommand, CommandFactory, ValueEnum};
use std::io;

use log::info;

/// A local enum that mirrors the log::Level enum and derives the necessary traits.
#[derive(ValueEnum, Clone)]
enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LogLevel::Error => "error",
            LogLevel::Warn  => "warn",
            LogLevel::Info  => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        })
    }
}

/// Shell completions supported by myfirstclap.
/// Flat ValueEnum mirroring clap_complete::Shell variants plus Nushell.
#[derive(ValueEnum, Clone, Debug)]
enum SupportedShells {
    Bash,
    Elvish,
    Fish,
    PowerShell,
    Zsh,
    /// Nushell (via clap_complete_nushell)
    Nushell,
}

impl SupportedShells {
    /// Generate completions for the given shell into stdout.
    fn generate_completions(&self, cmd: &mut clap::Command, bin_name: &str) {
        match self {
            SupportedShells::Nushell => generate(Nushell, cmd, bin_name, &mut io::stdout()),
            other => {
                let shell: Shell = match other {
                    SupportedShells::Bash       => Shell::Bash,
                    SupportedShells::Elvish     => Shell::Elvish,
                    SupportedShells::Fish       => Shell::Fish,
                    SupportedShells::PowerShell => Shell::PowerShell,
                    SupportedShells::Zsh        => Shell::Zsh,
                    SupportedShells::Nushell    => unreachable!(),
                };
                generate(shell, cmd, bin_name, &mut io::stdout());
            }
        }
    }
}

/// Root CLI of myfirstclap.
#[derive(Parser)]
#[command(name = "myfirstclap")]
#[command(version = version::get_vergen_git2_describe())]
pub struct Cli {
    #[arg(long,
        default_value = "info",
        env = "MYFIRSTCLAP_LOG_LEVEL",
        value_enum,
        help = "Set the log verbosity level")]
    log_level: LogLevel,

    #[command(subcommand)]
    command: Commands,
}

/// Supported output formats for the version CLI command.
#[derive(ValueEnum, Clone)]
enum VersionOutputFormat {
    Text,
    Json,
    Full,
}

/// Level 1 subcommands for myfirstclap.
#[derive(Subcommand)]
enum Commands {
    /// A more detailed version command with information from the build.
    Version {
        #[arg(short,
            long,
            default_value = "text",
            value_enum,
            env = "MYFIRSTCLAP_VERSION_OUTPUT",
            help = "Output format in STDOUT.")]
        output: VersionOutputFormat,
        #[arg(long,
            default_value_t = false,
            env = "MYFIRSTCLAP_VERSION_PRETTY",
            help = "Do not pretty print JSON.")]
        no_pretty: bool,
    },
    /// A collection of several trivial servers
    Serve {
        #[command(subcommand)]
        command: ServeCommands,
    },
    /// Completion scripts for various terminals.
    Completion {
        #[arg(short,
            long,
            default_value = "bash",
            value_enum,
            env = "MYFIRSTCLAP_COMPLETION_SHELL",
            help = "Target shell.")]
        shell: SupportedShells,
    },
    /// NOT WORKING YET Generate a man page for this application
    Man {
        #[arg(short, long, default_value = "myfirstclap.1")]
        output: String,
    },
}

/// Level 2 subcommands of serve.
#[derive(Subcommand)]
enum ServeCommands {
    /// Start the Hello server
    Hello {
        /// The hostname to bind to (default: 127.0.0.1)
        #[arg(long,
            env = "MYFIRSTCLAP_SERVE_HELLO_HOSTNAME",
            default_value = "127.0.0.1")]
        hostname: String,

        /// The port to listen on (default: 3000)
        #[arg(short,
            long,
            env = "MYFIRSTCLAP_SERVE_HELLO_PORT",
            default_value_t = 3000)]
        port: u16,
    },
}

/// Main entry point for the CLI application.
///
/// This function parses the command-line arguments, initializes the logging mechanism,
/// and executes the appropriate subcommand based on the user's input. The supported
/// commands include:
///
/// - `Version`: Outputs version information in the specified format (text, json, or full).
/// - `Serve`: Runs a collection of trivial servers, specifically a "Hello" server in this case.
/// - `Completion`: Generates shell completion scripts for various terminals.
/// - `Man`: Generates a man page for the application.
///
/// # Returns
///
/// Returns a `Result` indicating success or failure. Any errors in subcommand execution
/// will be propagated upwards.
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    // Initialize logging at the requested level without mutating the environment.
    pretty_env_logger::formatted_timed_builder()
        .filter_level(match cli.log_level {
            LogLevel::Error => log::LevelFilter::Error,
            LogLevel::Warn  => log::LevelFilter::Warn,
            LogLevel::Info  => log::LevelFilter::Info,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Trace => log::LevelFilter::Trace,
        })
        .init();

    match cli.command {
        Commands::Version { output, no_pretty } => {
            let fmt = match output {
                VersionOutputFormat::Text => version::OutputFormat::Text,
                VersionOutputFormat::Json => version::OutputFormat::Json,
                VersionOutputFormat::Full => version::OutputFormat::Full,
            };
            version::run(fmt, !no_pretty)?;
        }
        Commands::Serve { command } => match command {
            ServeCommands::Hello { hostname, port } => serve::hello::run(&hostname, port)?,
        },
        Commands::Completion { shell } => {
            let mut cmd = Cli::command();
            shell.generate_completions(&mut cmd, "myfirstclap");
        }
        Commands::Man { output } => {
            info!("Man page feature is not ready yet. The man page file {} was not generated.", output);
        }
    }
    Ok(())
}
