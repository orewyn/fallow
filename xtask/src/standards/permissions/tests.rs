use super::{Permissions, commands, page, unheld};

fn declared(code: &str) -> Permissions {
    let mut out = Permissions::new();
    assert!(commands::declared(code, &mut out).is_ok());
    out
}

const CODE: &str = r#"
struct Warps;
impl Warps {
    #[orewyn::command("teleport <to:entity>", level = 2, alias = "tp")]
    fn teleport(&self) {}
    #[orewyn::command("trigger <objective:word>")]
    fn trigger(&self) {}
    #[orewyn::command("trigger <objective:word> set <value:int>", level = 2)]
    fn set(&self) {}
}
"#;

#[test]
fn a_command_is_named_after_its_words_and_an_alias_shares_the_name() {
    let page = page(&declared(CODE));
    assert!(
        page.contains("| `fallow:command.teleport` | 2 | `/teleport`, `/tp` |"),
        "{page}"
    );
    assert!(
        page.contains("| `fallow:command.trigger` | everyone | `/trigger` |"),
        "{page}"
    );
}

#[test]
fn a_name_that_is_gone_or_new_is_a_problem() {
    let problems = unheld(
        &declared(CODE),
        "fallow:command.teleport\nfallow:command.warp\n",
    );
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(
        problems
            .iter()
            .any(|p| p.contains("`fallow:command.warp` is no longer"))
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("new permission `fallow:command.trigger`"))
    );
}
