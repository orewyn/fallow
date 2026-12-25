use std::collections::BTreeMap;

use super::*;

struct Checkout(BTreeMap<&'static str, &'static str>);

impl Files for Checkout {
    fn text(&self, path: &str) -> String {
        self.0.get(path).map_or_else(String::new, |&t| t.to_owned())
    }

    fn under(&self, dir: &str) -> Vec<String> {
        let paths = self.0.keys().filter(|p| p.starts_with(dir));
        paths.map(|&p| p.to_owned()).collect()
    }

    fn exists(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
}

fn run(changed: &[&str]) -> Tests {
    let members = [("core", true), ("server", false)].map(|(name, lib)| Member {
        name: name.to_owned(),
        dir: format!("crates/{name}/"),
        lib,
        ..Member::default()
    });
    let files = Checkout(BTreeMap::from([
        ("crates/core/src/a/b.rs", "/// ```\n/// ```\nfn b() {}"),
        ("crates/core/tests/it/main.rs", "mod chat; mod common;"),
        (
            "crates/core/tests/it/chat.rs",
            "#[test] fn t() { common::join() }",
        ),
        ("crates/core/tests/it/world.rs", "#[test] fn t() {}"),
        ("crates/core/tests/it/common.rs", "pub fn join() {}"),
    ]));
    select(changed, &members, &files)
}

fn filters(changed: &[&str]) -> Vec<String> {
    run(changed).filters.into_iter().map(|f| f.1).collect()
}

#[test]
fn a_source_file_selects_only_its_module() {
    let tests = run(&["crates/core/src/a/b.rs"]);
    assert_eq!(
        filters(&["crates/core/src/a/b.rs"]),
        [r"(package(core) & kind(lib) & test(/^a::b::(\w*tests\w*::|[^:]+$)/))"]
    );
    assert_eq!(
        tests.targets,
        BTreeSet::from([("core".to_owned(), "--lib".to_owned())])
    );
    assert_eq!(tests.docs.len(), 1);
}

#[test]
fn a_root_file_does_not_select_the_whole_crate() {
    assert_eq!(
        filters(&["crates/core/src/lib.rs"]),
        [r"(package(core) & kind(lib) & test(/^(\w*tests\w*::|[^:]+$)/))"]
    );
}

#[test]
fn a_test_file_selects_its_module() {
    assert_eq!(
        filters(&["crates/core/tests/it/world.rs"]),
        ["(package(core) & binary(it) & test(/^world::/))"]
    );
}

#[test]
fn a_helper_selects_the_modules_that_use_it() {
    assert_eq!(
        filters(&["crates/core/tests/it/common.rs"]),
        ["(package(core) & binary(it) & test(/^chat::/))"]
    );
}

#[test]
fn a_crate_without_a_library_tests_its_binary() {
    let tests = run(&["crates/server/src/main.rs"]);
    assert_eq!(
        tests.targets,
        BTreeSet::from([("server".to_owned(), "--bin=server".to_owned())])
    );
}

#[test]
fn manifests_lock_files_documents_and_unknown_paths_select_no_test() {
    let changed = [
        "Cargo.lock",
        "Cargo.toml",
        "crates/core/Cargo.toml",
        "README.md",
        "assets/unknown.bin",
    ];
    assert_eq!(run(&changed), Tests::default());
}
