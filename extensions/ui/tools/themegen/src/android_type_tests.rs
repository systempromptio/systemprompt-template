//! Tests of the Android type, shape, space, neutral and font resources:
//! names and a few values pinned per brand.

use std::path::{Path, PathBuf};

use systemprompt_theme::{ResolvedTheme, ThemeDecl, resolve};

use super::*;
use crate::android_fonts::font_files;
use crate::android_neutrals::neutrals_xml;
use crate::android_shape::{shape_xml, space_xml};
use crate::error::Error;
use crate::mobile::mobile_files;

fn root(id: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../themes")
        .join(id)
}

fn theme(id: &str) -> ResolvedTheme {
    let text = std::fs::read_to_string(root(id).join("theme.json")).expect("the theme reads");
    let decl: ThemeDecl = serde_json::from_str(&text).expect("the theme parses");
    resolve(&decl).expect("the theme resolves")
}

fn stamp(id: &str) -> Stamp {
    Stamp {
        theme: id.to_owned(),
        digest: "digest".to_owned(),
    }
}

fn has(xml: &str, line: &str) {
    assert!(xml.contains(line), "missing {line}");
}

#[test]
fn systemprompt_type_is_open_sans_body_and_inter_headings() {
    let t = theme("systemprompt");
    let xml = type_xml(&t, &stamp("systemprompt"));
    has(&xml, "<dimen name=\"theme_type_body_size\">14sp</dimen>");
    has(
        &xml,
        "<dimen name=\"theme_type_body_line_height\">20.3sp</dimen>",
    );
    has(
        &xml,
        "<integer name=\"theme_type_heading_weight\">600</integer>",
    );
    has(
        &xml,
        "<item name=\"theme_type_heading_tracking\" format=\"float\" type=\"dimen\">-0.02</item>",
    );
    has(
        &xml,
        "<string name=\"theme_type_heading_font\" translatable=\"false\">heading</string>",
    );
    has(
        &xml,
        "<dimen name=\"theme_type_extra_kpi_size\">30sp</dimen>",
    );
    has(
        &xml,
        "<string name=\"theme_font_mono_system\" translatable=\"false\">monospace</string>",
    );
}

#[test]
fn systemprompt_bundles_open_sans_and_inter_with_their_licences() -> Result<(), Error> {
    let files = font_files(
        &theme("systemprompt"),
        &root("systemprompt"),
        &stamp("systemprompt"),
    )?;
    for name in [
        "android/font/theme_font_open_sans_regular.ttf",
        "android/font/theme_font_open_sans_semi_bold.ttf",
        "android/font/theme_font_inter_bold.ttf",
        "android/raw/theme_font_open_sans_ofl.txt",
        "android/raw/theme_font_inter_ofl.txt",
    ] {
        assert!(files.contains_key(name), "missing {name}");
    }
    let body = String::from_utf8_lossy(&files["android/font/theme_font_body.xml"]).into_owned();
    has(
        &body,
        "android:fontWeight=\"600\" android:font=\"@font/theme_font_open_sans_semi_bold\"",
    );
    let brand = String::from_utf8_lossy(&files["android/font/theme_font_brand.xml"]).into_owned();
    has(&brand, "@font/theme_font_inter_regular");
    assert!(!files.contains_key("android/font/theme_font_mono.xml"));
    Ok(())
}

#[test]
fn systemprompt_shape_space_and_neutrals() -> Result<(), Error> {
    let t = theme("systemprompt");
    let shape = shape_xml(&t, &stamp("systemprompt"));
    has(
        &shape,
        "<dimen name=\"theme_corners_md_top_start\">18dp</dimen>",
    );
    has(
        &shape,
        "<dimen name=\"theme_corners_md_top_end\">6dp</dimen>",
    );
    has(
        &shape,
        "<dimen name=\"theme_corners_inner_lg_bottom_start\">18dp</dimen>",
    );
    has(&shape, "<dimen name=\"theme_radius_md\">8dp</dimen>");
    has(
        &shape,
        "<dimen name=\"theme_radius_card_radius_notch\">6dp</dimen>",
    );
    let space = space_xml(&t, &stamp("systemprompt"));
    has(&space, "<dimen name=\"theme_space_md\">16dp</dimen>");
    has(&space, "<dimen name=\"theme_space_05\">2dp</dimen>");
    has(&space, "<dimen name=\"theme_min_hit_target\">44dp</dimen>");
    let light = neutrals_xml(&t, &stamp("systemprompt"), false)?;
    has(&light, "<color name=\"theme_neutral_50\">");
    has(&light, "<color name=\"theme_role_surface_selected\">");
    Ok(())
}

#[test]
fn graphite_uses_system_families_and_no_ramp() -> Result<(), Error> {
    let t = theme("graphite");
    let xml = type_xml(&t, &stamp("graphite"));
    has(&xml, "<dimen name=\"theme_type_body_size\">13sp</dimen>");
    has(
        &xml,
        "<string name=\"theme_font_body_system\" translatable=\"false\">sans-serif</string>",
    );
    assert!(font_files(&t, &root("graphite"), &stamp("graphite"))?.is_empty());
    let neutrals = neutrals_xml(&t, &stamp("graphite"), true)?;
    assert!(!neutrals.contains("theme_neutral_"));
    has(&neutrals, "<color name=\"theme_role_text_muted\">");
    Ok(())
}

fn names(xml: &str) -> Vec<String> {
    xml.split("name=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .map(str::to_owned)
        .collect()
}

#[test]
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the generated file names are lower-case"
)]
fn every_android_file_and_resource_name_is_lower_snake_and_prefixed() -> Result<(), Error> {
    let valid = |name: &str| {
        name.starts_with("theme_")
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    // Why: graphite declares none of the extras the Android colour table
    // reads, so only the shipped brand generates the full Android set.
    for id in ["systemprompt"] {
        let files = mobile_files(&theme(id), &root(id), &stamp(id))?;
        for (path, bytes) in files.iter().filter(|(p, _)| p.starts_with("android/")) {
            let stem = Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if !path.contains("/values") {
                assert!(valid(stem), "{path}");
            }
            if path.ends_with(".xml") {
                for name in names(&String::from_utf8_lossy(bytes)) {
                    assert!(valid(&name), "{path}: {name}");
                }
            }
        }
    }
    Ok(())
}
