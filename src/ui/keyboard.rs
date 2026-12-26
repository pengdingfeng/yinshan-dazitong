use std::time::Instant;

use eframe::egui::{vec2, Align2, Color32, FontId, Rect, Stroke, StrokeKind, Ui};

use super::fonts;
use super::paint::{self, cr};
use super::theme::*;
use crate::engine::keymap::{key_rows, Finger, PhysKey};

#[derive(Clone, Copy)]
pub struct Flash {
    pub key: PhysKey,
    pub ok: bool,
    pub at: Instant,
}

#[derive(Default)]
pub struct KeyboardHint {
    pub next_key: Option<PhysKey>,
    pub next_shift: Option<PhysKey>,
    pub flash: Option<Flash>,
    pub now: Option<Instant>,
}

pub fn draw(ui: &Ui, card_rect: Rect, hint: &KeyboardHint) {
    let p = ui.painter();
    p.rect_filled(card_rect.translate(vec2(0.0, 3.0)), cr(18.0), SHADOW);
    paint::grad_rect(p, card_rect, 18.0, Color32::from_rgb(0xF4, 0xF5, 0xFF), Color32::from_rgb(0xE3, 0xE7, 0xF8));
    p.rect(
        card_rect,
        cr(18.0),
        Color32::TRANSPARENT,
        Stroke::new(1.0, Color32::from_rgb(0xD3, 0xDA, 0xF2)),
        StrokeKind::Inside,
    );

    let inner = card_rect.shrink2(vec2(18.0, 14.0));
    let gap = 5.0;
    // 每行合计 15 个单位宽度
    let unit = (inner.width() + gap) / 15.0;
    let key_h = ((inner.height() - gap * 4.0) / 5.0).clamp(20.0, 46.0);
    let total_h = key_h * 5.0 + gap * 4.0;
    let y0 = inner.center().y - total_h * 0.5;

    let now = hint.now.unwrap_or_else(Instant::now);
    let flash = hint
        .flash
        .filter(|f| now.saturating_duration_since(f.at).as_secs_f32() < 0.16);

    for (ri, row) in key_rows().iter().enumerate() {
        let row_units: f32 = row.iter().map(|k| k.width_units).sum();
        let mut x = inner.left() + (15.0 - row_units) * 0.5 * unit;
        let y = y0 + ri as f32 * (key_h + gap);
        for def in row {
            let w = def.width_units * unit - gap;
            let rect = Rect::from_min_size(eframe::egui::pos2(x, y), vec2(w, key_h));

            let is_next = hint.next_key == Some(def.key);
            let is_shift = hint.next_shift == Some(def.key);
            let flash_hit: Option<bool> = flash.filter(|f| f.key == def.key).map(|f| f.ok);

            let (bg, fg, stroke) = if let Some(ok) = flash_hit {
                let c = if ok { GREEN } else { RED };
                (c, Color32::WHITE, Stroke::new(1.5, darken(c, 0.25)))
            } else if is_next {
                (ACCENT, Color32::WHITE, Stroke::new(1.5, ACCENT_DARK))
            } else if is_shift {
                (AMBER, Color32::WHITE, Stroke::new(1.5, Color32::from_rgb(0xD9, 0x77, 0x06)))
            } else {
                let bg = def.finger.map(finger_bg).unwrap_or(KEY_NEUTRAL);
                let fg = def.finger.map(finger_fg).unwrap_or(TEXT_DIM);
                (bg, fg, Stroke::NONE)
            };

            let special = flash_hit.is_some() || is_next || is_shift;
            // 立体键帽：底边 + 渐变面 + 顶部高光
            let edge = if special { darken(bg, 0.28) } else { darken(bg, 0.18) };
            p.rect(rect.translate(vec2(0.0, 2.6)), cr(7.4), edge, Stroke::NONE, StrokeKind::Inside);
            paint::grad_rect(p, rect, 7.0, lighten(bg, if special { 0.16 } else { 0.38 }), bg);
            paint::gloss_top(p, rect, 7.0, if special { 46 } else { 76 });
            if special {
                p.rect(rect, cr(7.0), Color32::TRANSPARENT, stroke, StrokeKind::Inside);
            } else {
                p.rect(rect, cr(7.0), Color32::TRANSPARENT, Stroke::new(1.0, darken(bg, 0.12)), StrokeKind::Inside);
            }

            let single = def.label.chars().count() == 1;
            if single {
                let label = def.label.to_uppercase();
                let size = key_h * 0.40;
                if let Some(sh) = def.shifted_label {
                    let sh_color = if is_next || is_shift || flash_hit.is_some() {
                        fg
                    } else {
                        fg.gamma_multiply(0.72)
                    };
                    p.text(
                        rect.left_top() + vec2(6.0, 4.0),
                        Align2::LEFT_TOP,
                        sh,
                        FontId::new((key_h * 0.24).max(9.0), fonts::regular()),
                        sh_color,
                    );
                    p.text(
                        rect.center() + vec2(0.0, 3.0),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::new(size, fonts::regular()),
                        fg,
                    );
                } else {
                    p.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::new(size, fonts::regular()),
                        fg,
                    );
                }
                // F / J 定位凸起
                if matches!(def.key, PhysKey::F | PhysKey::J) && !is_next {
                    let c = rect.center_bottom() + vec2(0.0, -6.0);
                    p.line_segment([c + vec2(-6.0, 0.0), c + vec2(6.0, 0.0)], Stroke::new(2.0, fg));
                }
            } else {
                let base = if w < 46.0 {
                    (key_h * 0.20).max(8.5)
                } else {
                    key_h * 0.24
                };
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    def.label,
                    FontId::new(base, fonts::regular()),
                    fg,
                );
            }

            x += def.width_units * unit;
        }
    }
}

