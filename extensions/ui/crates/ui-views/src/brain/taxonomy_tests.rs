//! Tests for how the Taxonomy tab reads the links between kinds from the graph.

use super::{KindLink, kind_links};
use crate::brain::model::{SubjectGraph, SubjectLink, SubjectNode};

fn node(id: &str, kind: &str) -> SubjectNode {
    SubjectNode {
        id: id.to_owned(),
        label: id.to_owned(),
        facts: 1,
        kinds: vec![kind.to_owned()],
    }
}

fn link(from: &str, to: &str, label: &str) -> SubjectLink {
    SubjectLink {
        from: from.to_owned(),
        to: to.to_owned(),
        label: label.to_owned(),
    }
}

#[test]
fn links_are_counted_per_kind_pair_and_field_most_first() {
    let graph = SubjectGraph {
        nodes: vec![
            node("a", "decision"),
            node("b", "decision"),
            node("c", "client"),
            node("d", "person"),
        ],
        links: vec![
            link("a", "c", "Client"),
            link("b", "c", "Client"),
            link("a", "d", "Owner"),
            link("a", "a", "Self"),
            link("a", "z", "Unknown"),
        ],
        truncated: false,
    };
    assert_eq!(
        kind_links(&graph),
        vec![
            KindLink {
                from: "decision".to_owned(),
                to: "client".to_owned(),
                via: "Client".to_owned(),
                count: 2,
            },
            KindLink {
                from: "decision".to_owned(),
                to: "person".to_owned(),
                via: "Owner".to_owned(),
                count: 1,
            },
        ]
    );
}
