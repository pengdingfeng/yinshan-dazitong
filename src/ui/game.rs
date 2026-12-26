use std::time::{Duration, Instant};

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Painter, Rect, Stroke, StrokeKind, Ui};

use super::chrome;
use super::fonts;
use super::paint::{self, BtnStyle};
use super::practice::{self, fmt_time, stat_tile};
use super::theme::*;
use crate::app::{make_game_record, DaziApp, GameState, Page};

const TILE: f32 = 46.0;
const TILE_THEMES: [(Color32, Color32); 6] = [
    (BLUE_TOP, BLUE_BOTTOM),
    (TEAL_TOP, TEAL_BOTTOM),
    (PURPLE_TOP, PURPLE_BOTTOM),
    (ROSE_TOP, ROSE_BOTTOM),
    (ORANGE_TOP, ORANGE_BOTTOM),
    (GREEN_T_TOP, GREEN_T_BOTTOM),
];

fn draw_playfield(p: &Painter, field: Rect, gs: &GameState, now: Instant) {
    paint::card(p, field);
    paint::grad_rect(
        p,
        field.shrink(2.0),
        16.0,
        Color32::from_rgb(0xF8, 0xFA, 0xFF),
        Color32::from_rgb(0xEC, 0xF2, 0xFC),
    );

    let ground_y = field.bottom() - 16.0;
    p.line_segment(
        [pos2(field.left() + 22.0, ground_y), pos2(field.right() - 22.0, ground_y)],
        Stroke::new(1.5, Color32::from_rgb(0xD9, 0xE3, 0xF0)),
    );

    let span_x = field.width() - 44.0 - TILE;
    let top_y = field.top() + 14.0;
    let bottom_y = ground_y - TILE;

    for d in &gs.drops {
        let x = field.left() + 22.0 + d.x.clamp(0.0, 1.0) * span_x;
        let y = top_y + d.y.clamp(0.0, 1.0) * (bottom_y - top_y);
        let r = Rect::from_min_size(pos2(x, y), vec2(TILE, TILE));
        let (ct, cb) = TILE_THEMES[d.color % TILE_THEMES.len()];
        let glyph = d.ch.to_ascii_uppercase().to_string();
        paint::icon_tile(p, r, 12.0, ct, cb, &glyph, 22.0);
        if d.y > 0.82 {
            p.rect(r, paint::cr(12.0), Color32::TRANSPARENT, Stroke::new(2.0, RED), StrokeKind::Inside);
        }
    }

    for pp in &gs.popups {
        let age = now.saturating_duration_since(pp.at).as_secs_f32();
        if age >= 0.7 {
            continue;
        }
        let alpha = (((1.0 - age / 0.7) * 255.0) as u8).max(0);
        let color = if pp.good {
            Color32::from_rgba_unmultiplied(0x16, 0xA3, 0x4A, alpha)
        } else {
            Color32::from_rgba_unmultiplied(0xDC, 0x26, 0x26, alpha)
        };
        let x = field.left() + 22.0 + pp.x.clamp(0.0, 1.0) * span_x + TILE * 0.5;
        let y = top_y + pp.y.clamp(0.0, 1.0) * (bottom_y - top_y) + TILE * 0.5 - age * 44.0;
        paint::text_bold(p, pos2(x, y), Align2::CENTER_CENTER, &pp.text, 15.0, color);
    }
}

