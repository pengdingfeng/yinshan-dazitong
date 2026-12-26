use std::hash::Hash;

use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

use super::fonts;
use super::theme::*;

pub const BANNER_H: f32 = 88.0;

pub fn cr(r: f32) -> CornerRadius {
    CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)
}

/// 竖向线性渐变圆角矩形（三角扇实现，顶点颜色按 y 插值）
pub fn grad_rect(p: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let color_at = |y: f32| {
        let t = ((y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
        mix(top, bottom, t)
    };
    let mut pts: Vec<Pos2> = Vec::new();
    if r > 0.5 {
        let steps = 6;
        let corners = [
            (pos2(rect.left() + r, rect.top() + r), 180.0_f32),
            (pos2(rect.right() - r, rect.top() + r), 270.0),
            (pos2(rect.right() - r, rect.bottom() - r), 0.0),
            (pos2(rect.left() + r, rect.bottom() - r), 90.0),
        ];
        for (c, start) in corners {
            for i in 0..=steps {
                let a = (start + 90.0 * i as f32 / steps as f32).to_radians();
                pts.push(pos2(c.x + r * a.cos(), c.y + r * a.sin()));
            }
        }
    } else {
        pts = vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    let mut mesh = Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, color_at(center.y));
    for pt in &pts {
        mesh.colored_vertex(*pt, color_at(pt.y));
    }
    let n = pts.len() as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + j);
    }
    p.add(Shape::mesh(mesh));
}

/// 顶部高光条（圆角顶部，玻璃质感）
pub fn gloss_top(p: &Painter, rect: Rect, radius: f32, alpha: u8) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5).round() as u8;
    let h = rect.height() * 0.45;
    let hr = Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(rect.width() - 2.0, h));
    p.rect_filled(
        hr,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        Color32::from_white_alpha(alpha),
    );
}

/// 页面背景：顶部淡蓝 → 底部浅灰蓝
pub fn page_bg(p: &Painter, avail: Rect) {
    grad_rect(p, avail, 0.0, BG_TOP, BG);
}

/// 顶栏下方的内容区域
pub fn below_banner(avail: Rect, max_w: f32) -> Rect {
    let w = (avail.width() - 64.0).min(max_w).max(400.0);
    let x0 = avail.center().x - w * 0.5;
    Rect::from_min_size(
        Pos2::new(x0, avail.top() + BANNER_H + 14.0),
        Vec2::new(w, (avail.height() - BANNER_H - 30.0).max(100.0)),
    )
}

pub fn card(p: &Painter, rect: Rect) {
    p.rect_filled(rect.translate(Vec2::new(0.0, 3.0)), cr(18.0), SHADOW);
    p.rect(rect, cr(18.0), CARD, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
}

/// 小卡片（圆角 14，带轻阴影）
pub fn card_small(p: &Painter, rect: Rect) {
    p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), cr(14.0), SHADOW);
    p.rect(rect, cr(14.0), CARD, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
}

/// 渐变色圆角图标块 + 白色字符
pub fn icon_tile(p: &Painter, rect: Rect, radius: f32, top: Color32, bottom: Color32, glyph: &str, glyph_size: f32) {
    // 底部投影
    p.rect_filled(rect.translate(vec2(0.0, 3.0)), cr(radius), Color32::from_rgba_unmultiplied(bottom.r(), bottom.g(), bottom.b(), 70));
    grad_rect(p, rect, radius, top, bottom);
    gloss_top(p, rect, radius, 46);
    p.text(
        rect.center() + vec2(0.0, 1.0),
        Align2::CENTER_CENTER,
        glyph,
        FontId::new(glyph_size, fonts::bold()),
        Color32::WHITE,
    );
}

pub fn text(p: &Painter, pos: Pos2, anchor: Align2, s: impl ToString, size: f32, color: Color32) -> Rect {
    p.text(pos, anchor, s, FontId::new(size, fonts::regular()), color)
}

pub fn text_bold(p: &Painter, pos: Pos2, anchor: Align2, s: impl ToString, size: f32, color: Color32) -> Rect {
    p.text(pos, anchor, s, FontId::new(size, fonts::bold()), color)
}

/// 易错键字符的显示名：空格写「空格」，字母转大写
pub fn key_caption(c: char) -> String {
    if c == ' ' {
        "空格".to_string()
    } else {
        c.to_uppercase().to_string()
    }
}

