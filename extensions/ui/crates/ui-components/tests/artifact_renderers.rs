//! Tests for the working pane's renderers that need no window: the chart's
//! round-number ticks, pie wedges and series colours, the table's figures, and
//! the form draft's validation into typed values.

use std::f32::consts::{FRAC_PI_2, TAU};

use systemprompt_ui_components::chart::{
    Chart, ChartKind, ChartPoint, ChartSeries, nice, pie_angles, series_color,
};
use systemprompt_ui_components::form::{FieldKind, FieldValue, FormDraft, FormField, FormWords};
use systemprompt_ui_components::table::figure;
use systemprompt_ui_components::theme::{CHART_SERIES, Embedded, UiTheme};

fn words() -> FormWords {
    FormWords {
        submit: "Submit".to_owned(),
        required: "required".to_owned(),
        not_a_number: "number".to_owned(),
    }
}

fn field(key: &str, kind: FieldKind, required: bool) -> FormField {
    FormField {
        key: key.to_owned(),
        label: key.to_owned(),
        kind,
        required,
        placeholder: None,
    }
}

#[test]
fn ticks_land_on_round_numbers_and_hold_zero() {
    let t = nice(3.0, 97.0, 5);
    assert_eq!((t.min, t.max, t.step), (0.0, 100.0, 20.0));
    assert_eq!(t.values(), vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
    let negative = nice(-12.0, 30.0, 5);
    assert!(negative.min <= -12.0 && negative.max >= 30.0);
    assert!(negative.values().contains(&0.0));
    let flat = nice(5.0, 5.0, 5);
    assert!(flat.max > flat.min);
}

#[test]
fn pie_wedges_share_the_turn_and_skip_what_is_not_positive() {
    let spans = pie_angles(&[1.0, 0.0, 3.0, -2.0]);
    assert!(spans[1].is_none() && spans[3].is_none());
    let (a, b) = (spans[0].unwrap(), spans[2].unwrap());
    assert!((a.0 + FRAC_PI_2).abs() < 1e-5);
    assert!(((a.1 - a.0) - TAU / 4.0).abs() < 1e-4);
    assert!((b.1 - a.0 - TAU).abs() < 1e-4);
}

#[test]
fn figures_drop_needless_places() {
    assert_eq!(figure(1200.0), "1200");
    assert_eq!(figure(87.5), "87.5");
    assert_eq!(figure(0.125), "0.13");
    assert_eq!(figure(f64::NAN), "");
}

#[test]
fn a_chart_summary_lists_each_series_and_an_empty_chart_is_empty() {
    let chart = Chart::new("c", "Sales", ChartKind::Line).series(vec![ChartSeries {
        name: "2026".to_owned(),
        points: vec![
            ChartPoint {
                label: "Jan".to_owned(),
                value: 3.0,
            },
            ChartPoint {
                label: "Feb".to_owned(),
                value: 4.5,
            },
        ],
    }]);
    assert_eq!(chart.summary(), "Sales. 2026: Jan 3, Feb 4.5");
    assert!(!chart.is_empty());
    assert!(Chart::new("c", "Sales", ChartKind::Pie).is_empty());
}

#[test]
fn validation_reports_every_failing_field() {
    let fields = vec![
        field("name", FieldKind::Text, true),
        field("seats", FieldKind::Number, false),
        field("terms", FieldKind::Checkbox, true),
    ];
    let mut draft = FormDraft::default();
    draft.set_text("seats", "a dozen");
    assert!(draft.validate(&fields, &words()).is_none());
    assert_eq!(draft.error("name"), Some("required"));
    assert_eq!(draft.error("seats"), Some("number"));
    assert_eq!(draft.error("terms"), Some("required"));
}

#[test]
fn a_valid_draft_gives_typed_values_in_field_order() {
    let fields = vec![
        field("name", FieldKind::Text, true),
        field("seats", FieldKind::Number, true),
        field(
            "plan",
            FieldKind::Select {
                options: vec!["Team".to_owned()],
            },
            false,
        ),
        field("terms", FieldKind::Checkbox, true),
    ];
    let mut draft = FormDraft::default();
    draft.set_text("name", "  Platform ");
    draft.set_text("seats", "12.5");
    assert!(draft.toggle("terms"));
    let values = draft.validate(&fields, &words()).expect("valid");
    assert_eq!(
        values,
        vec![
            ("name".to_owned(), FieldValue::Text("Platform".to_owned())),
            ("seats".to_owned(), FieldValue::Number(12.5)),
            ("plan".to_owned(), FieldValue::Empty),
            ("terms".to_owned(), FieldValue::Bool(true)),
        ]
    );
    assert!(draft.errors().is_empty());
}

#[test]
fn series_take_the_themes_chart_palette_in_order_and_repeat() {
    for dark in [false, true] {
        let t = UiTheme::embedded(Embedded::Systemprompt).tokens(dark);
        for i in 0..CHART_SERIES {
            assert_eq!(series_color(t, i), t.chart.series[i]);
        }
        assert_eq!(series_color(t, CHART_SERIES + 1), t.chart.series[1]);
    }
}