pub fn show(ui: &mut Ui, app: &mut DaziApp) {
    let Page::Game(mut gs) = std::mem::replace(&mut app.page, Page::Home) else {
        return;
    };
    let now = Instant::now();
    let ctx = ui.ctx().clone();
    let events: Vec<egui::Event> = ctx.input(|i| i.events.clone());

    // ---- 1. 输入（字母键击落，Esc 退出）----
    if !gs.finished {
        for ev in &events {
            let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } = ev else {
                continue;
            };
            if modifiers.command || modifiers.ctrl || modifiers.alt {
                continue;
            }
            if *key == egui::Key::Escape {
                app.page = Page::Home;
                return;
            }
            if let Some(pk) = (*physical_key).and_then(practice::map_phys_key) {
                if let Some(ch) = pk.ch(modifiers.shift) {
                    gs.press_char(ch, now);
                }
            }
        }
    }

    // ---- 2. 推进 / 保存成绩 ----
    gs.advance(now, &mut app.rng);
    if gs.finished && !gs.saved {
        if let Some(r) = gs.result.clone() {
            app.history.push(make_game_record(&r));
        }
        gs.saved = true;
    }
    if gs.finished {
        for ev in &events {
            let egui::Event::Key { key, pressed: true, repeat: false, .. } = ev else {
                continue;
            };
            if *key == egui::Key::Enter {
                gs = GameState::new(app.history.best_game_score());
            } else if *key == egui::Key::Escape {
                app.page = Page::Home;
                return;
            }
        }
    }

    // ---- 3. 绘制 ----
    let full = ui.max_rect();
    let p = ui.painter().clone();
    paint::page_bg(&p, full);
    chrome::banner(ui);
    let c = paint::below_banner(full, 1080.0);
    let crumbs_y = c.top() + 17.0;
    let mut leave = chrome::breadcrumb(ui, c.left(), crumbs_y, &["首页", "打字游戏", "字母雨"], "game-back");
    paint::text(
        &p,
        pos2(c.right(), crumbs_y),
        Align2::RIGHT_CENTER,
        "按字母键击落 · 漏掉扣 1 条命 · Esc 退出",
        12.0,
        TEXT_FAINT,
    );

    let ty = c.top() + 44.0;
    let th = 64.0;
    let tw = (c.width() - 36.0) / 4.0;
    let score_s = gs.score.to_string();
    let combo_s = gs.combo.to_string();
    let lives_s = gs.lives.to_string();
    let time_s = fmt_time(gs.elapsed);
    let tiles: [(&str, Color32, Color32, &str, &str, &str); 4] = [
        ("分", ORANGE_TOP, ORANGE_BOTTOM, "得分", &score_s, ""),
        ("连", ROSE_TOP, ROSE_BOTTOM, "连击", &combo_s, "×"),
        ("命", GREEN_T_TOP, GREEN_T_BOTTOM, "生命", &lives_s, "条"),
        ("时", PURPLE_TOP, PURPLE_BOTTOM, "用时", &time_s, ""),
    ];
    for (i, (glyph, gt, gb, label, val, unit)) in tiles.iter().enumerate() {
        let r = Rect::from_min_size(pos2(c.left() + i as f32 * (tw + 12.0), ty), vec2(tw, th));
        stat_tile(&p, r, glyph, *gt, *gb, label, val, unit, None);
    }

    let field = Rect::from_min_size(
        pos2(c.left(), ty + th + 12.0),
        vec2(c.width(), (c.bottom() - (ty + th + 12.0)).max(200.0)),
    );
    draw_playfield(&p, field, &gs, now);

    // ---- 4. 结算弹层 ----
    if let Some(res) = gs.result.clone() {
        let screen = ui.max_rect();
        p.rect_filled(screen, paint::cr(0.0), OVERLAY);
        let modal = Rect::from_center_size(screen.center(), vec2(540.0, 430.0));
        p.rect_filled(
            modal.translate(vec2(0.0, 10.0)),
            paint::cr(22.0),
            Color32::from_rgba_premultiplied(0, 0, 0, 40),
        );
        p.rect(modal, paint::cr(22.0), CARD, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        let cx = modal.center().x;
        let medal = Rect::from_center_size(pos2(cx, modal.top() + 44.0), vec2(50.0, 50.0));
        paint::icon_tile(&p, medal, 25.0, ORANGE_TOP, ORANGE_BOTTOM, "★", 24.0);
        paint::text_bold(&p, pos2(cx, modal.top() + 92.0), Align2::CENTER_CENTER, "游戏结束！", 21.0, TEXT);
        paint::text(
            &p,
            pos2(cx, modal.top() + 116.0),
            Align2::CENTER_CENTER,
            "字母雨 · 击落掉落的字母",
            13.0,
            TEXT_DIM,
        );

        let big_txt = format!("{}", res.score);
        let big_g = p.layout_no_wrap(big_txt, FontId::new(56.0, fonts::bold()), ACCENT);
        let unit_g = p.layout_no_wrap("分".to_string(), FontId::new(14.0, fonts::regular()), TEXT_DIM);
        let total_w = big_g.size().x + 8.0 + unit_g.size().x;
        let bx = cx - total_w * 0.5;
        let by = modal.top() + 126.0;
        p.galley(pos2(bx, by), big_g.clone(), ACCENT);
        let uy = by + big_g.size().y - unit_g.size().y - 12.0;
        p.galley(pos2(bx + big_g.size().x + 8.0, uy), unit_g, TEXT_DIM);

        if res.new_best {
            paint::text_bold(
                &p,
                pos2(cx, modal.top() + 222.0),
                Align2::CENTER_CENTER,
                format!("新纪录！最高分 {}", res.best),
                12.5,
                GREEN,
            );
        } else {
            paint::text(
                &p,
                pos2(cx, modal.top() + 222.0),
                Align2::CENTER_CENTER,
                format!("最高分 {}", res.best),
                12.0,
                TEXT_DIM,
            );
        }

        let metrics_y = modal.top() + 252.0;
        let cols: [(&str, String); 4] = [
            ("最高连击", format!("{}", res.max_combo)),
            ("击落字母", format!("{}", res.hits)),
            ("失误次数", format!("{}", res.wrong + res.misses)),
            ("用时", format!("{:.1}s", res.duration_secs)),
        ];
        let mw = modal.width() - 80.0;
        for (i, (label, val)) in cols.iter().enumerate() {
            let col_cx = modal.left() + 40.0 + mw * (i as f32 + 0.5) / 4.0;
            paint::text(&p, pos2(col_cx, metrics_y), Align2::CENTER_CENTER, *label, 11.5, TEXT_DIM);
            paint::text_bold(&p, pos2(col_cx, metrics_y + 26.0), Align2::CENTER_CENTER, val, 18.0, TEXT);
        }
        let mis = if res.mistakes.is_empty() {
            "零失误".to_string()
        } else {
            let parts: Vec<String> = res
                .mistakes
                .iter()
                .take(4)
                .map(|(c, n)| format!("{}×{}", paint::key_caption(*c), n))
                .collect();
            format!("易错键：{}", parts.join(" · "))
        };
        paint::text(
            &p,
            pos2(cx, metrics_y + 56.0),
            Align2::CENTER_CENTER,
            format!("正确率 {:.0}% · {}", res.accuracy, mis),
            12.0,
            TEXT_DIM,
        );

        let bw = 132.0;
        let bh = 40.0;
        let gap = 12.0;
        let bx0 = cx - (bw * 2.0 + gap) * 0.5;
        let by_btn = modal.bottom() - 30.0 - bh;
        let r_again = Rect::from_min_size(pos2(bx0, by_btn), vec2(bw, bh));
        let r_home = Rect::from_min_size(pos2(bx0 + bw + gap, by_btn), vec2(bw, bh));
        if paint::button(ui, r_again, "game-again", "再来一局", 14.0, &BtnStyle::primary()).clicked() {
            gs = GameState::new(app.history.best_game_score());
        } else if paint::button(ui, r_home, "game-home", "返回首页", 14.0, &BtnStyle::ghost()).clicked() {
            leave = true;
        }
    }

    if leave {
        app.page = Page::Home;
    } else {
        let running = !gs.finished;
        app.page = Page::Game(gs);
        if running {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
}