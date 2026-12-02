use systemprompt_ui_theme::Tokens;

pub(crate) fn render(tokens: &Tokens) -> String {
    let k = &tokens.kit;
    let mut out = String::new();
    let mut put = |name: &str, value: String| {
        out.push_str(name);
        out.push_str(": ");
        out.push_str(&value);
        out.push('\n');
    };
    put("kit.dark", format!("{:?}", k.dark));
    put("kit.c", format!("{:#?}", k.c));
    put("kit.elevation", format!("{:#?}", k.elevation));
    put("kit.ty", format!("{:#?}", k.ty));
    put("kit.radius", format!("{:#?}", k.radius));
    put("kit.motion", format!("{:#?}", k.motion));
    put("kit.blend_over", format!("{:#?}", k.blend_over));
    put("kit.ring", format!("{:?}", k.ring.is_some()));
    put("kit.invalid_text", format!("{:?}", k.invalid_text));
    put("kit.forced", format!("{:#?}", k.forced));
    put("kit.metrics", format!("{:#?}", k.metrics));
    put("diff", format!("{:#?}", tokens.diff));
    put("syntax", format!("{:#?}", tokens.syntax));
    put("colors", format!("{:#?}", tokens.colors));
    put("motion", format!("{:#?}", tokens.motion));
    put("headings", format!("{:#?}", tokens.headings));
    put("layout", format!("{:#?}", tokens.layout));
    put("icons", format!("{:#?}", tokens.icons));
    put("corners", format!("{:#?}", tokens.corners));
    put("shapes", format!("{:#?}", tokens.shapes));
    out
}
