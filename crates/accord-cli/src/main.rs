mod classification;
mod classify;
mod compare;
mod corpus_update;
mod engine;
mod expect;
mod git;
mod php_src;
mod results;
mod run;
mod test_env;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

type Result<T> = std::result::Result<T, String>;

/// Neutral conformance harness for PHP engines.
#[derive(Parser)]
#[command(name = "accord", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the corpus on one engine and write a result file
    Run(run::Args),
    /// Show per-test differences between two result files
    Compare(compare::Args),
    /// Update expected.toml from result files, or check them against it
    Expect(expect::Args),
    /// List tests that may be zend-artifact, or check the reviewed verdicts
    Classify(classify::Args),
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
    let result = match Cli::parse().command {
        Command::Run(args) => run::run(&args),
        Command::CorpusUpdate(args) => corpus_update::run(&args),
        Command::Compare(args) => compare::run(&args),
        Command::Expect(args) => expect::run(&args),
        Command::Classify(args) => classify::run(&args),
        Command::Report(_) => return planned("report", "M5"),
    };
    match result {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn planned(name: &str, milestone: &str) -> ExitCode {
    eprintln!("error: `accord {name}` is not implemented yet; it is planned for {milestone}");
    ExitCode::from(2)
}

fn at(path: &Path) -> impl Fn(std::io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}
