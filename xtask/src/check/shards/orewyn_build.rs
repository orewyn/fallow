//! `cargo orewyn build`, and the environment that it names for each package.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

/// The environment of one command, by name.
pub(super) type Env = Vec<(String, String)>;

/// Runs `cargo orewyn build` and gives, for each package, the environment that
/// it names for the cargo build of that package. The tests need the same one.
pub(super) fn run(root: &Path) -> Result<Vec<(String, Env)>> {
    eprintln!("check: every plugin package");
    let mut child = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["orewyn", "build"])
        .stderr(Stdio::piped())
        .spawn()
        .context("running cargo orewyn build")?;
    let log = child.stderr.take().context("the log of the build")?;
    let mut built = Vec::new();
    for line in BufReader::new(log).lines() {
        let line = line?;
        eprintln!("{line}");
        built.extend(build_line(&line));
    }
    ensure!(child.wait()?.success(), "cargo orewyn build failed");
    ensure!(!built.is_empty(), "cargo orewyn build named no cargo build");
    Ok(built)
}

/// The package and environment of a line such as
/// `+ OREWYN_BASE_WORLD=world-plugin cargo build --target t -p name`.
fn build_line(line: &str) -> Option<(String, Env)> {
    let (env, args) = line.strip_prefix("+ ")?.split_once("cargo build ")?;
    let mut words = args.split_whitespace();
    words.find(|w| *w == "-p")?;
    let env = env
        .split_whitespace()
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    Some((words.next()?.to_owned(), env))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_the_build_gives_the_environment_of_its_package() {
        let line = "+ OREWYN_BINDINGS=/t/b OREWYN_BASE_WORLD=block-plugin cargo build \
                    --target wasm32-wasip2 -p fallow-mobs --target-dir /t";
        let env = [
            ("OREWYN_BINDINGS", "/t/b"),
            ("OREWYN_BASE_WORLD", "block-plugin"),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()));
        assert_eq!(
            build_line(line),
            Some(("fallow-mobs".to_owned(), env.into()))
        );
        assert_eq!(
            build_line("+  cargo build -p a"),
            Some(("a".to_owned(), Vec::new()))
        );
        assert_eq!(build_line("   Compiling a"), None);
    }
}
