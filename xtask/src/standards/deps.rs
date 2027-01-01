//! A dependency is stated once, in `[workspace.dependencies]`, and every crate
//! takes it with `workspace = true`. A version written in a crate drifts from
//! the others and can compile a dependency twice. Path dependencies between
//! members may be written directly.

use std::collections::BTreeSet;

use toml::{Table, Value};

const SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// One problem for each dependency of `member` that states its own source.
pub(super) fn problems(member: &str, manifest: &Table) -> Vec<String> {
    all(manifest)
        .filter(|(_, spec)| !is_shared(spec))
        .map(|(name, _)| {
            format!(
                "{member}: take {name} from [workspace.dependencies] with `{name}.workspace = true`"
            )
        })
        .collect()
}

/// Every dependency of a manifest, of any kind and for any target.
pub(super) fn all(manifest: &Table) -> impl Iterator<Item = (&String, &Value)> {
    let targets = manifest
        .get("target")
        .and_then(Value::as_table)
        .into_iter()
        .flat_map(Table::iter)
        .filter_map(|(_, target)| target.as_table());
    std::iter::once(manifest)
        .chain(targets)
        .flat_map(|table| SECTIONS.iter().filter_map(|s| table.get(*s)?.as_table()))
        .flat_map(Table::iter)
}

/// The crate under which every member takes `orewyn-sdk`.
const SDK: &str = "orewyn";

/// One problem for each test build of the SDK that lacks a feature which a member
/// asks of it. Cargo compiles the instance of the test harness again for each set
/// of features, so a narrow set makes the tests of that package build it anew.
pub(super) fn test_features(manifests: &[(String, Table)]) -> Vec<String> {
    let asked: BTreeSet<&str> = manifests
        .iter()
        .flat_map(|(_, manifest)| all(manifest))
        .filter(|(name, _)| name.as_str() == SDK)
        .flat_map(|(_, spec)| features(spec))
        .collect();
    manifests
        .iter()
        .filter_map(|(member, manifest)| {
            let of_tests = manifest.get("dev-dependencies")?.get(SDK)?;
            let has: BTreeSet<&str> = features(of_tests).collect();
            (has.contains("test") && !asked.is_subset(&has)).then(|| {
                let all: Vec<String> = asked.iter().map(|f| format!("\"{f}\"")).collect();
                format!(
                    "{member}: one feature set of {SDK} for every test build: in \
                     [dev-dependencies] write features = [{}]",
                    all.join(", ")
                )
            })
        })
        .collect()
}

fn features(spec: &Value) -> impl Iterator<Item = &str> {
    let listed = spec.get("features").and_then(Value::as_array);
    listed.into_iter().flatten().filter_map(Value::as_str)
}

fn is_shared(spec: &Value) -> bool {
    spec.get("workspace").and_then(Value::as_bool) == Some(true) || spec.get("path").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(manifest: &str) -> usize {
        problems("a", &toml::from_str(manifest).unwrap()).len()
    }

    #[test]
    fn workspace_and_path_dependencies_pass() {
        assert_eq!(
            found("[dependencies]\nserde.workspace = true\nb = { path = \"../b\" }"),
            0
        );
    }

    #[test]
    fn a_test_build_asks_for_every_feature_that_a_member_asks_for() {
        let member = |name: &str, of_tests: &str| {
            let manifest = format!(
                "[dependencies]\norewyn = {{ features = [\"{name}-plugin\"] }}\n\
                 [dev-dependencies]\norewyn = {{ features = [{of_tests}] }}"
            );
            (name.to_owned(), toml::from_str(&manifest).unwrap())
        };
        let every = "\"block-plugin\", \"world-plugin\", \"test\"";
        let full = [member("block", every), member("world", every)];
        assert!(test_features(&full).is_empty());
        let narrow = [member("block", every), member("world", "\"test\"")];
        let found = test_features(&narrow);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("world:"), "{found:?}");
    }

    #[test]
    fn a_version_in_a_crate_is_a_problem() {
        assert_eq!(found("[dependencies]\nserde = \"1\""), 1);
        assert_eq!(found("[dev-dependencies]\nserde = { version = \"1\" }"), 1);
        assert_eq!(
            found("[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\""),
            1
        );
    }
}
