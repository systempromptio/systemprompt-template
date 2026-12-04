// The sidebar's foot: the account row's glyph lines up with the
// destinations' glyphs above it.

use crate::common::{DESKTOP, Host, find, matrix, run, sidebar_view};

const SLACK: f32 = 0.5;
const CENTRE: f32 = 0.5;

#[test]
fn the_account_glyph_lines_up_with_the_destination_glyphs() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let s = &t.layout.space;
        let rt = run(host, sidebar_view, DESKTOP);
        let settings = find(&rt, "destination-settings");
        let glyph = settings.rect[0] + s.sm - s.xs + t.icons.md * CENTRE;
        let instance = find(&rt, "instance");
        let control = instance.rect[0] + instance.rect[2] * CENTRE;
        assert!(
            (glyph - control).abs() <= SLACK,
            "the account glyph at {control} and the destinations' at {glyph}"
        );
    }
}
