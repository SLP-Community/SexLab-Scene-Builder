//! Font configuration for the application.
//!
//! Prefers Tahoma for UI text (falling back to Verdana / Liberation / Segoe)

use std::path::{Path, PathBuf};

use egui::FontFamily;

/// Named family for bold labels.
pub const BOLD_FAMILY: &str = "slsb_bold";

/// Attempts to load fonts from common system paths, falling back to egui defaults if none are found.
pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let sans_candidates = [
        "C:\\Windows\\Fonts\\verdana.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/TTF/LiberationSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    let mono_candidates = [
        "/usr/share/fonts/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/TTF/LiberationMono-Regular.ttf",
        "C:\\Windows\\Fonts\\lucon.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ];

    let sans_data = load_tahoma().or_else(|| load_first_font(&sans_candidates));
    if let Some(data) = sans_data {
        fonts.font_data.insert(
            "slsb_sans".into(),
            egui::FontData::from_owned(strip_embedded_bitmaps(data)).into(),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "slsb_sans".into());
    }
    if let Some(data) = load_first_font(&mono_candidates) {
        fonts.font_data.insert(
            "slsb_mono".into(),
            egui::FontData::from_owned(strip_embedded_bitmaps(data)).into(),
        );
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "slsb_mono".into());
    }

    // Tahoma / Liberation omit dingbats (✎ ✕ ⚠ ◆)
    let symbol_candidates = [
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
        "C:\\Windows\\Fonts\\seguisym.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
    ];
    if let Some(data) = load_first_font(&symbol_candidates) {
        fonts.font_data.insert(
            "slsb_symbols".into(),
            egui::FontData::from_owned(strip_embedded_bitmaps(data)).into(),
        );
        prepend_after_primary(
            fonts.families.entry(FontFamily::Proportional).or_default(),
            "slsb_sans",
            "slsb_symbols",
        );
        prepend_after_primary(
            fonts.families.entry(FontFamily::Monospace).or_default(),
            "slsb_mono",
            "slsb_symbols",
        );
    }

    let bold_candidates = [
        "C:\\Windows\\Fonts\\tahomabd.ttf",
        "C:\\Windows\\Fonts\\verdanab.ttf",
        "C:\\Windows\\Fonts\\segoeuib.ttf",
        "/usr/share/fonts/TTF/tahomabd.ttf",
        "/usr/share/fonts/truetype/msttcorefonts/tahomabd.ttf",
        "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        "/usr/share/fonts/TTF/LiberationSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ];
    // Always registered, since egui panics on an unknown family
    let mut bold = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(data) = load_first_font(&bold_candidates) {
        fonts.font_data.insert(
            BOLD_FAMILY.into(),
            egui::FontData::from_owned(strip_embedded_bitmaps(data)).into(),
        );
        bold.insert(0, BOLD_FAMILY.into());
    }
    fonts.families.insert(FontFamily::Name(BOLD_FAMILY.into()), bold);

    ctx.set_fonts(fonts);
}

/// Remove the embedded-bitmap tables (`EBDT`, `EBLC`, `EBSC`) from a font file.
///
/// Classic UI fonts (Tahoma, Verdana, ...) ship monochrome bitmap strikes for small sizes.
/// egui 0.38 classifies any glyph that has a bitmap strike as a *colour* glyph and draws it
/// untinted, so every label comes out white no matter which colour was requested. The vector
/// outlines are all the app needs, so the bitmap tables are dropped before egui sees the font.
/// Returns the bytes unchanged if there is nothing to strip or the file is not a plain sfnt.
fn strip_embedded_bitmaps(data: Vec<u8>) -> Vec<u8> {
    strip_sfnt_tables(&data, &[*b"EBDT", *b"EBLC", *b"EBSC"]).unwrap_or(data)
}

