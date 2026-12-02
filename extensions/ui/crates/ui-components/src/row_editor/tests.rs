//! The repeated-name and row cases of `DynWork`'s fields.test.ts.

use super::{Named, Refused, RowList, repeated_flags, variable_name};

struct Var(&'static str);

impl Named for Var {
    fn name(&self) -> &str {
        self.0
    }
}

#[test]
fn add_is_refused_at_the_maximum() {
    let mut list = RowList::new(vec![Var("A")], Some(1));
    assert_eq!(list.add(Var("B")), Err(Refused::Full));
    assert_eq!(list.rows().len(), 1);
}

#[test]
fn a_list_without_a_maximum_always_takes_a_row() {
    let mut list = RowList::new(Vec::new(), None);
    assert_eq!(list.add(Var("A")), Ok(()));
}

#[test]
fn remove_takes_the_row_and_ignores_a_missing_one() {
    let mut list = RowList::new(vec![Var("A"), Var("B")], None);
    assert!(list.remove(5).is_none());
    assert_eq!(list.remove(0).map(|v| v.0), Some("A"));
}

#[test]
fn repeated_names_each_once_and_blank_rows_ignored() {
    let list = RowList::new(
        vec![Var("A"), Var(""), Var("A"), Var(""), Var("A"), Var("B")],
        None,
    );
    assert_eq!(list.repeated(), vec!["A".to_owned()]);
}

#[test]
fn every_row_holding_a_repeated_name_is_flagged() {
    assert_eq!(
        repeated_flags(&["A", "", "B", "A", ""]),
        [true, false, false, true, false]
    );
}

#[test]
fn variable_names_are_written_in_capitals() {
    assert_eq!(variable_name("api_key"), "API_KEY");
}
