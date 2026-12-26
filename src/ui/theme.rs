use eframe::egui::Color32;

use crate::engine::keymap::Finger;

pub const BG: Color32 = Color32::from_rgb(0xF1, 0xF5, 0xFA);
pub const BG_TOP: Color32 = Color32::from_rgb(0xE3, 0xEE, 0xFD);
pub const CARD: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const CARD_BORDER: Color32 = Color32::from_rgb(0xE2, 0xE8, 0xF0);
pub const ACCENT: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
pub const ACCENT_DARK: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xDB, 0xEA, 0xFE);
pub const TEXT: Color32 = Color32::from_rgb(0x1E, 0x29, 0x3B);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x64, 0x74, 0x8B);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x94, 0xA3, 0xB8);
pub const GREEN: Color32 = Color32::from_rgb(0x16, 0xA3, 0x4A);
pub const RED: Color32 = Color32::from_rgb(0xDC, 0x26, 0x26);
pub const RED_SOFT: Color32 = Color32::from_rgb(0xFE, 0xE2, 0xE2);
pub const AMBER: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
pub const KEY_NEUTRAL: Color32 = Color32::from_rgb(0xEE, 0xF2, 0xF7);
pub const SHADOW: Color32 = Color32::from_rgba_premultiplied(15, 23, 42, 18);
pub const OVERLAY: Color32 = Color32::from_rgba_premultiplied(15, 23, 42, 130);

// 顶栏渐变
pub const BANNER_TOP: Color32 = Color32::from_rgb(0x4E, 0x97, 0xFB);
pub const BANNER_BOTTOM: Color32 = Color32::from_rgb(0x1D, 0x4E, 0xD8);

// 功能色（图标块 / 统计图标用，上浅下深）
pub const BLUE_TOP: Color32 = Color32::from_rgb(0x60, 0xA5, 0xFA);
pub const BLUE_BOTTOM: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
pub const ORANGE_TOP: Color32 = Color32::from_rgb(0xFD, 0xC5, 0x6E);
pub const ORANGE_BOTTOM: Color32 = Color32::from_rgb(0xF5, 0x82, 0x0F);
pub const GREEN_T_TOP: Color32 = Color32::from_rgb(0x6E, 0xE7, 0xB7);
pub const GREEN_T_BOTTOM: Color32 = Color32::from_rgb(0x0F, 0x9F, 0x5B);
pub const TEAL_TOP: Color32 = Color32::from_rgb(0x5E, 0xEA, 0xD4);
pub const TEAL_BOTTOM: Color32 = Color32::from_rgb(0x0D, 0x94, 0x88);
pub const PURPLE_TOP: Color32 = Color32::from_rgb(0xC4, 0xB5, 0xFD);
pub const PURPLE_BOTTOM: Color32 = Color32::from_rgb(0x7C, 0x3A, 0xED);
pub const ROSE_TOP: Color32 = Color32::from_rgb(0xFD, 0xA4, 0xAF);
pub const ROSE_BOTTOM: Color32 = Color32::from_rgb(0xE1, 0x1D, 0x48);
pub const CYAN_TOP: Color32 = Color32::from_rgb(0x7D, 0xD3, 0xFC);
pub const CYAN_BOTTOM: Color32 = Color32::from_rgb(0x02, 0x84, 0xC7);

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

pub fn lighten(c: Color32, amount: f32) -> Color32 {
    mix(c, Color32::WHITE, amount)
}

pub fn finger_bg(f: Finger) -> Color32 {
    match f {
        Finger::LeftPinky => Color32::from_rgb(0xFB, 0xCF, 0xE8),
        Finger::LeftRing => Color32::from_rgb(0xFE, 0xD7, 0xAA),
        Finger::LeftMiddle => Color32::from_rgb(0xFE, 0xF0, 0x8A),
        Finger::LeftIndex => Color32::from_rgb(0xBB, 0xF7, 0xD0),
        Finger::RightIndex => Color32::from_rgb(0xBA, 0xE6, 0xFD),
        Finger::RightMiddle => Color32::from_rgb(0xC7, 0xD2, 0xFE),
        Finger::RightRing => Color32::from_rgb(0xE9, 0xD5, 0xFF),
        Finger::RightPinky => Color32::from_rgb(0xFE, 0xCA, 0xCA),
        Finger::Thumb => Color32::from_rgb(0xE2, 0xE8, 0xF0),
    }
}

pub fn finger_fg(f: Finger) -> Color32 {
    match f {
        Finger::LeftPinky => Color32::from_rgb(0x9D, 0x17, 0x4D),
        Finger::LeftRing => Color32::from_rgb(0x9A, 0x34, 0x12),
        Finger::LeftMiddle => Color32::from_rgb(0x85, 0x4D, 0x0E),
        Finger::LeftIndex => Color32::from_rgb(0x16, 0x65, 0x34),
        Finger::RightIndex => Color32::from_rgb(0x07, 0x59, 0x85),
        Finger::RightMiddle => Color32::from_rgb(0x37, 0x30, 0xA3),
        Finger::RightRing => Color32::from_rgb(0x6B, 0x21, 0xA8),
        Finger::RightPinky => Color32::from_rgb(0x99, 0x1B, 0x1B),
        Finger::Thumb => Color32::from_rgb(0x47, 0x55, 0x69),
    }
}

pub fn darken(c: Color32, amount: f32) -> Color32 {
    let f = |v: u8| (v as f32 * (1.0 - amount)).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}
