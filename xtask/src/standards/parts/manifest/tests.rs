use super::*;

/// A part's manifest with its header.
fn part(tables: &str) -> String {
    format!("# The plugin of a part.\n\n{tables}")
}

#[test]
fn every_table_asks_for_what_every_part_asks_for_and_keeps_the_rest() {
    let parts = [
        part(
            "[[plugin]]\nid = \"fallow:a\"\n\n[plugin.permissions]\n\
             request = [\"host:b\"]\n\n# Why.\n[plugin.limits]\nmemory-mib = 1\n",
        ),
        part("[[plugin]]\nid = \"fallow:c\"\n\n[plugin.limits]\nmemory-mib = 2\n"),
        part(
            "[[plugin]]\nid = \"fallow:d\"\n\n[plugin.permissions]\n\
             optional = []\n\n[[plugin]]\nid = \"fallow:e\"\n\n[plugin.permissions]\n\
             request = [\n    \"host:a\",\n]\n",
        ),
    ];
    let request = "[plugin.permissions]\nrequest = [\n    \"host:a\",\n    \"host:b\",\n]";
    let want = format!(
        "{HEADER}\n\
         [[plugin]]\nid = \"fallow:a\"\n\n{request}\n\n# Why.\n[plugin.limits]\nmemory-mib = 1\n\n\
         [[plugin]]\nid = \"fallow:c\"\n\n{request}\n\n[plugin.limits]\nmemory-mib = 2\n\n\
         [[plugin]]\nid = \"fallow:d\"\n\n{request}\noptional = []\n\n\
         [[plugin]]\nid = \"fallow:e\"\n\n{request}\n"
    );
    assert_eq!(join(&parts).unwrap(), want);
}
