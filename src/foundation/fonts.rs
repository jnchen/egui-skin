//! CJK / Simplified Chinese font loading for the gallery and host apps.
//!
//! egui's bundled fonts have no CJK coverage. This helper searches common
//! system locations (Noto Sans CJK, Source Han Sans, WenQuanYi, Droid
//! Fallback, Microsoft YaHei, PingFang) and installs the first hit as a
//! fallback on both proportional and monospace families.

use std::path::{Path, PathBuf};

use egui::{Context, FontData, FontDefinitions, FontFamily};

/// Candidate font files, most preferred first.
pub fn cjk_font_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Ok(custom) = std::env::var("EGUI_SKIN_CJK_FONT") {
        paths.push(PathBuf::from(custom));
    }

    const CANDIDATES: &[&str] = &[
        // Linux
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJKsc-Regular.otf",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.otf",
        "/usr/share/fonts/opentype/source-han-sans/SourceHanSansSC-Regular.otf",
        "/usr/share/fonts/adobe-source-han-sans/SourceHanSansSC-Regular.otf",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/truetype/arphic/uming.ttc",
        // Windows
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyh.ttf",
        "C:\\Windows\\Fonts\\simsun.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        // macOS
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
    ];
    for c in CANDIDATES {
        paths.push(PathBuf::from(c));
    }

    // Scan a few directories for Noto / Source Han files with variant names.
    for dir in [
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/usr/share/fonts/truetype",
        "/usr/share/fonts/opentype",
    ] {
        collect_cjk_in_dir(Path::new(dir), &mut paths, 0);
    }

    paths
}

fn collect_cjk_in_dir(dir: &Path, out: &mut Vec<PathBuf>, depth: u8) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_cjk_in_dir(&path, out, depth + 1);
            continue;
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let looks_cjk = name.contains("cjk")
            || name.contains("sourcehan")
            || name.contains("source-han")
            || name.contains("notosanssc")
            || name.contains("wqy")
            || name.contains("droid")
            || name.contains("uming")
            || name.contains("microhei");
        let ext_ok = name.ends_with(".ttf")
            || name.ends_with(".ttc")
            || name.ends_with(".otf")
            || name.ends_with(".otc");
        if looks_cjk && ext_ok && !out.iter().any(|p| p == &path) {
            out.push(path);
        }
    }
}

/// First readable CJK font on this machine, if any.
pub fn find_cjk_font() -> Option<(PathBuf, Vec<u8>)> {
    for path in cjk_font_candidates() {
        if let Ok(bytes) = std::fs::read(&path) {
            if bytes.len() > 1024 {
                return Some((path, bytes));
            }
        }
    }
    None
}

/// Install a CJK fallback into `ctx`. Returns the path that was loaded.
pub fn install_cjk_fonts(ctx: &Context) -> Option<PathBuf> {
    let (path, bytes) = find_cjk_font()?;
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("egui-skin-cjk".into(), FontData::from_owned(bytes).into());

    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.push("egui-skin-cjk".into());
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        family.push("egui-skin-cjk".into());
    }
    ctx.set_fonts(fonts);
    Some(path)
}

/// True when a CJK font can be located (does not install it).
#[allow(dead_code)]
pub fn cjk_font_available() -> bool {
    find_cjk_font().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_system_face_on_linux() {
        if cfg!(target_os = "linux") {
            assert!(
                find_cjk_font().is_some(),
                "expected a CJK font on this Linux image so the Chinese gallery can render"
            );
        }
    }
}
