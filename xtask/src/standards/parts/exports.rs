//! A package of several plugins is one component. `orewyn::export!` names each plugin;
//! without it the package builds, but has no entry and none of its plugins starts. The
//! component holds the imports of every plugin, so each asks for the same permissions: the
//! instance refuses a plugin whose component imports what it did not ask for.

use std::collections::BTreeSet;

use toml::Value;

use super::requested;

/// What is wrong with the package in `dir`, with the tables `plugins` and the `lib.rs`
/// `source`. A package of one plugin needs no list: its macro exports it.
pub(super) fn problems<'a>(
    dir: &str,
    plugins: impl ExactSizeIterator<Item = &'a Value>,
    source: &str,
) -> Vec<String> {
    let count = plugins.len();
    if count < 2 {
        return Vec::new();
    }
    let mut problems = Vec::new();
    let named = source
        .split_once("\norewyn::export!(")
        .and_then(|(_, rest)| rest.split_once(");"))
        .map_or(0, |(list, _)| {
            list.split(',')
                .filter(|name| !name.trim().is_empty())
                .count()
        });
    if named != count {
        problems.push(format!(
            "{dir}src/lib.rs: `orewyn::export!` names {named} plugins and orewyn.toml has \
             {count}: name each, or none of them starts"
        ));
    }
    if plugins.map(requested).collect::<BTreeSet<_>>().len() > 1 {
        problems.push(format!(
            "{dir}orewyn.toml: each plugin must request the permissions of all of them, as \
             they are one component"
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use toml::Table;

    use super::problems;

    fn found(tables: &str, source: &str) -> usize {
        let manifest: Table = toml::from_str(tables).unwrap();
        let plugins = manifest["plugin"].as_array().unwrap();
        problems("x/", plugins.iter(), source).len()
    }

    fn table(request: &str) -> String {
        format!("[[plugin]]\n[plugin.permissions]\nrequest = [{request}]\n")
    }

    const BOTH: &str = "mod a;\norewyn::export!(\n    a::One,\n    a::Two,\n);\n";

    #[test]
    fn a_package_of_several_plugins_names_each() {
        let two = table("\"a\"").repeat(2);
        assert_eq!(found(&two, BOTH), 0);
        assert_eq!(found(&table("\"a\""), "mod a;\n"), 0);
        assert_eq!(found(&two, "mod a;\n"), 1);
        assert_eq!(found(&two, "//! Call orewyn::export!(a, b);\n"), 1);
        assert_eq!(found(&two.repeat(2), BOTH), 1);
    }

    #[test]
    fn its_plugins_request_the_same() {
        let differ = table("\"a\"") + &table("\"b\"");
        assert_eq!(found(&differ, BOTH), 1);
    }
}
