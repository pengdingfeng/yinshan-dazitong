use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub fn regular() -> FontFamily {
    FontFamily::Name("cjk".into())
}

pub fn bold() -> FontFamily {
    FontFamily::Name("cjk_bold".into())
}

fn has_glyph(bytes: &[u8], index: u32) -> bool {
    use ab_glyph::Font;
    ab_glyph::FontRef::try_from_slice_and_index(bytes, index)
        .map(|f| f.glyph_id('中').0 != 0)
        .unwrap_or(false)
}

fn candidate_paths() -> Vec<PathBuf> {
    let mut v = vec![
        PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
        PathBuf::from("/System/Library/Fonts/STHeiti Medium.ttc"),
        PathBuf::from("/System/Library/Fonts/STHeiti Light.ttc"),
        PathBuf::from("/System/Library/Fonts/Supplemental/Arial Unicode.ttf"),
    ];
    // 新版 macOS 的 PingFang 放在 AssetsV2 资产目录，路径带哈希，做一次浅层发现
    if let Ok(rd) = fs::read_dir("/System/Library/AssetsV2") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.contains("Font") {
                continue;
            }
            if let Ok(rd2) = fs::read_dir(e.path()) {
                for e2 in rd2.flatten() {
                    let pf = e2.path().join("AssetData/PingFang.ttc");
                    if pf.exists() {
                        v.push(pf);
                    }
                }
            }
        }
    }
    v
}

fn find_cjk_font() -> Option<(Vec<u8>, u32, u32)> {
    for path in candidate_paths() {
        let Ok(bytes) = fs::read(&path) else { continue };
        let mut valid = Vec::new();
        for idx in 0..=6u32 {
            if has_glyph(&bytes, idx) {
                valid.push(idx);
            }
        }
        if let Some(&first) = valid.first() {
            let second = valid.get(1).copied().unwrap_or(first);
            return Some((bytes, first, second));
        }
    }
    None
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Some((bytes, reg_idx, bold_idx)) = find_cjk_font() {
        let mut reg = FontData::from_owned(bytes.clone());
        reg.index = reg_idx;
        let mut bld = FontData::from_owned(bytes);
        bld.index = bold_idx;
        fonts.font_data.insert("cjk".into(), Arc::new(reg));
        fonts.font_data.insert("cjk_bold".into(), Arc::new(bld));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "cjk".into());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("cjk".into());
        fonts
            .families
            .insert(FontFamily::Name("cjk".into()), vec!["cjk".into()]);
        fonts
            .families
            .insert(FontFamily::Name("cjk_bold".into()), vec!["cjk_bold".into()]);
    }
    ctx.set_fonts(fonts);
}
