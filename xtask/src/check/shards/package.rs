//! What is built and run as one: a selected plugin, with the environment that
//! `cargo orewyn test` gives it, or every crate that is no plugin. Those are
//! built together, as the full check does, because a crate alone can lack a
//! feature of the SDK that another one turns on.

use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::super::impact::Tested;
use super::super::suite::is_plugin;
use super::orewyn_build::{self, Env};
use super::plan::Test;
use super::times::Times;
use crate::sdk;
use crate::workspace::Member;

/// The name of the crates that are no plugin, in the shards and the archives.
const CRATES: &str = "crates";

pub(super) struct Package {
    pub(super) name: String,
    /// The libraries whose doc tests run.
    pub(super) doc_tests: Vec<String>,
    /// The packages that are built.
    packages: Vec<String>,
    plugin: bool,
    /// The nextest filter of the selected tests.
    filter: String,
    env: Env,
}

/// Builds every plugin package when a plugin is tested, and says how to build
/// and run the selected tests.
pub(super) fn build(root: &Path, members: &[Member], tested: &[Tested]) -> Result<Vec<Package>> {
    let (plugins, others): (Vec<&Tested>, Vec<&Tested>) =
        tested.iter().partition(|t| is_plugin(root, t.member));
    let mut packages = Vec::new();
    if !plugins.is_empty() {
        sdk::vanilla_data(root)?;
        let data = sdk::sdk_checkout(root)?.join("data/vanilla");
        let built = orewyn_build::run(root)?;
        let dir = root.join("target/orewyn");
        packages.extend(plugins.iter().map(|t| plugin(t, &built, &dir, &data)));
    }
    if !others.is_empty() {
        let all = members.iter().filter(|m| !is_plugin(root, m));
        packages.push(crates(all, &others));
    }
    Ok(packages)
}

fn plugin(tested: &Tested, built: &[(String, Env)], dir: &Path, data: &Path) -> Package {
    let name = tested.member.name.clone();
    let built = built.iter().find(|(package, _)| *package == name);
    let mut env = built.map(|(_, env)| env.clone()).unwrap_or_default();
    let wasm = dir.join(format!("{name}.wasm"));
    let runtime = [
        ("OREWYN_PACKAGE", wasm.as_path()),
        ("OREWYN_PACKAGE_DIR", dir),
        ("OREWYN_DATA_DIR", data),
    ];
    env.extend(runtime.map(|(name, path)| (name.to_owned(), path.display().to_string())));
    let doc_tests = tested.member.lib && tested.modules.is_none();
    Package {
        doc_tests: doc_tests.then(|| name.clone()).into_iter().collect(),
        packages: vec![name.clone()],
        filter: filter(tested),
        name,
        plugin: true,
        env,
    }
}

/// Every crate that is no plugin, running the tests of the `selected` ones.
fn crates<'a>(all: impl Iterator<Item = &'a Member>, selected: &[&Tested]) -> Package {
    let all: Vec<&Member> = all.collect();
    let filters: Vec<String> = selected
        .iter()
        .map(|t| format!("(package(={}) & ({}))", t.member.name, filter(t)))
        .collect();
    let libraries = all.iter().filter(|m| m.lib);
    Package {
        name: CRATES.to_owned(),
        doc_tests: libraries.map(|m| m.name.clone()).collect(),
        packages: all.iter().map(|m| m.name.clone()).collect(),
        plugin: false,
        filter: filters.join(" | "),
        env: Vec::new(),
    }
}

fn filter(tested: &Tested) -> String {
    let Some(modules) = &tested.modules else {
        return "all()".to_owned();
    };
    let modules: Vec<String> = modules.iter().map(|m| format!("test(/^{m}::/)")).collect();
    format!("kind(test) & ({})", modules.join(" | "))
}

impl Package {
    /// A plugin is built as `cargo orewyn test` builds it, the rest with every feature.
    pub(super) fn features(&self) -> Option<&'static str> {
        (!self.plugin).then_some("--all-features")
    }

    fn nextest<'a>(&'a self, command: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
        let mut args = vec!["nextest", command];
        args.extend(self.packages.iter().flat_map(|p| ["-p", p.as_str()]));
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
