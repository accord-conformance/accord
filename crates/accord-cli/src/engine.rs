//! Reads `engine.toml`, and builds and probes the engine (SPEC §5, §6).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use accord_core::{Format, validate_toml};
use accord_runner::{Engine, normalize_extension};
use serde::Deserialize;

use crate::git::checkout;
use crate::{Result, at};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub name: String,
    source: Source,
    run: Run,
    probe: Probe,
}

#[derive(Debug, Deserialize)]
struct Source {
    build: Option<Build>,
}

#[derive(Debug, Deserialize)]
struct Build {
    repo: String,
    rev: String,
    script: String,
}

#[derive(Debug, Deserialize)]
struct Run {
    binary: String,
    #[serde(default)]
    args: Vec<String>,
    ini_flag: String,
    cgi: Option<String>,
    phpdbg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Probe {
    extensions: String,
    version: Option<String>,
    extension_dir: Option<String>,
}

/// A probed engine and how a result file describes it.
pub struct Ready {
    pub engine: Engine,
    pub version: String,
    /// Of the program file.
    pub digest: String,
}

impl Config {
    pub fn read(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path).map_err(at(path))?;
        validate_toml(Format::Engine, &text)
            .map_err(|e| format!("{}: {}", path.display(), e.join("; ")))?;
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Builds the engine in `cache`, unless that revision is already there, and returns
    /// its program. The script runs in the source directory and installs into `$ACCORD_OUT`.
    pub fn build(&self, path: &Path, cache: &Path, corpus_commit: &str) -> Result<PathBuf> {
        let Some(build) = &self.source.build else {
            return Err(format!("{}: engines from an image are not supported yet", path.display()));
        };
        let rev = if build.rev == "corpus" { corpus_commit } else { &build.rev };
        let dir = cache.join(&self.name).join(rev);
        let binary = dir.join("out").join(&self.run.binary);
        if binary.is_file() {
            return Ok(binary);
        }
        let source = dir.join("src");
        checkout(&source, &build.repo, rev)?;
        let script = path.parent().unwrap_or(Path::new(".")).join(&build.script);
        let script = script.canonicalize().map_err(at(&script))?;
        let out = dir.canonicalize().map_err(at(&dir))?.join("out");
        eprintln!("building {} {rev}", self.name);
        let status = Command::new(&script)
            .current_dir(&source)
            .env("ACCORD_OUT", &out)
            .stdin(Stdio::null())
            // Standard output is for the result.
            .stdout(std::io::stderr())
            .status()
            .map_err(at(&script))?;
        let others = [&self.run.cgi, &self.run.phpdbg].into_iter().flatten();
        let mut programs =
            [&self.run.binary].into_iter().chain(others).map(|p| dir.join("out").join(p));
        if let Some(missing) = programs.find(|p| !status.success() || !p.is_file()) {
            return Err(format!(
                "{} did not build {} ({status})",
                script.display(),
                missing.display()
            ));
        }
        Ok(binary)
    }

    pub fn probe(&self, binary: &Path) -> Result<Ready> {
        let binary = binary.canonicalize().map_err(at(binary))?;
        // A probe names the program first, as in `php -m`.
        let probe = |command: &str| output(&binary, command.split_whitespace().skip(1));
        let extensions = probe(&self.probe.extensions)?;
        let version = probe(self.probe.version.as_deref().unwrap_or("php -v"))?;
        // `PHP 8.6.1 (cli) (built: …)`: the rest differs from build to build.
        let version = version.lines().next().unwrap_or_default();
        let version = version.split(" (").next().unwrap_or_default().trim();
        let extension_dir = self.probe.extension_dir.as_deref().map(probe).transpose()?;
        // The other programs are at the same place next to this one, also if `--binary` gave it.
        let depth = Path::new(&self.run.binary).components().count();
        let root = binary.ancestors().nth(depth).unwrap_or(Path::new("/"));
        let program =
            |name: &Option<String>| name.as_ref().map(|n| root.join(n)).filter(|p| p.is_file());
        let (cgi, phpdbg) = (program(&self.run.cgi), program(&self.run.phpdbg));
        let sum = output(Path::new("sha256sum"), [&binary])?;
        let digest = sum.trim_start_matches('\\').split_whitespace().next().unwrap_or_default();
        Ok(Ready {
            engine: Engine {
                binary,
                cgi,
                phpdbg,
                args: self.run.args.clone(),
                ini_flag: self.run.ini_flag.clone(),
                extensions: loaded_extensions(&extensions),
                extension_dir: extension_dir.map(|dir| dir.trim().into()),
            },
            version: if version.is_empty() { "unknown".to_owned() } else { version.to_owned() },
            digest: format!("sha256:{digest}"),
        })
    }
}

/// Reads `php -m` output.
fn loaded_extensions(listing: &str) -> BTreeSet<String> {
    let names = listing.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('['));
    names.map(normalize_extension).collect()
}

fn output<S: AsRef<std::ffi::OsStr>>(
    program: &Path,
    args: impl IntoIterator<Item = S>,
) -> Result<String> {
    let output =
        Command::new(program).args(args).stdin(Stdio::null()).output().map_err(at(program))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{} failed ({}): {}", program.display(), output.status, stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_extension_list() {
        let listing = "[PHP Modules]\nCore\nPDO\nZend OPcache\n\n[Zend Modules]\nZend OPcache\n";
        assert_eq!(
            loaded_extensions(listing).into_iter().collect::<Vec<_>>(),
            ["core", "opcache", "pdo"]
        );
    }
}
