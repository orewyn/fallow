use super::*;

const DOC: &str = "| Plugin | ID | Holds | Needs |\n|---|---|---|---|\n\
    | `fallow` | all of the below | Every part | |\n\
    | `fallow-fire` | `fallow:fire` | Fire | |\n\
    | `fallow-loot` | `fallow:loot` | Loot | `fallow-fire` |\n\n\
    | `plugins/fallow-loot` | `fallow-loot` | Its folder |\n";

fn member(name: &str, dir: &str, deps: &[&str]) -> Member {
    Member {
        name: name.to_owned(),
        dir: dir.to_owned(),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        lib: true,
    }
}

/// The problems that `check` reports.
fn found(check: impl FnOnce(&mut Vec<String>)) -> Vec<String> {
    let mut problems = Vec::new();
    check(&mut problems);
    problems
}

#[test]
fn the_parts_table_gives_what_each_part_needs() {
    let needs = needs(DOC);
    assert_eq!(
        needs.keys().collect::<Vec<_>>(),
        ["fallow-fire", "fallow-loot"]
    );
    assert!(needs["fallow-fire"].is_empty());
    assert!(needs["fallow-loot"].contains("fallow-fire"));
}

#[test]
fn a_part_without_its_package_or_its_row_is_a_problem() {
    let members = [
        member("fallow-fire", "plugins/fallow-fire/", &[]),
        member("fallow-new", "plugins/fallow-new/", &[]),
    ];
    let problems = found(|p| layout(&needs(DOC), &members, p));
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].contains("plugins/fallow-loot/"), "{problems:?}");
    assert!(problems[1].contains("fallow-new"), "{problems:?}");
}

#[test]
fn a_crate_is_only_for_code_that_two_plugins_share() {
    let mut members = vec![
        member("fallow-shared", "crates/fallow-shared/", &[]),
        member("fallow-fire", "plugins/fallow-fire/", &["fallow-shared"]),
        member("fallow-loot", "plugins/fallow-loot/", &[]),
        member("fallow", "plugins/fallow/", &["fallow-shared"]),
    ];
    let problems = |members: &[Member]| found(|p| layout(&needs(DOC), members, p));
    assert!(problems(&members)[0].contains("crates/fallow-shared"));
    members[2].deps.insert("fallow-shared".to_owned());
    assert!(problems(&members).is_empty());
}

#[test]
fn a_part_needs_only_what_its_row_lists() {
    let members = [
        member("fallow-loot", "plugins/fallow-loot/", &["fallow-fire"]),
        member("fallow-fire", "plugins/fallow-fire/", &["fallow-loot"]),
        member("fallow", "plugins/fallow/", &["fallow-fire", "fallow-loot"]),
    ];
    let problems = found(|p| dependencies(&needs(DOC), &members, p));
    assert_eq!(problems.len(), 1, "{problems:?}");
}

#[test]
fn a_shared_crate_does_not_depend_on_a_plugin() {
    let members = [
        member("fallow-shared", "crates/fallow-shared/", &["fallow-fire"]),
        member("fallow-fire", "plugins/fallow-fire/", &[]),
    ];
    let problems = found(|p| dependencies(&needs(DOC), &members, p));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("shared crate"), "{problems:?}");
}

#[test]
fn the_package_of_all_parts_includes_each_plugin() {
    let lib = "#[path = \"../../fallow-fire/src/plugin.rs\"]\nmod fire;";
    let problems = found(|p| included(&needs(DOC), lib, p));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("fallow-loot"), "{problems:?}");
}
