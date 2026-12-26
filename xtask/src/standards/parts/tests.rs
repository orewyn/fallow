use super::*;

const DOC: &str = "| Plugin | ID | Holds | Needs |\n|---|---|---|---|\n\
    | `fallow` | all of the below | Every part | |\n\
    | `fallow-fire` | `fallow:fire` | Fire | |\n\
    | `fallow-loot` | `fallow:loot` | Loot | `fallow-fire` |\n";

fn member(name: &str, dir: &str, deps: &[&str]) -> Member {
    Member {
        name: name.to_owned(),
        dir: dir.to_owned(),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        lib: true,
    }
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
    let mut problems = Vec::new();
    layout(&needs(DOC), &members, &mut problems);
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
    let problems = |members: &[Member]| {
        let mut problems = Vec::new();
        layout(&needs(DOC), members, &mut problems);
        problems
    };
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
    let mut problems = Vec::new();
    dependencies(&needs(DOC), &members, &mut problems);
    assert_eq!(problems.len(), 1, "{problems:?}");
}

#[test]
fn a_shared_crate_does_not_depend_on_a_plugin() {
    let members = [
        member("fallow-shared", "crates/fallow-shared/", &["fallow-fire"]),
        member("fallow-fire", "plugins/fallow-fire/", &[]),
    ];
    let mut problems = Vec::new();
    dependencies(&needs(DOC), &members, &mut problems);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("shared crate"), "{problems:?}");
}

#[test]
fn the_package_of_all_parts_has_their_tables_and_no_others() {
    let part =
        |id: &str, version: &str| format!("[[plugin]]\nid = \"{id}\"\nversion = \"{version}\"\n");
    let manifests = [
        ("a".to_owned(), part("fallow:a", "1")),
        ("b".to_owned(), part("fallow:b", "1")),
    ];
    let manifests = BTreeMap::from(manifests);
    let problems = |all: String| {
        let mut problems = Vec::new();
        union(&manifests, &all, &mut problems).unwrap();
        problems
    };
    assert!(problems(part("fallow:b", "1") + &part("fallow:a", "1")).is_empty());
    assert!(problems(part("fallow:a", "1"))[0].contains("add the table of fallow:b"));
    assert!(problems(part("fallow:a", "2") + &part("fallow:b", "1"))[0].contains("differs"));
    let more = part("fallow:a", "1") + &part("fallow:b", "1") + &part("fallow:c", "1");
    assert!(problems(more)[0].contains("fallow:c"));
}

#[test]
fn every_table_of_the_package_of_all_parts_requests_what_every_part_requests() {
    let asks = "[plugin.permissions]\nrequest = [\"host:vanilla-data/read\"]\n";
    let part = |id: &str| format!("[[plugin]]\nid = \"{id}\"\n");
    let manifests = BTreeMap::from([
        ("a".to_owned(), part("fallow:a") + asks),
        ("b".to_owned(), part("fallow:b")),
    ]);
    let problems = |all: String| {
        let mut problems = Vec::new();
        union(&manifests, &all, &mut problems).unwrap();
        problems
    };
    let both = part("fallow:a") + asks + &part("fallow:b") + asks;
    assert!(problems(both).is_empty());
    let one = part("fallow:a") + asks + &part("fallow:b");
    assert!(problems(one)[0].contains("fallow:b must request"));
}

#[test]
fn the_package_of_all_parts_includes_each_plugin() {
    let mut problems = Vec::new();
    let lib = "#[path = \"../../fallow-fire/src/plugin.rs\"]\nmod fire;";
    included(&needs(DOC), lib, &mut problems);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("fallow-loot"), "{problems:?}");
}
