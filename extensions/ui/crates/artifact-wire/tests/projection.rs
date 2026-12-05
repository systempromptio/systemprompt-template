//! A tool result projects onto each target, naming the fields it lacks.

use serde_json::{Value, json};
use systemprompt_artifact_wire::{
    Binding, Body, Cell, ChartKind, ColumnPick, Freshness, ListItem, Missing, Path, Polarity,
    Projection, TilePick, project, project_binding,
};

fn p(s: &str) -> Path {
    Path::parse(s).unwrap_or_default()
}

fn result() -> Value {
    json!({
        "summary": "All good",
        "totals": {"spend": 120.5, "change": "-3", "seats": 40},
        "people": [
            {"name": "Ada", "spend": "12.5", "team": {"name": "Ops"}, "done": true},
            {"name": "Bo", "spend": 7, "done": false}
        ]
    })
}

#[test]
fn text_projects_and_a_missing_path_names_its_neighbours() {
    let got = project(&result(), &Projection::Text { path: p("summary") });
    assert_eq!(
        got.body,
        Some(Body::Text {
            markdown: "All good".to_owned()
        })
    );
    let lost = project(
        &result(),
        &Projection::Text {
            path: p("totals.spent"),
        },
    );
    assert_eq!(lost.body, None);
    assert_eq!(
        lost.missing,
        vec![Missing {
            path: "totals.spent".to_owned(),
            nearest: vec!["change".to_owned(), "seats".to_owned(), "spend".to_owned()]
        }]
    );
}

#[test]
fn a_table_projects_with_a_numeric_column_and_reports_a_lost_field_once() {
    let projection = Projection::Table {
        rows: p("people"),
        columns: vec![
            ColumnPick {
                key: "n".to_owned(),
                label: "Name".to_owned(),
                path: p("name"),
                numeric: false,
            },
            ColumnPick {
                key: "s".to_owned(),
                label: "Spend".to_owned(),
                path: p("spend"),
                numeric: true,
            },
            ColumnPick {
                key: "t".to_owned(),
                label: "Team".to_owned(),
                path: p("team.name"),
                numeric: false,
            },
        ],
    };
    let got = project(&result(), &projection);
    let Some(Body::Table { columns, rows }) = got.body.clone() else {
        return assert!(got.body.is_some());
    };
    assert_eq!(columns.len(), 3);
    assert_eq!(
        rows[0],
        vec![
            Cell::Text("Ada".to_owned()),
            Cell::Number(12.5),
            Cell::Text("Ops".to_owned())
        ]
    );
    assert_eq!(
        rows[1],
        vec![Cell::Text("Bo".to_owned()), Cell::Number(7.0), Cell::Empty]
    );
    assert_eq!(got.missing.len(), 1);
    assert_eq!(got.missing[0].path, "people[].team.name");
    assert_eq!(
        got.missing[0].nearest,
        vec!["done".to_owned(), "name".to_owned(), "spend".to_owned()]
    );
}

#[test]
fn rows_that_are_not_a_list_give_no_body() {
    let projection = Projection::Table {
        rows: p("summary"),
        columns: Vec::new(),
    };
    let got = project(&result(), &projection);
    assert_eq!(got.body, None);
    assert_eq!(got.missing.len(), 1);
}

#[test]
fn a_list_projects_titles_and_ticks() {
    let projection = Projection::List {
        items: p("people"),
        title: p("name"),
        detail: None,
        done: Some(p("done")),
    };
    let got = project(&result(), &projection);
    assert_eq!(
        got.body,
        Some(Body::List {
            items: vec![
                ListItem {
                    title: "Ada".to_owned(),
                    detail: None,
                    done: Some(true)
                },
                ListItem {
                    title: "Bo".to_owned(),
                    detail: None,
                    done: Some(false)
                },
            ]
        })
    );
    assert_eq!(got.missing.len(), 0);
}

#[test]
fn metrics_project_values_and_deltas() {
    let projection = Projection::Metrics {
        tiles: vec![
            TilePick {
                label: "Spend".to_owned(),
                value: p("totals.spend"),
                unit: Some("USD".to_owned()),
                delta: Some(p("totals.change")),
                good_when: Some(Polarity::Lower),
            },
            TilePick {
                label: "Gone".to_owned(),
                value: p("totals.gone"),
                unit: None,
                delta: None,
                good_when: None,
            },
        ],
    };
    let got = project(&result(), &projection);
    let Some(Body::Metrics { tiles }) = got.body.clone() else {
        return assert!(got.body.is_some());
    };
    assert_eq!(tiles[0].value, Cell::Number(120.5));
    assert_eq!(tiles[0].delta, Some(-3.0));
    assert_eq!(tiles[1].value, Cell::Empty);
    assert_eq!(got.missing.len(), 1);
    assert_eq!(got.missing[0].path, "totals.gone");
}

#[test]
fn a_chart_projects_one_series() {
    let binding = Binding {
        server: "crm".to_owned(),
        tool: "spend".to_owned(),
        input: Value::Null,
        projection: Projection::Chart {
            kind: ChartKind::Bar,
            points: p("people"),
            label: p("name"),
            value: p("spend"),
            series: "Spend".to_owned(),
        },
        freshness: Freshness::default(),
    };
    let got = project_binding(&result(), &binding);
    let Some(Body::Chart { series, .. }) = got.body.clone() else {
        return assert!(got.body.is_some());
    };
    assert_eq!(series[0].points.len(), 2);
    assert!((series[0].points[0].value - 12.5).abs() < f64::EPSILON);
}
