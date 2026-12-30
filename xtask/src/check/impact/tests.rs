use super::*;

/// `core` ← `plugin`; a test of `reader` loads `core`; a test of `far` loads `plugin`.
fn members() -> Vec<Member> {
    [
        ("core", ""),
        ("plugin", "core"),
        ("reader", ""),
        ("far", ""),
    ]
    .map(|(name, dep)| Member {
        name: name.to_owned(),
        dir: format!("plugins/{name}/"),
        deps: [dep.to_owned()].into(),
        lib: true,
    })
    .into()
}

fn files() -> TestFiles {
    let file = |path: &str, text: &str| (path.to_owned(), text.to_owned());
    [
        ("reader", vec![file("it/main.rs", ".sibling(\"core\")")]),
        ("far", vec![file("it/main.rs", ".sibling(\"plugin\")")]),
        (
            "core",
            vec![
                file("it/main.rs", "mod helpers;\nmod day;"),
                file("it/day.rs", "use crate::helpers::watched;"),
            ],
        ),
    ]
    .map(|(name, files)| (name.to_owned(), files))
    .into()
}

/// The selected packages, each with its modules when not every test runs.
fn selected(changed: &[&str]) -> Vec<String> {
    let members = members();
    tested(changed, &members, &files())
        .iter()
        .map(|t| match &t.modules {
            None => t.member.name.clone(),
            Some(modules) => {
                let modules: Vec<&str> = modules.iter().map(String::as_str).collect();
                format!("{}:{}", t.member.name, modules.join(","))
            }
        })
        .collect()
}

#[test]
fn a_package_runs_with_its_dependents_and_those_that_load_one() {
    let all = ["core", "plugin", "reader", "far"];
    assert_eq!(selected(&["plugins/core/src/lib.rs"]), all);
    assert_eq!(selected(&["plugins/plugin/orewyn.toml"]), ["plugin", "far"]);
}

#[test]
fn a_test_module_runs_alone_and_a_shared_one_runs_its_package() {
    assert_eq!(selected(&["plugins/core/tests/it/day.rs"]), ["core:day"]);
    assert_eq!(selected(&["plugins/core/tests/it/helpers.rs"]), ["core"]);
    assert_eq!(selected(&["plugins/core/tests/it/main.rs"]), ["core"]);
    assert_eq!(selected(&["plugins/core/tests/vanilla/a.txt"]), ["core"]);
}

#[test]
fn documents_run_nothing_and_an_unknown_path_runs_everything() {
    assert!(selected(&["docs/guides/a.md", "plugins/core/README.md"]).is_empty());
    assert_eq!(selected(&["Cargo.lock"]).len(), 4);
}
