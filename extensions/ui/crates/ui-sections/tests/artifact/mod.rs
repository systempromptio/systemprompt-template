// Artifacts' reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod edits;
mod intents;
mod kept;
mod kept_live;
mod kinds;
mod shown;
mod tell;
mod versions;
mod words;
mod writes;
mod writes_title;

use systemprompt_ui_sections::artifact::{
    ArtifactBody, ArtifactColumn, ArtifactListItem, ArtifactPort, ArtifactRequest, ArtifactState,
    Field, FieldControl, Value,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: ArtifactState,
    pub asked: Vec<ArtifactRequest>,
}

impl ArtifactPort for Fake {
    fn artifacts(&mut self) -> &mut ArtifactState {
        &mut self.state
    }

    fn request(&mut self, request: ArtifactRequest) {
        self.asked.push(request);
    }
}

pub(crate) fn id(text: &str) -> RowRef {
    RowRef(text.to_owned())
}

pub(crate) fn columns() -> Vec<ArtifactColumn> {
    let column = |key: &str, numeric| ArtifactColumn {
        key: key.into(),
        heading: key.to_uppercase(),
        numeric,
    };
    vec![column("region", false), column("revenue", true)]
}

pub(crate) fn rows() -> Vec<Vec<Value>> {
    let row = |name: &str, value: Option<f64>| {
        vec![
            Value::Text(name.into()),
            value.map_or(Value::Empty, Value::Number),
        ]
    };
    vec![
        row("EU West", Some(40.0)),
        row("us east", Some(120.0)),
        row("APAC", None),
        row("eu north", Some(7.5)),
    ]
}

pub(crate) fn table() -> ArtifactBody {
    ArtifactBody::Table {
        columns: columns(),
        rows: rows(),
    }
}

pub(crate) fn form(keys: &[&str]) -> ArtifactBody {
    let field = |key: &&str| Field {
        key: (*key).into(),
        label: key.to_uppercase(),
        control: FieldControl::Text,
        required: *key == "name",
        placeholder: None,
    };
    ArtifactBody::Form {
        fields: keys.iter().map(field).collect(),
        submit_label: None,
    }
}

pub(crate) fn list(done: bool) -> ArtifactBody {
    let item = |title: &str, ticked| ArtifactListItem {
        title: title.into(),
        note: None,
        done: done.then_some(ticked),
    };
    ArtifactBody::List {
        items: vec![
            item("Draft", true),
            item("Review", false),
            item("Ship", false),
        ],
    }
}

pub(crate) fn text(markdown: &str) -> ArtifactBody {
    ArtifactBody::Text {
        markdown: markdown.into(),
    }
}

pub(crate) fn holding(name: &str, body: ArtifactBody) -> Fake {
    let mut fake = Fake::default();
    fake.state.reset(Some(id("chat")));
    fake.state.hold(id(name), name.to_owned(), 1, body);
    fake
}