/// 图例：八个手指的配色
pub fn draw_legend(p: &eframe::egui::Painter, right_top: eframe::egui::Pos2) {
    const SHORT: [&str; 8] = ["小指", "无名", "中指", "食指", "食指", "中指", "无名", "小指"];
    // 从右往左排
    let mut x = right_top.x;
    let yc = right_top.y + 9.0;
    // 右手组
    let label_font = || FontId::new(11.5, fonts::regular());
    for i in (4..8).rev() {
        let f = Finger::LEGEND[i];
        let r = p.text(eframe::egui::pos2(x, yc), Align2::RIGHT_CENTER, SHORT[i], label_font(), TEXT_DIM);
        x = r.left() - 4.0;
        let sw = Rect::from_center_size(eframe::egui::pos2(x - 5.0, yc), vec2(10.0, 10.0));
        p.rect(sw, cr(3.0), finger_bg(f), Stroke::new(1.0, finger_fg(f)), StrokeKind::Inside);
        x = sw.left() - 12.0;
    }
    let r = p.text(eframe::egui::pos2(x, yc), Align2::RIGHT_CENTER, "右手", label_font(), TEXT_FAINT);
    x = r.left() - 16.0;
    // 左手组
    for i in (0..4).rev() {
        let f = Finger::LEGEND[i];
        let r = p.text(eframe::egui::pos2(x, yc), Align2::RIGHT_CENTER, SHORT[i], label_font(), TEXT_DIM);
        x = r.left() - 4.0;
        let sw = Rect::from_center_size(eframe::egui::pos2(x - 5.0, yc), vec2(10.0, 10.0));
        p.rect(sw, cr(3.0), finger_bg(f), Stroke::new(1.0, finger_fg(f)), StrokeKind::Inside);
        x = sw.left() - 12.0;
    }
    p.text(eframe::egui::pos2(x, yc), Align2::RIGHT_CENTER, "左手", label_font(), TEXT_FAINT);
}

/// 按错键热度渲染虚拟键盘：heat 为各物理键累计按错次数，颜色越深错得越多
pub fn draw_heat(ui: &Ui, card_rect: Rect, heat: &[(PhysKey, u32)]) {
    let p = ui.painter();
    p.rect_filled(card_rect.translate(vec2(0.0, 3.0)), cr(18.0), SHADOW);
    paint::grad_rect(p, card_rect, 18.0, Color32::from_rgb(0xF4, 0xF5, 0xFF), Color32::from_rgb(0xE3, 0xE7, 0xF8));
    p.rect(
        card_rect,
        cr(18.0),
        Color32::TRANSPARENT,
        Stroke::new(1.0, Color32::from_rgb(0xD3, 0xDA, 0xF2)),
        StrokeKind::Inside,
    );

    let inner = card_rect.shrink2(vec2(18.0, 14.0));
    let gap = 5.0;
    let unit = (inner.width() + gap) / 15.0;
    let key_h = ((inner.height() - gap * 4.0) / 5.0).clamp(20.0, 46.0);
    let total_h = key_h * 5.0 + gap * 4.0;
    let y0 = inner.center().y - total_h * 0.5;
    let max_n = heat.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
    let heat_of = |key: PhysKey| -> u32 { heat.iter().filter(|(k, _)| *k == key).map(|(_, n)| *n).sum() };

    for (ri, row) in key_rows().iter().enumerate() {
        let row_units: f32 = row.iter().map(|k| k.width_units).sum();
        let mut x = inner.left() + (15.0 - row_units) * 0.5 * unit;
        let y = y0 + ri as f32 * (key_h + gap);
        for def in row {
            let w = def.width_units * unit - gap;
            let rect = Rect::from_min_size(eframe::egui::pos2(x, y), vec2(w, key_h));
            let n = heat_of(def.key);
            let base = def.finger.map(finger_bg).unwrap_or(KEY_NEUTRAL);
            let t = (n as f32 / max_n as f32).clamp(0.0, 1.0);
            let bg = if n == 0 {
                base
            } else {
                mix(base, Color32::from_rgb(0xDC, 0x26, 0x26), 0.16 + 0.72 * t)
            };
            let fg = if t > 0.55 {
                Color32::WHITE
            } else {
                def.finger.map(finger_fg).unwrap_or(TEXT_DIM)
            };
            let edge = darken(bg, 0.2);
            p.rect(rect.translate(vec2(0.0, 2.6)), cr(7.4), edge, Stroke::NONE, StrokeKind::Inside);
            paint::grad_rect(p, rect, 7.0, lighten(bg, 0.18), bg);
            paint::gloss_top(p, rect, 7.0, 44);

            let single = def.label.chars().count() == 1;
            if single {
                let label = def.label.to_uppercase();
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::new(key_h * 0.40, fonts::regular()),
                    fg,
                );
            } else {
                let fs = if w < 46.0 {
                    (key_h * 0.20).max(8.5)
                } else {
                    key_h * 0.24
                };
                p.text(rect.center(), Align2::CENTER_CENTER, def.label, FontId::new(fs, fonts::regular()), fg);
            }
            if n > 0 {
                p.text(
                    rect.right_top() + vec2(-4.0, 2.0),
                    Align2::RIGHT_TOP,
                    format!("{n}"),
                    FontId::new(9.5, fonts::bold()),
                    fg,
                );
            }
            x += def.width_units * unit;
        }
    }
}
