use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::text::LayoutJob;
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontFamily, FontId, Galley, Painter, Rect, Stroke, StrokeKind, Ui};

use super::chrome;
use super::fonts;
use super::keyboard::{self, Flash, KeyboardHint};
use super::paint::{self, BtnStyle};
use super::theme::*;
use crate::app::{DaziApp, ExerciseKind, Page, PracticeState};
use crate::content::PinyinText;
use crate::engine::keymap::{finger_of, key_for_char, PhysKey};
use crate::engine::session::{CharState, TypeOutcome};

/// 中文目标线（字/分）
pub const TARGET_GOOD: f64 = 120.0;
pub const TARGET_ELITE: f64 = 200.0;

// 词格布局常量
const WG_PAD: f32 = 26.0;
const WG_PAGE_ROWS: usize = 4;
const WG_HANZI: f32 = 23.0;
const WG_PINYIN: f32 = 13.5;
const WG_HANZI_LINE: f32 = 30.0;
const WG_PINYIN_LINE: f32 = 18.0;
const WG_CELL_H: f32 = WG_HANZI_LINE + 2.0 + WG_PINYIN_LINE;
const WG_ROW_GAP: f32 = 14.0;
const WG_WORD_GAP: f32 = 13.0;
const WG_GRID_H: f32 = WG_PAGE_ROWS as f32 * WG_CELL_H + (WG_PAGE_ROWS - 1) as f32 * WG_ROW_GAP;
const WG_CARD_H: f32 = WG_GRID_H + WG_PAD * 2.0;

pub(crate) fn map_phys_key(k: egui::Key) -> Option<PhysKey> {
    use egui::Key as K;
    use PhysKey as P;
    Some(match k {
        K::Backtick => P::Backquote,
        K::Num1 => P::Digit1,
        K::Num2 => P::Digit2,
        K::Num3 => P::Digit3,
        K::Num4 => P::Digit4,
        K::Num5 => P::Digit5,
        K::Num6 => P::Digit6,
        K::Num7 => P::Digit7,
        K::Num8 => P::Digit8,
        K::Num9 => P::Digit9,
        K::Num0 => P::Digit0,
        K::Minus => P::Minus,
        K::Equals => P::Equal,
        K::Tab => P::Tab,
        K::Q => P::Q,
        K::W => P::W,
        K::E => P::E,
        K::R => P::R,
        K::T => P::T,
        K::Y => P::Y,
        K::U => P::U,
        K::I => P::I,
        K::O => P::O,
        K::P => P::P,
        K::OpenBracket => P::BracketLeft,
        K::CloseBracket => P::BracketRight,
        K::Backslash => P::Backslash,
        K::A => P::A,
        K::S => P::S,
        K::D => P::D,
        K::F => P::F,
        K::G => P::G,
        K::H => P::H,
        K::J => P::J,
        K::K => P::K,
        K::L => P::L,
        K::Semicolon => P::Semicolon,
        K::Quote => P::Quote,
        K::Enter => P::Enter,
        K::ShiftLeft => P::ShiftLeft,
        K::Z => P::Z,
        K::X => P::X,
        K::C => P::C,
        K::V => P::V,
        K::B => P::B,
        K::N => P::N,
        K::M => P::M,
        K::Comma => P::Comma,
        K::Period => P::Period,
        K::Slash => P::Slash,
        K::ShiftRight => P::ShiftRight,
        K::Space => P::Space,
        K::Backspace => P::Backspace,
        K::Escape => P::Escape,
        _ => return None,
    })
}