/// 带渐变的圆角按钮绘制（在 rect 内画，返回交互响应）
pub fn paint_button(ui: &mut Ui, rect: Rect, id: impl Hash + std::fmt::Debug, label: &str, size: f32, style: &BtnStyle) -> Response {
    let resp = ui.interact(rect, ui.id().with(("btn", id)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let bg = if resp.hovered() { style.hover } else { style.bg };
    let r = (rect.height() * 0.5).min(14.0);
    let top = lighten(bg, 0.14);
    // 3D 底部边缘
    if style.raised {
        let edge = darken(bg, 0.22);
        p.rect(rect.translate(vec2(0.0, 2.5)), cr(r + 0.5), edge, Stroke::NONE, StrokeKind::Inside);
    }
    grad_rect(p, rect, r, top, bg);
    if style.raised {
        gloss_top(p, rect, r, 40);
    }
    if let Some(c) = style.border {
        p.rect(rect, cr(r), Color32::TRANSPARENT, Stroke::new(1.0, c), StrokeKind::Inside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label, FontId::new(size, fonts::regular()), style.fg);
    resp
}

pub struct BtnStyle {
    pub bg: Color32,
    pub hover: Color32,
    pub fg: Color32,
    pub border: Option<Color32>,
    pub raised: bool,
}

impl BtnStyle {
    pub fn primary() -> Self {
        Self { bg: ACCENT, hover: ACCENT_DARK, fg: Color32::WHITE, border: None, raised: true }
    }
    pub fn soft() -> Self {
        Self {
            bg: Color32::from_rgb(0xE4, 0xEE, 0xFE),
            hover: Color32::from_rgb(0xBF, 0xDB, 0xFE),
            fg: ACCENT_DARK,
            border: None,
            raised: true,
        }
    }
    pub fn ghost() -> Self {
        Self {
            bg: CARD,
            hover: Color32::from_rgb(0xF1, 0xF5, 0xF9),
            fg: TEXT_DIM,
            border: Some(CARD_BORDER),
            raised: false,
        }
    }
    pub fn danger_solid() -> Self {
        Self { bg: RED, hover: darken(RED, 0.15), fg: Color32::WHITE, border: None, raised: true }
    }
    pub fn white() -> Self {
        Self { bg: Color32::WHITE, hover: Color32::from_rgb(0xE8, 0xF0, 0xFF), fg: ACCENT_DARK, border: None, raised: true }
    }
    pub fn mint() -> Self {
        Self {
            bg: Color32::from_rgb(0xD9, 0xF7, 0xEA),
            hover: Color32::from_rgb(0xB5, 0xF0, 0xD8),
            fg: Color32::from_rgb(0x06, 0x78, 0x4A),
            border: None,
            raised: false,
        }
    }
    pub fn lilac() -> Self {
        Self {
            bg: Color32::from_rgb(0xEC, 0xE4, 0xFF),
            hover: Color32::from_rgb(0xDA, 0xCC, 0xFE),
            fg: Color32::from_rgb(0x5B, 0x21, 0xB6),
            border: None,
            raised: false,
        }
    }
}

pub fn button(ui: &mut Ui, rect: Rect, id: impl Hash + std::fmt::Debug, label: &str, size: f32, style: &BtnStyle) -> Response {
    paint_button(ui, rect, id, label, size, style)
}

pub fn hit(ui: &mut Ui, rect: Rect, id: impl Hash + std::fmt::Debug) -> Response {
    let resp = ui.interact(rect, ui.id().with(("hit", id)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn back_button(ui: &mut Ui, rect: Rect, id: impl Hash + std::fmt::Debug) -> Response {
    let resp = ui.interact(rect, ui.id().with(("back", id)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let p = ui.painter();
    let bg = if resp.hovered() { Color32::from_rgb(0xE3, 0xEE, 0xFE) } else { CARD };
    let border = if resp.hovered() { ACCENT } else { CARD_BORDER };
    p.rect_filled(rect.translate(vec2(0.0, 2.0)), cr(rect.height() * 0.5), SHADOW);
    p.rect(rect, cr(rect.height() * 0.5), bg, Stroke::new(1.0, border), StrokeKind::Inside);
    let chevron_col = if resp.hovered() { ACCENT } else { ACCENT_DARK };
    chevron_left(p, Pos2::new(rect.left() + 20.0, rect.center().y), 8.0, chevron_col, 2.0);
    p.text(
        Pos2::new(rect.left() + 32.0, rect.center().y),
        Align2::LEFT_CENTER,
        "返回",
        FontId::new(13.0, fonts::regular()),
        chevron_col,
    );
    resp
}

pub fn chevron_left(p: &Painter, center: Pos2, size: f32, color: Color32, w: f32) {
    let s = size * 0.5;
    p.line(
        vec![center + vec2(s, -s * 1.35), center + vec2(-s * 0.55, 0.0), center + vec2(s, s * 1.35)],
        Stroke::new(w, color),
    );
}