/// Rebuild an sfnt (`.ttf` / `.otf`) without the given tables. `None` means "leave as is".
fn strip_sfnt_tables(data: &[u8], drop: &[[u8; 4]]) -> Option<Vec<u8>> {
    let magic: [u8; 4] = data.get(0..4)?.try_into().ok()?;
    if magic != [0, 1, 0, 0] && &magic != b"true" && &magic != b"OTTO" {
        return None; // not a plain sfnt (e.g. a .ttc collection)
    }
    let num_tables = usize::from(u16::from_be_bytes(data.get(4..6)?.try_into().ok()?));

    let mut kept: Vec<([u8; 4], [u8; 4], &[u8])> = Vec::with_capacity(num_tables);
    let mut found = false;
    for i in 0..num_tables {
        let rec = data.get(12 + i * 16..12 + (i + 1) * 16)?;
        let tag: [u8; 4] = rec[0..4].try_into().ok()?;
        let checksum: [u8; 4] = rec[4..8].try_into().ok()?;
        let offset = u32::from_be_bytes(rec[8..12].try_into().ok()?) as usize;
        let length = u32::from_be_bytes(rec[12..16].try_into().ok()?) as usize;
        if drop.contains(&tag) {
            found = true;
            continue;
        }
        let body = data.get(offset..offset.checked_add(length)?)?;
        kept.push((tag, checksum, body));
    }
    if !found || kept.is_empty() {
        return None;
    }

    let n = kept.len();
    let mut pow = 1usize;
    let mut entry_selector = 0u16;
    while pow * 2 <= n {
        pow *= 2;
        entry_selector += 1;
    }
    let search_range = (pow * 16) as u16;
    let range_shift = ((n * 16) as u16).wrapping_sub(search_range);

    let mut out = Vec::with_capacity(data.len());
    out.extend_from_slice(&magic);
    out.extend_from_slice(&(n as u16).to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    // Table directory (entries stay in their original, tag-sorted order), then the padded bodies.
    let mut offset = 12 + n * 16;
    for (tag, checksum, body) in &kept {
        out.extend_from_slice(tag);
        out.extend_from_slice(checksum);
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        offset += (body.len() + 3) & !3;
    }
    for (_, _, body) in &kept {
        out.extend_from_slice(body);
        out.resize(out.len() + (4 - body.len() % 4) % 4, 0);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::strip_sfnt_tables;

    /// Minimal sfnt with the given (tag, body) tables.
    fn sfnt(tables: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let n = tables.len();
        let mut out = vec![0, 1, 0, 0];
        out.extend_from_slice(&(n as u16).to_be_bytes());
        out.extend_from_slice(&[0; 6]);
        let mut offset = 12 + n * 16;
        for (tag, body) in tables {
            out.extend_from_slice(*tag);
            out.extend_from_slice(&[0; 4]);
            out.extend_from_slice(&(offset as u32).to_be_bytes());
            out.extend_from_slice(&(body.len() as u32).to_be_bytes());
            offset += (body.len() + 3) & !3;
        }
        for (_, body) in tables {
            out.extend_from_slice(body);
            out.resize(out.len() + (4 - body.len() % 4) % 4, 0);
        }
        out
    }

    #[test]
    fn drops_bitmap_tables_and_keeps_the_rest() {
        let font = sfnt(&[
            (b"EBDT", &[1u8, 2, 3][..]),
            (b"cmap", &[9u8, 8, 7, 6, 5][..]),
            (b"glyf", &[4u8; 8][..]),
        ]);
        let out = strip_sfnt_tables(&font, &[*b"EBDT"]).expect("should strip");
        let expected = sfnt(&[(b"cmap", &[9u8, 8, 7, 6, 5][..]), (b"glyf", &[4u8; 8][..])]);
        assert_eq!(out.len(), expected.len());
        assert_eq!(&out[4..6], &2u16.to_be_bytes());
        assert!(!out.windows(4).any(|w| w == b"EBDT"));
        assert_eq!(
            &out[out.len() - 16..],
            &[9, 8, 7, 6, 5, 0, 0, 0, 4, 4, 4, 4, 4, 4, 4, 4]
        );
    }

    #[test]
    fn leaves_fonts_without_bitmap_tables_alone() {
        let font = sfnt(&[(b"cmap", &[1u8, 2, 3, 4][..]), (b"glyf", &[5u8; 4][..])]);
        assert!(strip_sfnt_tables(&font, &[*b"EBDT"]).is_none());
        assert!(strip_sfnt_tables(b"ttcf....", &[*b"EBDT"]).is_none());
    }
}

/// Put `fallback` just after the custom primary face so Latin stays Tahoma
/// (or similar) while missing glyphs resolve before egui's box font.
fn prepend_after_primary(family: &mut Vec<String>, primary: &str, fallback: &str) {
    let idx = usize::from(family.first().map(String::as_str) == Some(primary));
    family.insert(idx, fallback.into());
}

/// Prefer Tahoma for UI text; fall back to Verdana / Liberation / Segoe.
fn load_tahoma() -> Option<Vec<u8>> {
    let mut paths: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Windows\Fonts\tahoma.ttf"),
        PathBuf::from("/usr/share/fonts/TTF/tahoma.ttf"),
        PathBuf::from("/usr/share/fonts/truetype/msttcorefonts/Tahoma.ttf"),
        PathBuf::from("/usr/share/fonts/truetype/msttcorefonts/tahoma.ttf"),
        PathBuf::from("/usr/share/wine/fonts/tahoma.ttf"),
        PathBuf::from("/usr/share/fonts/wine/tahoma.ttf"),
    ];
    if let Ok(windir) = std::env::var("WINDIR") {
        paths.push(PathBuf::from(windir).join("Fonts").join("tahoma.ttf"));
    }
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".fonts/tahoma.ttf"));
        paths.push(home.join(".local/share/fonts/tahoma.ttf"));
        paths.push(home.join(".wine/drive_c/windows/fonts/tahoma.ttf"));
        for compat in [
            home.join(".local/share/Steam/steamapps/compatdata"),
            home.join(".steam/steam/steamapps/compatdata"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/compatdata"),
        ] {
            if let Some(found) = tahoma_in_compatdata(&compat) {
                paths.push(found);
            }
        }
    }
    for path in &paths {
        if let Ok(bytes) = std::fs::read(path) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
    }
    fontconfig_family("Tahoma")
}

fn tahoma_in_compatdata(root: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten().take(80) {
        let font = entry.path().join("pfx/drive_c/windows/fonts/tahoma.ttf");
        if font.is_file() {
            return Some(font);
        }
    }
    None
}

/// `fc-match` only if it actually resolved to `family` (not a substitute).
fn fontconfig_family(family: &str) -> Option<Vec<u8>> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{family}\n%{file}", family])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines();
    let resolved = lines.next()?.trim();
    if !resolved.eq_ignore_ascii_case(family) {
        return None;
    }
    let file = lines.next()?.trim();
    let bytes = std::fs::read(file).ok()?;
    (!bytes.is_empty()).then_some(bytes)
}

fn load_first_font(paths: &[&str]) -> Option<Vec<u8>> {
    for path in paths {
        if let Ok(bytes) = std::fs::read(path) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
    }
    None
}
