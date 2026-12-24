//! Korean font loading for the egui shell.
//!
//! Startup prefers a readable OS Korean face, then falls back to the bundled
//! Pretendard Regular TTF. egui 0.38 parses faces with skrifa (`FontData::index`
//! selects a `.ttc` member) and panics if a configured font cannot be parsed, so
//! candidates are accepted only after SFNT/TTC validation and a Hangul cmap check.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily};

/// egui font key for the bundled Pretendard Regular face.
pub const BUNDLED_KOREAN_FONT_NAME: &str = "pretendard_regular";

/// egui font key used when a readable OS Korean face is installed.
pub const OS_KOREAN_FONT_NAME: &str = "os_korean";

const BUNDLED_PRETENDARD: &[u8] = include_bytes!("../assets/fonts/Pretendard-Regular.ttf");

const HANGUL_SYLLABLE: char = '가';
const HANGUL_JAMO: char = 'ㄱ';

/// Where the Korean UI face came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontSource {
    /// A system font file. `face_index` is the egui/`skrifa` collection index.
    Os {
        /// Filesystem path that was loaded.
        path: PathBuf,
        /// Face index inside a `.ttc` collection, or `0` for a standalone file.
        face_index: u32,
    },
    /// Bundled Pretendard Regular (SIL OFL 1.1), used when no OS face was readable.
    BundledPretendard,
}

/// Result of resolving Korean fonts, for startup logs and tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontInstallReport {
    /// Chosen Korean source. Pretendard is always registered as a fallback.
    pub source: FontSource,
}

impl FontInstallReport {
    /// True when a system Korean face was installed ahead of Pretendard.
    pub fn used_os_font(&self) -> bool {
        matches!(self.source, FontSource::Os { .. })
    }

    /// Path of the OS font when [`Self::used_os_font`] is true.
    pub fn os_path(&self) -> Option<&Path> {
        match &self.source {
            FontSource::Os { path, .. } => Some(path.as_path()),
            FontSource::BundledPretendard => None,
        }
    }
}

/// Platform Korean font paths, checked in order.
pub fn system_korean_font_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/System/Library/Fonts/AppleSDGothicNeo.ttc"));
        candidates.push(PathBuf::from(
            "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        ));
        candidates.push(PathBuf::from("/Library/Fonts/AppleGothic.ttf"));
    }

    #[cfg(target_os = "windows")]
    {
        let windir = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        push_unique(&mut candidates, windir.join("Fonts").join("malgun.ttf"));
        push_unique(
            &mut candidates,
            PathBuf::from(r"C:\Windows\Fonts\malgun.ttf"),
        );
    }

    #[cfg(target_os = "linux")]
    {
        candidates.push(PathBuf::from(
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        ));
        candidates.push(PathBuf::from(
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ));
        candidates.push(PathBuf::from(
            "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
        ));
        candidates.push(PathBuf::from("/usr/share/fonts/nanum/NanumGothic.ttf"));
        candidates.push(PathBuf::from(
            "/usr/share/fonts/truetype/noto/NotoSansKR-Regular.ttf",
        ));
        candidates.push(PathBuf::from(
            "/usr/share/fonts/opentype/noto/NotoSansKR-Regular.otf",
        ));
        candidates.push(PathBuf::from("/usr/share/fonts/truetype/un/UnDotum.ttf"));
    }

    candidates
}

/// Build egui font definitions from `candidates`, always registering Pretendard.
pub fn build_font_definitions(candidates: &[PathBuf]) -> FontDefinitions {
    build_font_definitions_with_report(candidates).0
}

/// Same as [`build_font_definitions`], plus the Korean source report.
pub fn build_font_definitions_with_report(
    candidates: &[PathBuf],
) -> (FontDefinitions, FontInstallReport) {
    let mut definitions = FontDefinitions::default();
    definitions.font_data.insert(
        BUNDLED_KOREAN_FONT_NAME.to_owned(),
        Arc::new(FontData::from_static(BUNDLED_PRETENDARD)),
    );

    let os_face = first_readable_os_korean_face(candidates);
    if let Some(face) = &os_face {
        let mut data = FontData::from_owned(face.bytes.clone());
        data.index = face.face_index;
        definitions
            .font_data
            .insert(OS_KOREAN_FONT_NAME.to_owned(), Arc::new(data));
    }

    if let Some(proportional) = definitions.families.get_mut(&FontFamily::Proportional) {
        if os_face.is_some() {
            proportional.insert(0, OS_KOREAN_FONT_NAME.to_owned());
            proportional.insert(1, BUNDLED_KOREAN_FONT_NAME.to_owned());
        } else {
            proportional.insert(0, BUNDLED_KOREAN_FONT_NAME.to_owned());
        }
    }

    if let Some(monospace) = definitions.families.get_mut(&FontFamily::Monospace) {
        if os_face.is_some() {
            monospace.push(OS_KOREAN_FONT_NAME.to_owned());
        }
        monospace.push(BUNDLED_KOREAN_FONT_NAME.to_owned());
    }

    let source = match os_face {
        Some(face) => FontSource::Os {
            path: face.path,
            face_index: face.face_index,
        },
        None => FontSource::BundledPretendard,
    };

    (definitions, FontInstallReport { source })
}

