//! `/function` and `/return` on the functions of a world's data pack.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, typed};

const FUNCTIONS: [(&str, &str); 6] = [
    ("one", "say one\nreturn 7\nsay not"),
    ("fail", "return fail\nsay not"),
    ("over", "return run function t:one\nsay not"),
    ("greet", "$say hello $(who)"),
    ("calls", "function t:greet {who:\"Bob\"}\nsay after"),
    ("outer", "function t:over\nsay done"),
];

/// [`alice`] in a world with [`FUNCTIONS`].
fn pack() -> Scenario {
    FUNCTIONS.iter().fold(alice(), |scenario, (name, text)| {
        scenario.data_pack(&format!("data/t/function/{name}.mcfunction"), *text)
    })
}

#[test]
fn functions_run_and_return_with_vanillas_answers() {
    let lines = [
        "function t:one",
        "function t:fail",
        "function t:over",
        "function t:calls",
        "function t:outer",
        "function t:gone",
    ];
    typed(pack(), 5, &lines).steps(60).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "Function t:one returned 7",
                "Function t:fail returned 0",
                "Function t:over returned 7",
                "hello Bob",
                "after",
                "done",
                "Unknown function 't:gone'",
            ],
        );
        assert!(!said.contains("not"), "{said}");
    });
}
