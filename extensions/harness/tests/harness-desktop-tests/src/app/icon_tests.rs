use std::path::{Path, PathBuf};

use systemprompt_harness_shell::app::icon;

use crate::TestResult;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn icon_file(name: &str) -> TestResult<Vec<u8>> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../shell/assets/icons")
        .join(name);
    std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()).into())
}

fn bytes<const N: usize>(data: &[u8], at: usize) -> TestResult<[u8; N]> {
    let slice = data
        .get(at..at + N)
        .ok_or_else(|| format!("no {N} bytes at offset {at}"))?;
    Ok(<[u8; N]>::try_from(slice)?)
}

#[test]
fn the_embedded_png_is_the_256_px_icon_file() -> TestResult {
    assert_eq!(bytes::<8>(icon::PNG, 0)?, PNG_SIGNATURE);
    assert_eq!(&bytes::<4>(icon::PNG, 12)?, b"IHDR");
    assert_eq!(u32::from_be_bytes(bytes(icon::PNG, 16)?), 256);
    assert_eq!(u32::from_be_bytes(bytes(icon::PNG, 20)?), 256);
    assert_eq!(icon_file("icon.png")?, icon::PNG);
    Ok(())
}

#[test]
fn the_windows_icon_holds_every_size_the_shell_and_the_installer_use() -> TestResult {
    let ico = icon_file("icon.ico")?;
    assert_eq!(u16::from_le_bytes(bytes(&ico, 0)?), 0, "reserved");
    assert_eq!(
        u16::from_le_bytes(bytes(&ico, 2)?),
        1,
        "an icon, not a cursor"
    );
    let count = usize::from(u16::from_le_bytes(bytes(&ico, 4)?));
    let mut sizes = Vec::with_capacity(count);
    for index in 0..count {
        let [width, height] = bytes::<2>(&ico, 6 + 16 * index)?;
        assert_eq!(width, height, "entry {index} is not square");
        sizes.push(if width == 0 { 256 } else { u32::from(width) });
        let length = u32::from_le_bytes(bytes(&ico, 6 + 16 * index + 8)?);
        let offset = u32::from_le_bytes(bytes(&ico, 6 + 16 * index + 12)?);
        assert!(
            u64::from(offset) + u64::from(length) <= ico.len() as u64,
            "entry {index} runs past the file"
        );
    }
    sizes.sort_unstable();
    assert_eq!(sizes, ICO_SIZES);
    Ok(())
}

#[test]
fn the_macos_icon_is_a_complete_icns_container() -> TestResult {
    let icns = icon_file("icon.icns")?;
    assert_eq!(&bytes::<4>(&icns, 0)?, b"icns");
    assert_eq!(u32::from_be_bytes(bytes(&icns, 4)?) as usize, icns.len());
    let mut at = 8;
    let mut elements = Vec::new();
    while at < icns.len() {
        let kind = bytes::<4>(&icns, at)?;
        let length = u32::from_be_bytes(bytes(&icns, at + 4)?) as usize;
        assert!(length >= 8, "element at {at} has no length");
        if &kind != b"TOC " {
            assert_eq!(bytes::<8>(&icns, at + 8)?, PNG_SIGNATURE);
            elements.push(kind);
        }
        at += length;
    }
    assert_eq!(at, icns.len());
    assert!(elements.contains(b"ic08"), "no 256 px element");
    assert!(elements.contains(b"ic07"), "no 128 px element");
    Ok(())
}
