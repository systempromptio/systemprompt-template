// A schedule's cadence in words: the common shapes in five fields and in
// the scheduler's six (seconds first), every time said in UTC, and the
// expression itself for a shape with no words.

use systemprompt_ui_phone::bind::cadence_words;

#[test]
fn common_shapes_read_as_words() {
    let cases = [
        ("0 6 * * *", "Every day at 06:00 UTC"),
        ("30 18 * * *", "Every day at 18:30 UTC"),
        ("0 9 * * 1-5", "Weekdays at 09:00 UTC"),
        ("0 9 * * MON-FRI", "Weekdays at 09:00 UTC"),
        ("0 10 * * 0,6", "Weekends at 10:00 UTC"),
        ("0 6 * * 1", "Every Monday at 06:00 UTC"),
        ("0 6 * * 0", "Every Sunday at 06:00 UTC"),
        ("0 6 * * 7", "Every Sunday at 06:00 UTC"),
        ("0 6 * * fri", "Every Friday at 06:00 UTC"),
        ("0 * * * *", "Every hour"),
        ("15 * * * *", "Every hour at 15 minutes past"),
        ("*/15 * * * *", "Every 15 minutes"),
        ("*/1 * * * *", "Every minute"),
        ("* * * * *", "Every minute"),
        ("0 */6 * * *", "Every 6 hours"),
        ("0 6 1 * *", "On the 1st of every month at 06:00 UTC"),
        ("0 6 22 * *", "On the 22nd of every month at 06:00 UTC"),
        ("0 6 13 * *", "On the 13th of every month at 06:00 UTC"),
    ];
    for (cron, words) in cases {
        assert_eq!(cadence_words(cron), words, "{cron}");
    }
}

#[test]
fn the_schedulers_seconds_field_reads_the_same() {
    assert_eq!(cadence_words("0 0 6 * * *"), "Every day at 06:00 UTC");
    assert_eq!(cadence_words("0 0 9 * * 1-5"), "Weekdays at 09:00 UTC");
    assert_eq!(cadence_words("0 */15 * * * *"), "Every 15 minutes");
}

#[test]
fn a_shape_with_no_words_falls_back_to_the_expression() {
    for cron in [
        "0 6 * 1 *",
        "0 6 1 * 1",
        "0 6,18 * * *",
        "0 25 * * *",
        "0 6 * * 1,3",
        "30 0 6 * * *",
        "0 6 * *",
        "@daily",
        "",
    ] {
        assert_eq!(cadence_words(cron), cron.trim(), "{cron}");
    }
}
