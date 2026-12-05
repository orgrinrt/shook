//! `async`, `miss` and `budget` are base keys: the rows of two fronts in one
//! manifest carry them, each checked against its own front's declaration.

#[path = "common/checked.rs"]
mod checked;
mod common;
#[path = "common/declared.rs"]
mod declared;
#[path = "common/front.rs"]
mod front;
#[path = "common/stack.rs"]
mod stack;

use checked::checked;
use declared::GIT;
use front::{CLAUDE, first_row, read};
use notko::{Maybe, Outcome};
use shook_schema::Miss;

const MANIFEST: &str = "name = \"m\"\n\n\
    [[git.pre-commit]]\nname = \"fmt\"\nrun = [\"cargo\", \"fmt\"]\nmiss = \"allow\"\nbudget = 60\n\
    [[claude.PreToolUse]]\nname = \"guard\"\nrun = [\"guard\"]\nmiss = \"refuse\"\nbudget = 5\n\
    [[claude.Notification]]\nname = \"note\"\nrun = [\"note\"]\nasync = true\nbudget = 2\n";

#[test]
fn both_fronts_pass_their_own_check() {
    assert_eq!(checked(GIT, MANIFEST), None);
    assert_eq!(checked(CLAUDE, MANIFEST), None);
}

#[test]
fn each_front_s_row_reads_its_keys_back() {
    for (declaration, event, detached, miss, secs) in [
        (GIT, "pre-commit", false, Maybe::Is(Miss::Allow), 60),
        (CLAUDE, "PreToolUse", false, Maybe::Is(Miss::Refuse), 5),
        (CLAUDE, "Notification", true, Maybe::Isnt, 2),
    ] {
        first_row(declaration, MANIFEST, event, |row, rule| {
            assert_eq!(read(row.detached(rule)), detached, "{event}");
            assert_eq!(read(row.miss(rule)), miss, "{event}");
            let Outcome::Ok(Maybe::Is(budget)) = row.budget() else {
                panic!("{event} has a budget");
            };
            assert_eq!(budget.secs().get(), secs, "{event}");
        });
    }
}

#[test]
fn an_async_row_on_the_front_whose_event_runs_attached_is_refused_there_alone() {
    let text =
        format!("{MANIFEST}[[git.post-commit]]\nname = \"log\"\nrun = [\"log\"]\nasync = true\n");
    let (key, fault, _) = checked(GIT, &text).expect("refused");
    assert_eq!(
        (key.as_str(), fault.as_str()),
        ("git.post-commit.0.async", "RunsAttached")
    );
    assert_eq!(checked(CLAUDE, &text), None);
}