pub(crate) fn fmt_time(secs: f32) -> String {
    let s = secs.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn mono_size(len: usize) -> f32 {
    match len {
        0..=60 => 28.0,
        61..=160 => 26.0,
        161..=340 => 24.0,
        _ => 22.0,
    }
}

// ---------- 英文/单词/键位：等宽整段排版（按 4 行分页） ----------

#[allow(clippy::too_many_arguments)]
fn typing_galley(
    p: &Painter,
    chars: &[char],
    states: &[CharState],
    cursor: usize,
    finished: bool,
    from: usize,
    to: usize,
    fs: f32,
    line_h: f32,
    width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mono = FontId::new(fs, FontFamily::Monospace);
    for i in from..to {
        let ch = chars[i];
        let (color, bg) = match states.get(i).copied().unwrap_or(CharState::Pending) {
            CharState::Correct => (TEXT, Color32::TRANSPARENT),
            CharState::Wrong => (RED, RED_SOFT),
            CharState::Pending => (TEXT_FAINT, Color32::TRANSPARENT),
        };
        let (color, bg) = if i == cursor && !finished {
            if states.get(i).copied() == Some(CharState::Wrong) {
                (Color32::WHITE, RED)
            } else {
                (Color32::WHITE, ACCENT)
            }
        } else {
            (color, bg)
        };
        let fmt = egui::TextFormat {
            font_id: mono.clone(),
            color,
            background: bg,
            expand_bg: if bg == Color32::TRANSPARENT { 0.0 } else { 1.5 },
            line_height: Some(line_h),
            ..Default::default()
        };
        let mut buf = [0u8; 4];
        job.append(ch.encode_utf8(&mut buf), 0.0, fmt);
    }
    p.layout_job(job)
}

fn build_mono_galley(
    p: &Painter,
    chars: &[char],
    states: &[CharState],
    cursor: usize,
    finished: bool,
    width: f32,
) -> Arc<Galley> {
    let fs = mono_size(chars.len());
    let line_h = fs * 1.7;
    let chars_per_line = (width / (fs * 0.6)).max(20.0) as usize;
    let cap = chars_per_line * 4;
    let (from, to) = if chars.len() <= cap {
        (0, chars.len())
    } else {
        let mut s = if cursor >= cap { (cursor / cap) * cap } else { 0 };
        if s > 0 {
            let mut k = s;
            while k < cursor && chars[k] != ' ' {
                k += 1;
            }
            if k < cursor {
                s = k + 1;
            }
        }
        let mut e = (s + cap).min(chars.len());
        if e < chars.len() {
            let mut k = e;
            while k > cursor && chars[k - 1] != ' ' {
                k -= 1;
            }
            if k > cursor {
                e = k;
            }
        }
        (s, e)
    };
    typing_galley(p, chars, states, cursor, finished, from, to, fs, line_h, width)
}

// ---------- 中文拼音流：词格排版（汉字在上、拼音在下） ----------

struct WordGrid {
    rows: Vec<Vec<usize>>,
    widths: Vec<f32>,
    page_start: usize,
    pages: usize,
    cursor_word: usize,
}

fn layout_word_grid(p: &Painter, pt: &PinyinText, cursor: usize, width: f32) -> WordGrid {
    let han_font = FontId::new(WG_HANZI, fonts::bold());
    let py_font = FontId::new(WG_PINYIN, FontFamily::Monospace);
    let n = pt.phrases.len();
    let mut widths: Vec<f32> = Vec::with_capacity(n);
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut cur_row: Vec<usize> = Vec::new();
    let mut x = 0.0f32;
    for (i, ph) in pt.phrases.iter().enumerate() {
        let py = &pt.text[ph.start..ph.end];
        let hw = p.layout_no_wrap(ph.hanzi.clone(), han_font.clone(), TEXT_DIM).size().x;
        let pw = p.layout_no_wrap(py.to_string(), py_font.clone(), TEXT_FAINT).size().x;
        let w = hw.max(pw) + 2.0;
        widths.push(w);
        if !cur_row.is_empty() && x + w > width {
            rows.push(std::mem::take(&mut cur_row));
            x = 0.0;
        }
        cur_row.push(i);
        x += w + WG_WORD_GAP;
    }
    if !cur_row.is_empty() {
        rows.push(cur_row);
    }
    let mut cursor_word = n.saturating_sub(1);
    for (i, ph) in pt.phrases.iter().enumerate() {
        if cursor <= ph.end {
            cursor_word = i;
            break;
        }
    }
    let cur_row_idx = rows
        .iter()
        .position(|r| r.contains(&cursor_word))
        .unwrap_or(rows.len().saturating_sub(1));
    let pages = rows.len().div_ceil(WG_PAGE_ROWS).max(1);
    let page_start = (cur_row_idx / WG_PAGE_ROWS) * WG_PAGE_ROWS;
    WordGrid { rows, widths, page_start, pages, cursor_word }
}

#[allow(clippy::too_many_arguments)]
fn draw_word_grid(
    p: &Painter,
    card: Rect,
    pt: &PinyinText,
    states: &[CharState],
    cursor: usize,
    finished: bool,
    grid: &WordGrid,
    blind: bool,
) {
    let han_regular = FontId::new(WG_HANZI, fonts::regular());
    let han_bold = FontId::new(WG_HANZI, fonts::bold());
    let py_font = FontId::new(WG_PINYIN, FontFamily::Monospace);
    let x0 = card.left() + WG_PAD;
    let y0 = card.top() + WG_PAD;

    let end_row = (grid.page_start + WG_PAGE_ROWS).min(grid.rows.len());
    for (vis_i, ri) in (grid.page_start..end_row).enumerate() {
        let y = y0 + vis_i as f32 * (WG_CELL_H + WG_ROW_GAP);
        let mut x = x0;
        for &wi in &grid.rows[ri] {
            let ph = &pt.phrases[wi];
            let w = grid.widths[wi];
            let py = &pt.text[ph.start..ph.end];

            if !finished && wi == grid.cursor_word {
                let hl = Rect::from_min_max(pos2(x - 6.0, y - 3.0), pos2(x + w + 6.0, y + WG_CELL_H + 3.0));
                p.rect_filled(hl, paint::cr(10.0), Color32::from_rgb(0xE6, 0xF0, 0xFF));
            }
            let (hcolor, hfont) = if cursor >= ph.end {
                (GREEN, han_regular.clone())
            } else if cursor >= ph.start {
                (ACCENT, han_bold.clone())
            } else {
                (TEXT_DIM, han_regular.clone())
            };
            p.text(
                pos2(x + w * 0.5, y + WG_HANZI_LINE * 0.5),
                Align2::CENTER_CENTER,
                &ph.hanzi,
                hfont,
                hcolor,
            );

            let py_top = y + WG_HANZI_LINE + 2.0;
            if blind {
                // 盲打模式：不显示拼音，当前词用进度条反馈输入到第几个字母
                if !finished && wi == grid.cursor_word && cursor >= ph.start {
                    let total = (ph.end - ph.start).max(1) as f32;
                    let done = (cursor.min(ph.end) - ph.start) as f32;
                    let wrong_now = states.get(cursor).copied() == Some(CharState::Wrong);
                    let bar = Rect::from_min_size(pos2(x, py_top + WG_PINYIN_LINE * 0.5 - 2.5), vec2(w, 5.0));
                    p.rect_filled(bar, paint::cr(2.5), Color32::from_rgb(0xE2, 0xE8, 0xF0));
                    let fw = w * (done / total);
                    if fw > 0.5 {
                        p.rect_filled(
                            Rect::from_min_size(bar.min, vec2(fw, 5.0)),
                            paint::cr(2.5),
                            if wrong_now { RED } else { ACCENT },
                        );
                    }
                }
            } else {
                // 拼音逐字母着色
                let mut job = LayoutJob::default();
                job.wrap.max_width = f32::INFINITY;
                for (j, ch) in py.chars().enumerate() {
                    let g = ph.start + j;
                    let (color, bg) = if g < cursor {
                        (TEXT, Color32::TRANSPARENT)
                    } else if g == cursor && !finished {
                        if states.get(g).copied() == Some(CharState::Wrong) {
                            (Color32::WHITE, RED)
                        } else {
                            (Color32::WHITE, ACCENT)
                        }
                    } else {
                        (TEXT_FAINT, Color32::TRANSPARENT)
                    };
                    let fmt = egui::TextFormat {
                        font_id: py_font.clone(),
                        color,
                        background: bg,
                        expand_bg: if bg == Color32::TRANSPARENT { 0.0 } else { 1.5 },
                        line_height: Some(WG_PINYIN_LINE),
                        ..Default::default()
                    };
                    let mut buf = [0u8; 4];
                    job.append(ch.encode_utf8(&mut buf), 0.0, fmt);
                }
                let pg = p.layout_job(job);
                let px = x + (w - pg.size().x) * 0.5;
                p.galley(pos2(px, py_top), pg, TEXT);
            }

            // 词间空格的位置光标
            if !finished && cursor == ph.end && pt.text.as_bytes().get(ph.end) == Some(&b' ') {
                let sx = x + w + WG_WORD_GAP * 0.5 - 3.0;
                let sr = Rect::from_min_size(pos2(sx, py_top + 1.0), vec2(6.0, WG_PINYIN_LINE - 2.0));
                p.rect_filled(sr, paint::cr(2.0), ACCENT);
            }

            x += w + WG_WORD_GAP;
        }
    }
}

pub(crate) fn stat_tile(
    p: &Painter,
    r: Rect,
    glyph: &str,
    g_top: Color32,
    g_bottom: Color32,
    label: &str,
    value: &str,
    unit: &str,
    bar: Option<f32>,
) {
    paint::card_small(p, r);
    let ic = Rect::from_min_size(pos2(r.left() + 14.0, r.center().y - 19.0), vec2(38.0, 38.0));
    paint::icon_tile(p, ic, 19.0, g_top, g_bottom, glyph, 15.0);
    let tx = r.left() + 64.0;
    paint::text(p, pos2(tx, r.top() + 10.0), Align2::LEFT_TOP, label, 11.5, TEXT_DIM);
    let (value_bottom, value_size) = if bar.is_some() {
        (r.bottom() - 16.0, 19.0)
    } else {
        (r.bottom() - 10.0, 21.0)
    };
    let vr = paint::text_bold(p, pos2(tx, value_bottom), Align2::LEFT_BOTTOM, value, value_size, TEXT);
    if !unit.is_empty() {
        paint::text(p, pos2(vr.right() + 5.0, vr.bottom() - 4.0), Align2::LEFT_BOTTOM, unit, 11.5, TEXT_DIM);
    }
    if let Some(frac) = bar {
        let br = Rect::from_min_size(pos2(tx, r.bottom() - 8.0), vec2(r.width() - (tx - r.left()) - 14.0, 3.0));
        p.rect_filled(br, paint::cr(2.0), Color32::from_rgb(0xE2, 0xE8, 0xF0));
        let frac = frac.clamp(0.0, 1.0);
        if frac > 0.005 {
            let fw = (br.width() * frac).max(3.0);
            p.rect_filled(Rect::from_min_size(br.min, vec2(fw, 3.0)), paint::cr(2.0), ACCENT);
        }
    }
}

pub fn show(ui: &mut Ui, app: &mut DaziApp) {
    let Page::Practice(mut ps) = std::mem::replace(&mut app.page, Page::Home) else {
        return;
    };
    let now = Instant::now();
    let ctx = ui.ctx().clone();

    // ---- 1. 计时与输入 ----
    ps.session.tick(now);
    let finished = ps.session.is_finished();
    let mut want_restart = false;
    let mut want_home = false;
    let events: Vec<egui::Event> = ctx.input(|i| i.events.clone());

    if !finished {
        for ev in &events {
            let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } = ev else {
                continue;
            };
            if modifiers.command || modifiers.ctrl || modifiers.alt {
                continue;
            }
            if *key == egui::Key::Escape {
                want_restart = true;
                continue;
            }
            if *key == egui::Key::Backspace {
                ps.session.backspace();
                continue;
            }
            if let Some(pk) = (*physical_key).and_then(map_phys_key) {
                if let Some(ch) = pk.ch(modifiers.shift) {
                    match ps.session.type_char(ch, now) {
                        TypeOutcome::Blocked => ps.flash = Some((pk, false, now)),
                        TypeOutcome::Hit | TypeOutcome::Finished => {
                            if !ps.kind.is_test() {
                                ps.flash = Some((pk, true, now));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // ---- 2. 结算并保存 ----
    if ps.session.is_finished() && !ps.saved {
        let r = ps.session.result(now);
        if r.correct_chars > 0 {
            let mut rec = crate::app::make_record(&ps.kind, &r);
            if let Some(pt) = ps.pinyin.as_ref() {
                ps.wrong_words = crate::content::wrong_words_of(&r, pt);
                rec.wrong_words = ps.wrong_words.clone();
            }
            // 与上一次同模式成绩对比（对比后再入历史）
            ps.prev_delta = app
                .history
                .records
                .iter()
                .rev()
                .find(|h| h.mode == rec.mode)
                .map(|h| rec.speed - h.speed);
            app.history.push(rec);
        }
        ps.result = Some(r);
        ps.saved = true;
    }
    let finished = ps.session.is_finished();
    if finished {
        for ev in &events {
            let egui::Event::Key { key, pressed: true, repeat: false, .. } = ev else {
                continue;
            };
            if *key == egui::Key::Enter {
                want_restart = true;
            }
            if *key == egui::Key::Escape {
                want_home = true;
            }
        }
    }

    if want_home {
        app.page = Page::Home;
        return;
    }
    if want_restart {
        ps = PracticeState::new(ps.kind.clone(), &mut app.rng);
    }

    // ---- 3. 绘制 ----
    let full = ui.max_rect();
    let p = ui.painter().clone();
    paint::page_bg(&p, full);
    chrome::banner(ui);
    let c = paint::below_banner(full, 1080.0);
    let finished = ps.session.is_finished();

    // 面包屑导航
    let crumbs_y = c.top() + 17.0;
    let group = match &ps.kind {
        ExerciseKind::Pinyin => "拼音打字",
        ExerciseKind::KeyDrill(_) | ExerciseKind::Words | ExerciseKind::Article(_) | ExerciseKind::Test { .. } => "英文打字",
        _ => "中文打字",
    };
    let title = ps.kind.title();
    let parts = ["首页", group, title.as_str()];
    let mut leave = chrome::breadcrumb(ui, c.left(), crumbs_y, &parts, "practice-back");
    let esc_rect = if !finished {
        Some(paint::text(
            &p,
            pos2(c.right(), crumbs_y),
            Align2::RIGHT_CENTER,
            "Esc 重新开始",
            12.0,
            TEXT_FAINT,
        ))
    } else {
        None
    };
    // 盲打开关（仅拼音类练习）
    let mut blind = app.blind_mode && ps.pinyin.is_some() && !finished;
    let mut info_right = esc_rect.map(|r| r.left()).unwrap_or(c.right());
    if !finished && ps.pinyin.is_some() {
        if let Some(er) = esc_rect {
            let tog = Rect::from_min_size(pos2(er.left() - 12.0 - 96.0, crumbs_y - 14.0), vec2(96.0, 28.0));
            let label = if blind { "盲打 · 开" } else { "盲打 · 关" };
            let style = if blind { BtnStyle::soft() } else { BtnStyle::ghost() };
            if paint::button(ui, tog, "blind-toggle", label, 12.0, &style).clicked() {
                app.blind_mode = !app.blind_mode;
                blind = app.blind_mode && ps.pinyin.is_some() && !finished;
            }
            info_right = tog.left();
        }
    }

    // 指标条
    let ty = c.top() + 44.0;
    let th = 64.0;
    let tw = (c.width() - 36.0) / 4.0;
    let (speed_val, speed_unit) = if ps.kind.is_pinyin() {
        (format!("{:.0}", ps.session.units_per_min(now)), "字/分")
    } else {
        (format!("{:.0}", ps.session.wpm(now)), "WPM")
    };
    let acc = format!("{:.0}%", ps.session.accuracy());
    let errs = format!("{}", ps.session.wrong_keystrokes());
    let (time_val, time_label, time_frac) = if let Some(secs) = ps.kind.test_secs() {
        let total = secs as f32;
        let elapsed = ps.session.elapsed(now).as_secs_f32();
        let remain = (total - elapsed).max(0.0);
        (fmt_time(remain), "剩余时间", Some(remain / total))
    } else {
        (fmt_time(ps.session.elapsed(now).as_secs_f32()), "用时", None)
    };
    let tiles: [(&str, Color32, Color32, &str, &str, &str, Option<f32>); 4] = [
        ("速", ORANGE_TOP, ORANGE_BOTTOM, "速度", &speed_val, speed_unit, None),
        ("准", GREEN_T_TOP, GREEN_T_BOTTOM, "正确率", &acc, "", None),
        ("误", ROSE_TOP, ROSE_BOTTOM, "错误按键", &errs, "", None),
        ("时", PURPLE_TOP, PURPLE_BOTTOM, time_label, &time_val, "", time_frac),
    ];
    for (i, (glyph, gt, gb, label, val, unit, bar)) in tiles.iter().enumerate() {
        let r = Rect::from_min_size(pos2(c.left() + i as f32 * (tw + 12.0), ty), vec2(tw, th));
        stat_tile(&p, r, glyph, *gt, *gb, label, val, unit, *bar);
    }

    // 文本卡片
    let card_y = ty + th + 12.0;
    let cursor = ps.session.cursor();
    let chars = ps.session.chars();
    let states = ps.session.states();
    let text_card: Rect;
    if let Some(pt) = ps.pinyin.as_ref() {
        // 拼音流（词语 / 中文文章 / 常见句子 / 常见对话）：词格排版
        let grid = layout_word_grid(&p, pt, cursor, c.width() - WG_PAD * 2.0);
        if grid.pages > 1 && !finished {
            if let Some(er) = esc_rect {
                let page_info = format!("第 {}/{} 页", grid.page_start / WG_PAGE_ROWS + 1, grid.pages);
                let _ = er;
                paint::text(
                    &p,
                    pos2(info_right - 14.0, crumbs_y),
                    Align2::RIGHT_CENTER,
                    page_info,
                    12.0,
                    TEXT_FAINT,
                );
            }
        }
        text_card = Rect::from_min_size(pos2(c.left(), card_y), vec2(c.width(), WG_CARD_H));
        paint::card(&p, text_card);
        draw_word_grid(&p, text_card, pt, states, cursor, finished, &grid, blind);
    } else {
        // 英文 / 键位 / 单词：等宽整段
        let g = build_mono_galley(&p, chars, states, cursor, finished, c.width() - 56.0);
        let card_h = (g.size().y + 56.0).max(146.0);
        text_card = Rect::from_min_size(pos2(c.left(), card_y), vec2(c.width(), card_h));
        paint::card(&p, text_card);
        let y_text = text_card.top() + (card_h - g.size().y) * 0.5;
        p.galley(pos2(text_card.left() + 28.0, y_text), g, TEXT);
    }

    // 下一键提示 + 图例
    let hint_y = text_card.bottom() + 10.0;
    let expected = ps.session.expected();
    let (next_key, next_shift) = if finished || blind {
        (None, None)
    } else if let Some(ch) = expected {
        match key_for_char(ch) {
            Some((k, need_shift)) => {
                let sh = if need_shift {
                    let is_left = finger_of(k).map(|f| f.is_left()).unwrap_or(true);
                    Some(if is_left { PhysKey::ShiftRight } else { PhysKey::ShiftLeft })
                } else {
                    None
                };
                (Some(k), sh)
            }
            None => (None, None),
        }
    } else {
        (None, None)
    };

    if let Some(k) = next_key {
        let finger = finger_of(k);
        p.circle_filled(pos2(c.left() + 6.0, hint_y + 10.0), 5.0, finger.map(finger_fg).unwrap_or(TEXT_DIM));
        let mut x = c.left() + 18.0;
        let r = paint::text(&p, pos2(x, hint_y + 10.0), Align2::LEFT_CENTER, "下一键", 13.0, TEXT_DIM);
        x = r.right() + 10.0;
        if k == PhysKey::Space {
            let r = paint::text_bold(&p, pos2(x, hint_y + 10.0), Align2::LEFT_CENTER, "空格", 14.0, ACCENT_DARK);
            x = r.right();
        } else if next_shift.is_some() {
            let r = paint::text_bold(&p, pos2(x, hint_y + 10.0), Align2::LEFT_CENTER, "Shift +", 13.5, AMBER);
            x = r.right() + 5.0;
            let ch = expected.map(|c| c.to_string()).unwrap_or_default();
            let r = paint::text_bold(&p, pos2(x, hint_y + 10.0), Align2::LEFT_CENTER, ch, 14.0, ACCENT_DARK);
            x = r.right();
        } else {
            let ch = expected.map(|c| c.to_ascii_uppercase().to_string()).unwrap_or_default();
            let r = paint::text_bold(&p, pos2(x, hint_y + 10.0), Align2::LEFT_CENTER, ch, 14.0, ACCENT_DARK);
            x = r.right();
        }
        if let Some(f) = finger {
            paint::text(&p, pos2(x + 8.0, hint_y + 10.0), Align2::LEFT_CENTER, format!("·  {}", f.label()), 13.0, TEXT_DIM);
        }
    } else if blind && !finished {
        paint::text(
            &p,
            pos2(c.left() + 6.0, hint_y + 10.0),
            Align2::LEFT_CENTER,
            "盲打模式：已隐藏拼音与下一键提示，凭记忆输入",
            12.5,
            TEXT_DIM,
        );
    }
    keyboard::draw_legend(&p, pos2(c.right(), hint_y + 1.0));

    // 虚拟键盘
    let kb_top = hint_y + 24.0;
    let kb_h = (c.bottom() - kb_top).clamp(140.0, 420.0);
    let kb_rect = Rect::from_min_size(pos2(c.left(), kb_top), vec2(c.width(), kb_h));
    let flash = ps
        .flash
        .filter(|(_, _, at)| now.saturating_duration_since(*at).as_secs_f32() < 0.16)
        .map(|(k, ok, at)| Flash { key: k, ok, at });
    keyboard::draw(ui, kb_rect, &KeyboardHint { next_key, next_shift, flash, now: Some(now) });

    // 结算弹层
    if let Some(res) = ps.result.clone() {
        let screen = ui.max_rect();
        p.rect_filled(screen, paint::cr(0.0), OVERLAY);
        let modal = Rect::from_center_size(screen.center(), vec2(540.0, 446.0));
        p.rect_filled(
            modal.translate(vec2(0.0, 10.0)),
            paint::cr(22.0),
            Color32::from_rgba_premultiplied(0, 0, 0, 40),
        );
        p.rect(modal, paint::cr(22.0), CARD, Stroke::new(1.0, CARD_BORDER), StrokeKind::Inside);
        let cx = modal.center().x;
        let title = if res.timed_out {
            "时间到！"
        } else if ps.kind.is_test() {
            "测试完成！"
        } else {
            "练习完成！"
        };
        // 顶部奖章
        let medal = Rect::from_center_size(pos2(cx, modal.top() + 44.0), vec2(50.0, 50.0));
        paint::icon_tile(&p, medal, 25.0, ORANGE_TOP, ORANGE_BOTTOM, "★", 24.0);
        paint::text_bold(&p, pos2(cx, modal.top() + 92.0), Align2::CENTER_CENTER, title, 21.0, TEXT);
        paint::text(&p, pos2(cx, modal.top() + 116.0), Align2::CENTER_CENTER, ps.kind.title(), 13.0, TEXT_DIM);

        // 大数字
        let big_txt = format!("{:.0}", ps.speed_of(&res));
        let big_g = p.layout_no_wrap(big_txt, FontId::new(56.0, fonts::bold()), ACCENT);
        let unit_g = p.layout_no_wrap(ps.speed_unit().to_string(), FontId::new(14.0, fonts::regular()), TEXT_DIM);
        let total_w = big_g.size().x + 8.0 + unit_g.size().x;
        let bx = cx - total_w * 0.5;
        let by = modal.top() + 126.0;
        p.galley(pos2(bx, by), big_g.clone(), ACCENT);
        let uy = by + big_g.size().y - unit_g.size().y - 12.0;
        p.galley(pos2(bx + big_g.size().x + 8.0, uy), unit_g, TEXT_DIM);

        // 指标格
        let metrics_y = modal.top() + 252.0;
        let last_col = if ps.kind.is_pinyin() {
            let total_units: u32 = ps
                .pinyin
                .as_ref()
                .map(|pt| pt.unit_marks.iter().map(|(_, n)| *n).sum())
                .unwrap_or(0);
            ("完成汉字", format!("{}/{}", res.units, total_units))
        } else {
            ("原始速度", format!("{:.0} WPM", res.raw_wpm))
        };
        let cols: [(&str, String); 4] = [
            ("正确率", format!("{:.0}%", res.accuracy)),
            ("错误按键", format!("{}", res.wrong_keystrokes)),
            ("用时", format!("{:.1}s", res.duration_secs)),
            last_col,
        ];
        let mw = modal.width() - 80.0;
        for (i, (label, val)) in cols.iter().enumerate() {
            let col_cx = modal.left() + 40.0 + mw * (i as f32 + 0.5) / 4.0;
            paint::text(&p, pos2(col_cx, metrics_y), Align2::CENTER_CENTER, *label, 11.5, TEXT_DIM);
            paint::text_bold(&p, pos2(col_cx, metrics_y + 26.0), Align2::CENTER_CENTER, val, 18.0, TEXT);
        }

        // 与上次同类成绩对比
        if let Some(d) = ps.prev_delta.filter(|d| d.abs() >= 0.5) {
            let (msg, color) = if d > 0.0 {
                (format!("较上次 +{:.0} {}", d, ps.speed_unit()), GREEN)
            } else {
                (format!("较上次 {:.0} {}", d, ps.speed_unit()), RED)
            };
            paint::text(&p, pos2(cx, modal.top() + 222.0), Align2::CENTER_CENTER, msg, 12.0, color);
        }

        // 中文目标线与本组易错键
        let mut note_y = metrics_y + 56.0;
        if ps.kind.is_pinyin() {
            let v = ps.speed_of(&res);
            let (msg, color) = if v >= TARGET_ELITE {
                (format!("达到 {:.0} 字/分 优秀线", TARGET_ELITE), GREEN)
            } else if v >= TARGET_GOOD {
                (format!("达到 {:.0} 字/分 目标线", TARGET_GOOD), GREEN)
            } else {
                (format!("目标 {:.0} 字/分，还差 {:.0} 字/分", TARGET_GOOD, (TARGET_GOOD - v).max(0.0)), TEXT_DIM)
            };
            paint::text(&p, pos2(cx, note_y), Align2::CENTER_CENTER, msg, 12.5, color);
            note_y += 23.0;
        }
        let (mis_text, mis_color) = if res.mistakes.is_empty() {
            ("本组零失误".to_string(), GREEN)
        } else {
            let parts: Vec<String> = res
                .mistakes
                .iter()
                .take(4)
                .map(|(c, n)| format!("{}×{}", paint::key_caption(*c), n))
                .collect();
            (format!("易错键：{}", parts.join(" · ")), TEXT_DIM)
        };
        paint::text(&p, pos2(cx, note_y), Align2::CENTER_CENTER, mis_text, 12.0, mis_color);
        if !ps.wrong_words.is_empty() {
            note_y += 23.0;
            let ww: Vec<String> = ps.wrong_words.iter().take(3).map(|(h, _, _)| h.clone()).collect();
            paint::text(
                &p,
                pos2(cx, note_y),
                Align2::CENTER_CENTER,
                format!("错词：{}", ww.join(" · ")),
                12.0,
                TEXT_DIM,
            );
        }

        // 按钮（有错词时多一个「重练错词」）
        let has_ww = !ps.wrong_words.is_empty();
        let bw = if has_ww { 104.0 } else { 132.0 };
        let bh = 40.0;
        let gap = if has_ww { 8.0 } else { 12.0 };
        let n = if has_ww { 4.0 } else { 3.0 };
        let total = bw * n + gap * (n - 1.0);
        let bx0 = cx - total * 0.5;
        let by_btn = modal.bottom() - 30.0 - bh;
        let fs = if has_ww { 13.5 } else { 14.0 };
        let r_again = Rect::from_min_size(pos2(bx0, by_btn), vec2(bw, bh));
        let r_next = Rect::from_min_size(pos2(bx0 + bw + gap, by_btn), vec2(bw, bh));
        let r_ww = has_ww.then(|| Rect::from_min_size(pos2(bx0 + (bw + gap) * 2.0, by_btn), vec2(bw, bh)));
        let home_x = bx0 + (bw + gap) * if has_ww { 3.0 } else { 2.0 };
        let r_home = Rect::from_min_size(pos2(home_x, by_btn), vec2(bw, bh));
        let c_again = paint::button(ui, r_again, "res-again", "再练一次", fs, &BtnStyle::primary()).clicked();
        let c_next = paint::button(ui, r_next, "res-next", "换一组", fs, &BtnStyle::soft()).clicked();
        let c_ww = r_ww
            .map(|r| paint::button(ui, r, "res-wrong", "重练错词", fs, &BtnStyle::mint()).clicked())
            .unwrap_or(false);
        let c_home = paint::button(ui, r_home, "res-home", "返回首页", fs, &BtnStyle::ghost()).clicked();
        if c_again {
            ps = PracticeState::new(ps.kind.clone(), &mut app.rng);
        } else if c_next {
            let next_kind = ps.kind.next_group(&mut app.rng);
            ps = PracticeState::new(next_kind, &mut app.rng);
        } else if c_ww {
            let words: Vec<(String, String)> = ps.wrong_words.iter().map(|(h, p, _)| (h.clone(), p.clone())).collect();
            ps = PracticeState::new(ExerciseKind::WrongWords(words), &mut app.rng);
        } else if c_home {
            leave = true;
        }
    }

    if leave {
        app.page = Page::Home;
    } else {
        app.page = Page::Practice(ps);
    }
    if let Page::Practice(ps) = &app.page {
        if !ps.session.is_finished() {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }
}
