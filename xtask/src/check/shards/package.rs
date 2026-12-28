//! One selected package, and the environment that its tests are built and run
//! with: the one that `cargo orewyn test` gives a plugin.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::super::impact::Tested;
use super::super::suite::is_plugin;
use super::plan::Test;
use super::times::Times;
use crate::sdk;

/// The environment of one command, by name.
type Env = Vec<(String, String)>;

pub(super) struct Package {
    pub(super) name: String,
    /// Whether its doc tests run: it has a library and every test of it runs.
    pub(super) doc_tests: bool,
    plugin: bool,
    /// The nextest filter of its selected tests.
    filter: String,
    env: Env,
}

/// Builds every plugin package when a plugin is tested, and says how to build
/// and run the tests of each selected package.
pub(super) fn build(root: &Path, tested: &[Tested]) -> Result<Vec<Package>> {
    let plugins = tested.iter().any(|t| is_plugin(root, t.member));
    let (built, data) = if plugins {
        sdk::vanilla_data(root)?;
        let data = sdk::sdk_checkout(root)?.join("data/vanilla");
        (orewyn_build(root)?, Some(data.display().to_string()))
    } else {
        (Vec::new(), None)
    };
    let dir = root.join("target/orewyn");
    let package = |t: &Tested| {
        let name = t.member.name.clone();
        let plugin = is_plugin(root, t.member);
        let built = built.iter().find(|(package, _)| *package == name);
        let mut env = built.map(|(_, env)| env.clone()).unwrap_or_default();
        if let Some(data) = data.as_ref().filter(|_| plugin) {
            let wasm = dir.join(format!("{name}.wasm")).display().to_string();
            env.push(("OREWYN_PACKAGE".to_owned(), wasm));
            env.push(("OREWYN_PACKAGE_DIR".to_owned(), dir.display().to_string()));
            env.push(("OREWYN_DATA_DIR".to_owned(), data.clone()));
        }
        Package {
            doc_tests: t.member.lib && t.modules.is_none(),
            filter: filter(t),
            name,
            plugin,
            env,
        }
    };
    Ok(tested.iter().map(package).collect())
}

fn filter(tested: &Tested) -> String {
    let Some(modules) = &tested.modules else {
        return "all()".to_owned();
    };
    let modules: Vec<String> = modules.iter().map(|m| format!("test(/^{m}::/)")).collect();
    format!("kind(test) & ({})", modules.join(" | "))
}

/// Runs `cargo orewyn build` and gives, for each package, the environment that
/// it names for the cargo build of that package. The tests need the same one.
fn orewyn_build(root: &Path) -> Result<Vec<(String, Env)>> {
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

impl Package {
    /// A plugin is built as `cargo orewyn test` builds it, the rest with every feature.
    pub(super) fn features(&self) -> Option<&'static str> {
        (!self.plugin).then_some("--all-features")
    }

    fn nextest<'a>(&'a self, command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
        let mut args = vec!["nextest", command, "-p", self.name.as_str()];
        args.extend(self.features());
        args.extend(rest);
        args
    }

    fn command(&self, root: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(root)
            .args(args)
            .envs(self.env.iter().map(|(name, value)| (name, value)));
        command
    }

    pub(super) fn cargo_env(&self, root: &Path, what: &str, args: &[&str]) -> Result<()> {
        eprintln!("check: {what} of {}", self.name);
        let status = self.command(root, args).status()?;
        ensure!(status.success(), "check failed: {what} of {}", self.name);
        Ok(())
    }

    /// The selected tests that are not ignored.
    pub(super) fn tests(&self, root: &Path, times: &Times) -> Result<Vec<Test>> {
        let rest = ["-E", &self.filter, "--message-format", "json"];
        let output = self
            .command(root, &self.nextest("list", &rest))
            .stderr(Stdio::inherit())
            .output()
            .context("listing the tests")?;
        ensure!(
            output.status.success(),
            "cargo nextest list of {} failed",
            self.name
        );
        let list = serde_json::from_slice(&output.stdout).context("reading the list of nextest")?;
        listed(&self.name, &list, times)
    }

    pub(super) fn run(&self, root: &Path) -> Result<()> {
        let rest = ["--no-tests=pass", "-E", &self.filter];
        self.cargo_env(root, "tests", &self.nextest("run", &rest))
    }

    /// Writes `<name>.tar.zst`, the built tests, into `out`.
    pub(super) fn archive(&self, root: &Path, out: &Path) -> Result<()> {
        let file = out.join(format!("{}.tar.zst", self.name));
        let file = file.display().to_string();
        let args = self.nextest("archive", &["--archive-file", &file]);
        self.cargo_env(root, "archive of the tests", &args)
    }
}

/// The tests of a list of nextest that match its filter and are not ignored.
fn listed(package: &str, list: &Value, times: &Times) -> Result<Vec<Test>> {
    let suites = list.get("rust-suites").and_then(Value::as_object);
    let suites = suites.context("the list of nextest has no suites")?;
    let mut tests = Vec::new();
    for (binary, suite) in suites {
        let cases = suite.get("testcases").and_then(Value::as_object);
        for (name, case) in cases.into_iter().flatten() {
            let matches = case.pointer("/filter-match/status") == Some(&Value::from("matches"));
            if matches && case.get("ignored") != Some(&Value::Bool(true)) {
                tests.push(Test {
                    cost: times.of(binary, name),
                    package: package.to_owned(),
                    binary: binary.clone(),
                    name: name.clone(),
                });
            }
        }
    }
    Ok(tests)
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

    #[test]
    fn only_tests_that_match_and_are_not_ignored_are_planned() {
        let case = |status: &str, ignored: bool| serde_json::json!({ "ignored": ignored, "filter-match": { "status": status } });
        let list = serde_json::json!({ "rust-suites": { "a::it": { "testcases": {
            "m::runs": case("matches", false),
            "m::ignored": case("matches", true),
            "m::other": case("mismatch", false),
        } } } });
        let tests = listed("a", &list, &Times::default());
        let names = tests.map(|t| t.into_iter().map(|t| t.name).collect::<Vec<_>>());
        assert_eq!(names.ok(), Some(vec!["m::runs".to_owned()]));
    }
}