/// Install Korean-capable fonts on `ctx`. Call once at startup.
pub fn install_fonts(ctx: &egui::Context) -> FontInstallReport {
    let (definitions, report) =
        build_font_definitions_with_report(&system_korean_font_candidates());
    ctx.set_fonts(definitions);
    report
}

struct LoadedOsFace {
    path: PathBuf,
    face_index: u32,
    bytes: Vec<u8>,
}

fn first_readable_os_korean_face(candidates: &[PathBuf]) -> Option<LoadedOsFace> {
    for path in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        if let Some(face_index) = select_korean_face(&bytes) {
            return Some(LoadedOsFace {
                path: path.clone(),
                face_index,
                bytes,
            });
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn push_unique(candidates: &mut Vec<PathBuf>, path: PathBuf) {
    if !candidates.iter().any(|existing| existing == &path) {
        candidates.push(path);
    }
}

fn select_korean_face(data: &[u8]) -> Option<u32> {
    if !has_sfnt_magic(data) {
        return None;
    }

    let face_count = face_count(data)?;
    let mut best: Option<(u32, i32)> = None;
    for index in 0..face_count {
        let Some(face_offset) = face_offset(data, index) else {
            continue;
        };
        if !face_covers_korean(data, face_offset) {
            continue;
        }
        let score = face_preference_score(data, face_offset);
        match best {
            Some((_, best_score)) if score <= best_score => {}
            _ => best = Some((index, score)),
        }
    }
    best.map(|(index, _)| index)
}

fn has_sfnt_magic(data: &[u8]) -> bool {
    matches!(
        data.get(..4),
        Some(b"\0\x01\0\0" | b"OTTO" | b"true" | b"ttcf" | b"typ1")
    )
}

fn face_count(data: &[u8]) -> Option<u32> {
    if data.get(..4) == Some(b"ttcf") {
        let count = read_u32(data, 8)?;
        if count == 0 || count > 256 {
            return None;
        }
        Some(count)
    } else {
        Some(1)
    }
}

fn face_offset(data: &[u8], index: u32) -> Option<usize> {
    if data.get(..4) == Some(b"ttcf") {
        let offset = read_u32(data, 12 + usize::try_from(index).ok()?.checked_mul(4)?)? as usize;
        if offset.checked_add(12)? > data.len() {
            return None;
        }
        Some(offset)
    } else if index == 0 {
        Some(0)
    } else {
        None
    }
}

fn face_covers_korean(data: &[u8], face_offset: usize) -> bool {
    cmap_has_char(data, face_offset, HANGUL_SYLLABLE)
        && cmap_has_char(data, face_offset, HANGUL_JAMO)
}

fn face_preference_score(data: &[u8], face_offset: usize) -> i32 {
    let names = face_names(data, face_offset);
    let joined = names.join(" ").to_ascii_lowercase();
    let mut score = 0;
    if joined.contains("korean") || joined.contains("hangul") || has_kr_token(&joined) {
        score += 100;
    }
    if joined.contains("regular") {
        score += 20;
    }
    if joined.contains("bold")
        || joined.contains("black")
        || joined.contains("heavy")
        || joined.contains("thin")
        || joined.contains("light")
    {
        score -= 10;
    }
    if joined.contains("mono") {
        score -= 5;
    }
    score
}

fn has_kr_token(name: &str) -> bool {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == "kr")
}

fn face_names(data: &[u8], face_offset: usize) -> Vec<String> {
    let Some((name_offset, name_len)) = table_range(data, face_offset, *b"name") else {
        return Vec::new();
    };
    let Some(name_table) = bytes_at(data, name_offset, name_len) else {
        return Vec::new();
    };
    let Some(count) = read_u16(name_table, 2) else {
        return Vec::new();
    };
    let Some(string_offset) = read_u16(name_table, 4) else {
        return Vec::new();
    };

    let mut names = Vec::new();
    for i in 0..count {
        let record = 6 + usize::from(i) * 12;
        let Some(platform) = read_u16(name_table, record) else {
            break;
        };
        let Some(name_id) = read_u16(name_table, record + 6) else {
            break;
        };
        if !matches!(name_id, 1 | 2 | 4 | 16 | 17) {
            continue;
        }
        let Some(length) = read_u16(name_table, record + 8) else {
            break;
        };
        let Some(offset) = read_u16(name_table, record + 10) else {
            break;
        };
        let start = usize::from(string_offset) + usize::from(offset);
        let Some(raw) = bytes_at(name_table, start, usize::from(length)) else {
            continue;
        };
        if let Some(decoded) = decode_name(platform, raw) {
            names.push(decoded);
        }
    }
    names
}

fn decode_name(platform: u16, raw: &[u8]) -> Option<String> {
    if platform == 0 || platform == 3 {
        if !raw.len().is_multiple_of(2) {
            return None;
        }
        let mut utf16 = Vec::with_capacity(raw.len() / 2);
        for chunk in raw.as_chunks::<2>().0 {
            utf16.push(u16::from_be_bytes(*chunk));
        }
        String::from_utf16(&utf16).ok()
    } else {
        Some(raw.iter().map(|byte| char::from(*byte)).collect())
    }
}

fn cmap_has_char(data: &[u8], face_offset: usize, ch: char) -> bool {
    let Some((cmap_offset, cmap_len)) = table_range(data, face_offset, *b"cmap") else {
        return false;
    };
    let Some(cmap) = bytes_at(data, cmap_offset, cmap_len) else {
        return false;
    };
    let Some(num_tables) = read_u16(cmap, 2) else {
        return false;
    };
    let codepoint = u32::from(ch);
    for i in 0..num_tables {
        let record = 4 + usize::from(i) * 8;
        let Some(sub_offset) = read_u32(cmap, record + 4) else {
            return false;
        };
        let sub_offset = sub_offset as usize;
        if subtable_maps(cmap, sub_offset, codepoint) {
            return true;
        }
    }
    false
}

fn subtable_maps(cmap: &[u8], sub_offset: usize, codepoint: u32) -> bool {
    let Some(format) = read_u16(cmap, sub_offset) else {
        return false;
    };
    match format {
        4 => format4_maps(cmap, sub_offset, codepoint),
        12 => format12_maps(cmap, sub_offset, codepoint),
        _ => false,
    }
}

fn format4_maps(cmap: &[u8], sub_offset: usize, codepoint: u32) -> bool {
    if codepoint > 0xFFFF {
        return false;
    }
    let codepoint = codepoint as u16;
    let Some(seg_count) = read_u16(cmap, sub_offset + 6).map(|value| value / 2) else {
        return false;
    };
    if seg_count == 0 {
        return false;
    }
    let end_codes = sub_offset + 14;
    let start_codes = end_codes + usize::from(seg_count) * 2 + 2;
    let deltas = start_codes + usize::from(seg_count) * 2;
    let range_offsets = deltas + usize::from(seg_count) * 2;

    for i in 0..seg_count {
        let i = usize::from(i);
        let Some(end) = read_u16(cmap, end_codes + i * 2) else {
            return false;
        };
        let Some(start) = read_u16(cmap, start_codes + i * 2) else {
            return false;
        };
        if codepoint < start || codepoint > end {
            continue;
        }
        let Some(delta) = read_i16(cmap, deltas + i * 2) else {
            return false;
        };
        let Some(range_offset) = read_u16(cmap, range_offsets + i * 2) else {
            return false;
        };
        let glyph = if range_offset == 0 {
            (i32::from(codepoint) + i32::from(delta)) as u16
        } else {
            let glyph_addr = range_offsets
                + i * 2
                + usize::from(range_offset)
                + usize::from(codepoint - start) * 2;
            let Some(raw) = read_u16(cmap, glyph_addr) else {
                return false;
            };
            if raw == 0 {
                0
            } else {
                (i32::from(raw) + i32::from(delta)) as u16
            }
        };
        return glyph != 0;
    }
    false
}

fn format12_maps(cmap: &[u8], sub_offset: usize, codepoint: u32) -> bool {
    let Some(group_count) = read_u32(cmap, sub_offset + 12) else {
        return false;
    };
    if group_count > 1_000_000 {
        return false;
    }
    for i in 0..group_count {
        let group = sub_offset + 16 + (i as usize) * 12;
        let Some(start) = read_u32(cmap, group) else {
            return false;
        };
        let Some(end) = read_u32(cmap, group + 4) else {
            return false;
        };
        let Some(start_glyph) = read_u32(cmap, group + 8) else {
            return false;
        };
        if codepoint >= start && codepoint <= end {
            return start_glyph.saturating_add(codepoint - start) != 0;
        }
    }
    false
}

fn table_range(data: &[u8], face_offset: usize, tag: [u8; 4]) -> Option<(usize, usize)> {
    let magic = data.get(face_offset..face_offset + 4)?;
    if !matches!(magic, b"\0\x01\0\0" | b"OTTO" | b"true" | b"typ1") {
        return None;
    }
    let num_tables = read_u16(data, face_offset + 4)?;
    if num_tables == 0 || num_tables > 256 {
        return None;
    }
    for i in 0..num_tables {
        let record = face_offset + 12 + usize::from(i) * 16;
        let found = data.get(record..record + 4)?;
        if found != tag {
            continue;
        }
        let offset = read_u32(data, record + 8)? as usize;
        let length = read_u32(data, record + 12)? as usize;
        if offset.checked_add(length)? > data.len() {
            return None;
        }
        return Some((offset, length));
    }
    None
}

fn bytes_at(data: &[u8], offset: usize, len: usize) -> Option<&[u8]> {
    data.get(offset..offset.checked_add(len)?)
}

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = bytes_at(data, offset, 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_i16(data: &[u8], offset: usize) -> Option<i16> {
    let bytes = bytes_at(data, offset, 2)?;
    Some(i16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = bytes_at(data, offset, 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{FontFamily, FontId};
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    const SAMPLE: &str = "새 문서 빈 문서 한글 ABC 123 ㄱㄴㄷ 뷁똠";

    fn unique_temp_path(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "rust-metal-font-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    fn family_names(definitions: &FontDefinitions, family: FontFamily) -> Vec<String> {
        definitions
            .families
            .get(&family)
            .cloned()
            .unwrap_or_default()
    }

    fn wrap_ttf_as_ttc(ttf: &[u8]) -> Vec<u8> {
        let face_offset = 16u32;
        let mut out = Vec::with_capacity(ttf.len() + 16);
        out.extend_from_slice(b"ttcf");
        out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(&face_offset.to_be_bytes());
        out.extend_from_slice(ttf);

        let num_tables = u16::from_be_bytes([ttf[4], ttf[5]]);
        for i in 0..num_tables {
            let record = 16 + 12 + usize::from(i) * 16;
            let old = u32::from_be_bytes(out[record + 8..record + 12].try_into().unwrap());
            let new = old + face_offset;
            out[record + 8..record + 12].copy_from_slice(&new.to_be_bytes());
        }
        out
    }

    #[test]
    fn bundled_pretendard_is_registered_in_both_families() {
        let definitions = build_font_definitions(&[]);
        assert!(definitions.font_data.contains_key(BUNDLED_KOREAN_FONT_NAME));
        let proportional = family_names(&definitions, FontFamily::Proportional);
        let monospace = family_names(&definitions, FontFamily::Monospace);
        assert!(
            proportional
                .iter()
                .any(|name| name == BUNDLED_KOREAN_FONT_NAME)
        );
        assert!(
            monospace
                .iter()
                .any(|name| name == BUNDLED_KOREAN_FONT_NAME)
        );
        assert_eq!(
            proportional.first().map(String::as_str),
            Some(BUNDLED_KOREAN_FONT_NAME)
        );
        assert_eq!(monospace.first().map(String::as_str), Some("Hack"));
    }

    #[test]
    fn missing_os_candidates_fall_back_to_pretendard() {
        let missing = unique_temp_path("missing");
        let (definitions, report) = build_font_definitions_with_report(&[missing]);
        assert_eq!(report.source, FontSource::BundledPretendard);
        assert!(!definitions.font_data.contains_key(OS_KOREAN_FONT_NAME));
        let proportional = family_names(&definitions, FontFamily::Proportional);
        assert_eq!(
            proportional.first().map(String::as_str),
            Some(BUNDLED_KOREAN_FONT_NAME)
        );
    }

    #[test]
    fn valid_os_candidate_precedes_pretendard() {
        let path = unique_temp_path("os.ttf");
        fs::write(&path, BUNDLED_PRETENDARD).unwrap();
        let (definitions, report) = build_font_definitions_with_report(std::slice::from_ref(&path));
        let _ = fs::remove_file(&path);

        assert_eq!(
            report.source,
            FontSource::Os {
                path,
                face_index: 0
            }
        );
        let proportional = family_names(&definitions, FontFamily::Proportional);
        let monospace = family_names(&definitions, FontFamily::Monospace);
        assert_eq!(
            proportional.first().map(String::as_str),
            Some(OS_KOREAN_FONT_NAME)
        );
        assert_eq!(
            proportional.get(1).map(String::as_str),
            Some(BUNDLED_KOREAN_FONT_NAME)
        );
        assert_eq!(monospace.first().map(String::as_str), Some("Hack"));
        let os_mono = monospace
            .iter()
            .position(|name| name == OS_KOREAN_FONT_NAME)
            .unwrap();
        let bundled_mono = monospace
            .iter()
            .position(|name| name == BUNDLED_KOREAN_FONT_NAME)
            .unwrap();
        assert!(os_mono < bundled_mono);
        assert_eq!(
            definitions.font_data[OS_KOREAN_FONT_NAME].index, 0,
            "standalone TTF uses face index 0"
        );
    }

    #[test]
    fn corrupt_os_candidate_is_skipped() {
        let empty = unique_temp_path("empty.ttf");
        let html = unique_temp_path("html.ttf");
        let truncated = unique_temp_path("trunc.ttf");
        fs::write(&empty, []).unwrap();
        fs::write(&html, b"<html>not a font</html>").unwrap();
        fs::write(&truncated, &BUNDLED_PRETENDARD[..32]).unwrap();

        let (definitions, report) =
            build_font_definitions_with_report(&[empty.clone(), html.clone(), truncated.clone()]);
        let _ = fs::remove_file(&empty);
        let _ = fs::remove_file(&html);
        let _ = fs::remove_file(&truncated);

        assert_eq!(report.source, FontSource::BundledPretendard);
        assert!(!definitions.font_data.contains_key(OS_KOREAN_FONT_NAME));
    }

    #[test]
    fn ttc_candidate_selects_hangul_face_index() {
        let ttc = wrap_ttf_as_ttc(BUNDLED_PRETENDARD);
        assert_eq!(select_korean_face(&ttc), Some(0));

        let path = unique_temp_path("os.ttc");
        fs::write(&path, &ttc).unwrap();
        let (definitions, report) = build_font_definitions_with_report(std::slice::from_ref(&path));
        let _ = fs::remove_file(&path);

        match report.source {
            FontSource::Os { face_index, .. } => assert_eq!(face_index, 0),
            FontSource::BundledPretendard => panic!("wrapped Pretendard TTC should load"),
        }
        assert_eq!(definitions.font_data[OS_KOREAN_FONT_NAME].index, 0);

        let ctx = egui::Context::default();
        ctx.set_fonts(definitions);
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.label(SAMPLE);
        });
        output.drop_without_applying_deltas();
        ctx.fonts_mut(|fonts| {
            let font_id = FontId::proportional(16.0);
            assert!(fonts.has_glyphs(&font_id, SAMPLE));
        });
    }

    #[test]
    fn install_fonts_renders_korean_without_missing_glyphs() {
        let ctx = egui::Context::default();
        let report = install_fonts(&ctx);
        assert!(
            report.used_os_font() || report.source == FontSource::BundledPretendard,
            "install_fonts must report a Korean source"
        );

        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.label(SAMPLE);
        });
        output.drop_without_applying_deltas();

        ctx.fonts_mut(|fonts| {
            for font_id in [FontId::proportional(16.0), FontId::monospace(16.0)] {
                assert!(
                    fonts.has_glyphs(&font_id, SAMPLE),
                    "expected Hangul coverage in {font_id:?}"
                );
                for ch in SAMPLE.chars().filter(|ch| !ch.is_whitespace()) {
                    assert!(
                        fonts.has_glyph(&font_id, ch),
                        "missing glyph {ch:?} in {font_id:?}"
                    );
                    assert!(
                        fonts.glyph_width(&font_id, ch) > 0.0,
                        "zero advance for {ch:?} in {font_id:?}"
                    );
                }
            }
        });
    }

    #[test]
    fn existing_system_candidates_are_used_when_readable() {
        let readable: Vec<PathBuf> = system_korean_font_candidates()
            .into_iter()
            .filter(|path| {
                fs::read(path)
                    .ok()
                    .and_then(|bytes| select_korean_face(&bytes))
                    .is_some()
            })
            .collect();
        if readable.is_empty() {
            return;
        }

        let report = install_fonts(&egui::Context::default());
        assert!(
            report.used_os_font(),
            "readable OS Korean fonts were present: {readable:?}"
        );
    }
}
