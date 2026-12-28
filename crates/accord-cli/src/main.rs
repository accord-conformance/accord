mod corpus_update;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Neutral conformance harness for PHP engines.
#[derive(Parser)]
#[command(name = "accord", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the corpus on one engine and write a result file (planned for M1)
    Run(Planned),
    /// Show per-test differences between two result files (planned for M2)
    Compare(Planned),
    /// Create or update expected.toml from a result file (planned for M2)
    Expect(Planned),
    /// List heuristic zend-artifact candidates (planned for M3)
    Classify(Planned),
    /// Build the static site from result files (planned for M5)
    Report(Planned),
    /// Check for a new php-src release and list its new and changed tests
    CorpusUpdate(corpus_update::Args),
}

/// Accepts any arguments, so that a planned command says that it is planned.
#[derive(clap::Args)]
struct Planned {
    #[arg(hide = true, trailing_var_arg = true, allow_hyphen_values = true)]
    _args: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let (name, milestone) = match Cli::parse().command {
        Command::CorpusUpdate(args) => {
            return match corpus_update::run(&args) {
                Ok(message) => {
                    println!("{message}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            };
        }
        Command::Run(_) => ("run", "M1"),
        Command::Compare(_) => ("compare", "M2"),
        Command::Expect(_) => ("expect", "M2"),
        Command::Classify(_) => ("classify", "M3"),
        Command::Report(_) => ("report", "M5"),
    };
    eprintln!("error: `accord {name}` is not implemented yet; it is planned for {milestone}");
    ExitCode::from(2)
}
