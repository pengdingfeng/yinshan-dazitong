use std::collections::HashMap;
use std::time::{Duration, Instant};

use eframe::egui::{pos2, vec2, Align2, Color32, Painter, Pos2, Rect, Stroke, Ui};

use super::chrome;
use super::fonts;
use super::keyboard;
use super::paint::{self, BtnStyle};
use super::theme::*;
use crate::app::{ChartTab, DaziApp, ExerciseKind, Page};
use crate::engine::keymap::{key_for_char, PhysKey};
use crate::store::{format_ts, Record};

const PAGE_SIZE: usize = 7;

fn stat_tile(p: &Painter, r: Rect, glyph: &str, g_top: Color32, g_bottom: Color32, label: &str, value: &str, unit: &str) {
    paint::card_small(p, r);
    let ic = Rect::from_min_size(pos2(r.left() + 14.0, r.center().y - 19.0), vec2(38.0, 38.0));
    paint::icon_tile(p, ic, 19.0, g_top, g_bottom, glyph, 15.0);
    let tx = r.left() + 64.0;
    paint::text(p, pos2(tx, r.top() + 10.0), Align2::LEFT_TOP, label, 11.5, TEXT_DIM);
    let vr = paint::text_bold(p, pos2(tx, r.bottom() - 10.0), Align2::LEFT_BOTTOM, value, 21.0, TEXT);
    if !unit.is_empty() {
        paint::text(p, pos2(vr.right() + 5.0, vr.bottom() - 4.0), Align2::LEFT_BOTTOM, unit, 11.5, TEXT_DIM);
    }
}

fn draw_chart(p: &Painter, card: Rect, data: &[Record], plot_right: f32) {
    let plot = Rect::from_min_max(
        pos2(card.left() + 54.0, card.top() + 50.0),
        pos2(plot_right, card.bottom() - 30.0),
    );
    let max_v = data.iter().map(|r| r.speed).fold(0.0_f64, f64::max);
    let top = ((max_v * 1.2) / 10.0).ceil().max(2.0) * 10.0;
    let steps = 4;
    for i in 0..=steps {
        let frac = i as f32 / steps as f32;
        let y = plot.bottom() - plot.height() * frac;
        p.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, Color32::from_rgb(0xE8, 0xEE, 0xF5)),
        );
        let label = format!("{:.0}", top as f32 * frac);
        paint::text(p, pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, label, 11.0, TEXT_FAINT);
    }
    let n = data.len();
    let pts: Vec<Pos2> = data
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let x = if n == 1 {
                plot.center().x
            } else {
                plot.left() + plot.width() * i as f32 / (n - 1) as f32
            };
            let y = plot.bottom() - plot.height() * (r.speed as f32 / top as f32);
            pos2(x, y)
        })
        .collect();
    if pts.len() >= 2 {
        p.line(pts.clone(), Stroke::new(2.5, ACCENT));
    }
    for (i, pt) in pts.iter().enumerate() {
        p.circle_filled(*pt, 4.5, Color32::WHITE);
        p.circle_stroke(*pt, 4.5, Stroke::new(2.0, ACCENT));
        if i == pts.len() - 1 {
            p.circle_filled(*pt, 4.0, ACCENT);
            paint::text_bold(
                p,
                pos2(pt.x, pt.y - 15.0),
                Align2::CENTER_CENTER,
                format!("{:.0}", data[i].speed),
                12.5,
                ACCENT_DARK,
            );
        }
    }
    let short_date = |ts: u64| format_ts(ts).chars().skip(5).take(5).collect::<String>();
    paint::text(
        p,
        pos2(plot.left(), plot.bottom() + 15.0),
        Align2::LEFT_CENTER,
        short_date(data[0].ts),
        11.0,
        TEXT_FAINT,
    );
    if n > 1 {
        paint::text(
            p,
            pos2(plot.right(), plot.bottom() + 15.0),
            Align2::RIGHT_CENTER,
            short_date(data[n - 1].ts),
            11.0,
            TEXT_FAINT,
        );
    }
}

pub fn show(ui: &mut Ui, app: &mut DaziApp) {
    let full = ui.max_rect();
    let p = ui.painter().clone();
    paint::page_bg(&p, full);
    chrome::banner(ui);
    let c = paint::below_banner(full, 1080.0);
    let x0 = c.left();
    let w = c.width();
    let now = Instant::now();
    let crumbs_y = c.top() + 17.0;

    // ---- 面包屑 ----
    if chrome::breadcrumb(ui, x0, crumbs_y, &["首页", "成绩记录"], "hist-back") {
        app.page = Page::Home;
        return;
    }

    let confirming = app
        .confirm_clear
        .map(|t| now.saturating_duration_since(t).as_secs_f32() < 3.0)
        .unwrap_or(false);
    if !confirming && app.confirm_clear.is_some() {
        app.confirm_clear = None;
    }
    let note_active = app
        .export_note
        .as_ref()
        .map(|(_, t)| now.saturating_duration_since(*t).as_secs_f32() < 2.5)
        .unwrap_or(false);
    if !note_active {
        app.export_note = None;
    }
    if !app.history.records.is_empty() {
        let clear_rect = Rect::from_min_size(pos2(c.right() - 108.0, crumbs_y - 17.0), vec2(108.0, 34.0));
        let export_rect = Rect::from_min_size(pos2(clear_rect.left() - 10.0 - 108.0, clear_rect.top()), vec2(108.0, 34.0));
        let export_label = match &app.export_note {
            Some((txt, _)) if note_active => txt.as_str(),
            _ => "导出 CSV",
        };
        if paint::button(ui, export_rect, "export-csv", export_label, 13.5, &BtnStyle::ghost()).clicked() {
            match app.history.export_csv() {
                Ok(path) => {
                    let _ = std::process::Command::new("open").arg("-R").arg(&path).spawn();
                    app.export_note = Some(("已导出".to_string(), now));
                }
                Err(_) => app.export_note = Some(("导出失败".to_string(), now)),
            }
        }
        if note_active {
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
        let review_words = app.history.review_words(12);
        if !review_words.is_empty() {
            let review_rect = Rect::from_min_size(
                pos2(export_rect.left() - 10.0 - 108.0, clear_rect.top()),
                vec2(108.0, 34.0),
            );
            if paint::button(ui, review_rect, "review-words", "错词复习", 13.5, &BtnStyle::mint()).clicked() {
                let pairs: Vec<(String, String)> = review_words.into_iter().map(|(h, p, _)| (h, p)).collect();
                app.start_practice(ExerciseKind::WrongWords(pairs));
                return;
            }
        }
        let label = if confirming { "确认清空？" } else { "清空记录" };
        if confirming {
            if paint::button(ui, clear_rect, "clear", label, 13.5, &BtnStyle::danger_solid()).clicked() {
                app.history.clear();
                app.confirm_clear = None;
                app.history_page = 0;
            }
            ui.ctx().request_repaint_after(Duration::from_secs(3));
        } else if paint::button(ui, clear_rect, "clear", label, 13.5, &BtnStyle::ghost()).clicked() {
            app.confirm_clear = Some(now);
        }
    }

    // ---- 汇总（最佳速度与趋势图跟随当前 Tab）----
    let zh_tab = app.history_chart == ChartTab::Chinese;
    let tests: Vec<Record> = app
        .history
        .records
        .iter()
        .filter(|r| r.is_test() && r.is_pinyin() == zh_tab)
        .cloned()
        .collect();
    let best = tests.iter().map(|r| r.speed).fold(0.0_f64, f64::max);
    let test_count = app.history.records.iter().filter(|r| r.is_test()).count();
    let practice_count = app.history.records.len() - test_count;
    let mut ty = c.top() + 44.0;
    if let Some(warn) = app.history.load_warning.clone() {
        let wr = Rect::from_min_size(pos2(x0, c.top() + 42.0), vec2(w, 34.0));
        p.rect_filled(wr, paint::cr(10.0), Color32::from_rgb(0xFF, 0xF4, 0xDC));
        paint::text(&p, pos2(wr.left() + 14.0, wr.center().y), Align2::LEFT_CENTER, warn, 12.0, Color32::from_rgb(0xB4, 0x53, 0x09));
        ty = wr.bottom() + 10.0;
    }
    let best_unit = if zh_tab { "字/分" } else { "WPM" };
    let tw = (w - 36.0) / 4.0;
    let tiles: [(&str, Color32, Color32, &str, String, &str); 4] = [
        (
            "速",
            ORANGE_TOP,
            ORANGE_BOTTOM,
            "最佳测试速度",
            if best > 0.0 { format!("{best:.0}") } else { "—".to_string() },
            best_unit,
        ),
        ("测", BLUE_TOP, BLUE_BOTTOM, "限时测试", format!("{test_count}"), "次"),
        ("练", GREEN_T_TOP, GREEN_T_BOTTOM, "日常练习", format!("{practice_count}"), "次"),
        ("字", CYAN_TOP, CYAN_BOTTOM, "累计输入", format!("{}", app.history.total_chars()), "字符"),
    ];
    for (i, (glyph, gt, gb, label, value, unit)) in tiles.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x0 + i as f32 * (tw + 12.0), ty), vec2(tw, 64.0));
        stat_tile(&p, r, glyph, *gt, *gb, label, value, unit);
    }

    // ---- 趋势图（右侧附易错键排行）----
    let chart = Rect::from_min_size(pos2(x0, ty + 64.0 + 12.0), vec2(w, 200.0));
    paint::card(&p, chart);
    paint::text_bold(&p, chart.left_top() + vec2(22.0, 16.0), Align2::LEFT_TOP, "限时测试速度趋势", 15.0, TEXT);
    let panel_w = 248.0;
    let panel_x = chart.right() - 22.0 - panel_w;
    let plot_right = panel_x - 24.0;
    let tab_w = 62.0;
    let tab_h = 26.0;
    let en_r = Rect::from_min_size(pos2(chart.left() + 178.0, chart.top() + 12.0), vec2(tab_w, tab_h));
    let zh_r = Rect::from_min_size(pos2(en_r.right() + 6.0, en_r.top()), vec2(tab_w, tab_h));
    let (en_style, zh_style) = if zh_tab { (BtnStyle::ghost(), BtnStyle::soft()) } else { (BtnStyle::soft(), BtnStyle::ghost()) };
    if paint::button(ui, en_r, "chart-en", "英文", 12.5, &en_style).clicked() {
        app.history_chart = ChartTab::English;
    }
    if paint::button(ui, zh_r, "chart-zh", "中文", 12.5, &zh_style).clicked() {
        app.history_chart = ChartTab::Chinese;
    }
    let recent: Vec<Record> = tests.iter().rev().take(30).rev().cloned().collect();
    paint::text(
        &p,
        pos2(plot_right, en_r.center().y),
        Align2::RIGHT_CENTER,
        format!(
            "最近 {} 次{}测试 · {}",
            recent.len(),
            if zh_tab { "中文" } else { "英文" },
            if zh_tab { "字/分" } else { "WPM" }
        ),
        11.5,
        TEXT_FAINT,
    );
    if recent.is_empty() {
        let empty = if zh_tab {
            "完成一场中文模拟考后，这里会显示你的字/分曲线"
        } else {
            "完成限时测试后，这里会显示你的速度曲线"
        };
        paint::text(
            &p,
            pos2((chart.left() + plot_right) * 0.5, chart.center().y + 8.0),
            Align2::CENTER_CENTER,
            empty,
            13.0,
            TEXT_FAINT,
        );
    } else {
        draw_chart(&p, chart, &recent, plot_right);
    }

    // 分隔线 + 易错键 Top 5
    p.line_segment(
        [pos2(panel_x - 14.0, chart.top() + 46.0), pos2(panel_x - 14.0, chart.bottom() - 18.0)],
        Stroke::new(1.0, CARD_BORDER),
    );
    paint::text_bold(
        &p,
        pos2(panel_x, chart.top() + 24.0),
        Align2::LEFT_CENTER,
        "累计易错键 Top 5",
        13.0,
        TEXT,
    );
    let heat_btn = Rect::from_min_size(pos2(chart.right() - 22.0 - 58.0, chart.top() + 13.0), vec2(58.0, 22.0));
    if paint::button(ui, heat_btn, "open-heatmap", "热力图", 11.5, &BtnStyle::ghost()).clicked() {
        app.show_heatmap = true;
    }
    let mistakes = app.history.mistake_totals(zh_tab);
    if mistakes.is_empty() {
        paint::text(
            &p,
            pos2(panel_x, chart.top() + 62.0),
            Align2::LEFT_CENTER,
            if zh_tab { "完成中文练习后这里会列出你的易错字母" } else { "完成英文练习后这里会列出你的易错键" },
            11.5,
            TEXT_FAINT,
        );
    } else {
        let max_n = mistakes[0].1.max(1) as f32;
        let bar_w = panel_w - 34.0 - 50.0;
        for (i, (ch, n)) in mistakes.iter().take(5).enumerate() {
            let y = chart.top() + 52.0 + i as f32 * 27.0;
            let badge = Rect::from_min_size(pos2(panel_x, y - 10.0), vec2(30.0, 20.0));
            p.rect_filled(badge, paint::cr(6.0), RED_SOFT);
            p.text(
                badge.center(),
                Align2::CENTER_CENTER,
                paint::key_caption(*ch),
                eframe::egui::FontId::new(11.0, fonts::bold()),
                RED,
            );
            let bx = panel_x + 38.0;
            let track = Rect::from_min_size(pos2(bx, y - 3.0), vec2(bar_w, 6.0));
            p.rect_filled(track, paint::cr(3.0), Color32::from_rgb(0xE8, 0xEE, 0xF5));
            let fill_w = (bar_w * (*n as f32 / max_n)).max(3.0);
            p.rect_filled(Rect::from_min_size(track.min, vec2(fill_w, 6.0)), paint::cr(3.0), ROSE_TOP);
            paint::text(
                &p,
                pos2(chart.right() - 22.0, y),
                Align2::RIGHT_CENTER,
                format!("{n} 次"),
                11.5,
                TEXT_DIM,
            );
        }
    }

    // ---- 记录表 ----
    let table_y = chart.bottom() + 12.0;
    let table = Rect::from_min_size(pos2(x0, table_y), vec2(w, (c.bottom() - table_y).max(150.0)));
    paint::card(&p, table);

    let cols: [(&str, f32); 7] = [
        ("时间", 128.0),
        ("项目", 82.0),
        ("详情", 0.0),
        ("用时", 58.0),
        ("速度", 88.0),
        ("正确率", 58.0),
        ("错误", 40.0),
    ];
    let inner_l = table.left() + 22.0;
    let inner_r = table.right() - 22.0;
    let gap = 10.0;
    let fixed: f32 = cols.iter().filter(|(_, w)| *w > 0.0).map(|(_, w)| *w).sum();
    let detail_w = (inner_r - inner_l - fixed - gap * 6.0).max(140.0);
    let widths: Vec<f32> = cols.iter().map(|(_, w)| if *w > 0.0 { *w } else { detail_w }).collect();

    let header_y = table.top() + 24.0;
    {
        let mut cx = inner_l;
        for (i, (name, _)) in cols.iter().enumerate() {
            paint::text(&p, pos2(cx, header_y), Align2::LEFT_CENTER, *name, 11.5, TEXT_FAINT);
            cx += widths[i] + gap;
        }
        p.line_segment(
            [pos2(inner_l, table.top() + 40.0), pos2(inner_r, table.top() + 40.0)],
            Stroke::new(1.0, CARD_BORDER),
        );
    }

    let total = app.history.records.len();
    if total == 0 {
        paint::text(
            &p,
            table.center(),
            Align2::CENTER_CENTER,
            "还没有成绩记录，去完成一次限时测试吧",
            13.5,
            TEXT_FAINT,
        );
    } else {
        let pages = total.div_ceil(PAGE_SIZE).max(1);
        if app.history_page >= pages {
            app.history_page = pages - 1;
        }
        let page = app.history_page;
        let rows: Vec<Record> = app.history.records.iter().rev().skip(page * PAGE_SIZE).take(PAGE_SIZE).cloned().collect();
        let row_h = 30.0;
        for (row, rec) in rows.iter().enumerate() {
            let ry = table.top() + 41.0 + row as f32 * row_h;
            if row % 2 == 1 {
                p.rect_filled(
                    Rect::from_min_size(pos2(inner_l - 8.0, ry), vec2(inner_r - inner_l + 16.0, row_h)),
                    paint::cr(6.0),
                    Color32::from_rgb(0xF8, 0xFA, 0xFC),
                );
            }
            let cy = ry + row_h * 0.5;
            let vals: [String; 7] = [
                format_ts(rec.ts),
                rec.mode.clone(),
                rec.label.clone(),
                format!("{:.1}s", rec.duration_secs),
                format!("{:.0} {}", rec.speed, rec.speed_unit()),
                format!("{:.0}%", rec.accuracy),
                format!("{}", rec.errors),
            ];
            let mut cx = inner_l;
            for (i, v) in vals.iter().enumerate() {
                if i == 4 {
                    paint::text_bold(&p, pos2(cx, cy), Align2::LEFT_CENTER, v, 12.5, ACCENT_DARK);
                } else if i == 1 {
                    paint::text_bold(&p, pos2(cx, cy), Align2::LEFT_CENTER, v, 12.5, TEXT);
                } else {
                    let color = if i == 0 { TEXT_DIM } else { TEXT };
                    paint::text(&p, pos2(cx, cy), Align2::LEFT_CENTER, v, 12.5, color);
                }
                cx += widths[i] + gap;
            }
        }

        if pages > 1 {
            let py = table.bottom() - 14.0 - 28.0;
            let prev_r = Rect::from_min_size(pos2(table.center().x - 138.0, py), vec2(76.0, 28.0));
            let next_r = Rect::from_min_size(pos2(table.center().x + 62.0, py), vec2(76.0, 28.0));
            let prev_style = if page > 0 { BtnStyle::soft() } else { BtnStyle::ghost() };
            let next_style = if page + 1 < pages { BtnStyle::soft() } else { BtnStyle::ghost() };
            if paint::button(ui, prev_r, "prev-page", "上一页", 12.5, &prev_style).clicked() && page > 0 {
                app.history_page -= 1;
            }
            if paint::button(ui, next_r, "next-page", "下一页", 12.5, &next_style).clicked() && page + 1 < pages {
                app.history_page += 1;
            }
            paint::text(
                &p,
                pos2(table.center().x, py + 14.0),
                Align2::CENTER_CENTER,
                format!("第 {} / {} 页", page + 1, pages),
                12.0,
                TEXT_DIM,
            );
        }
    }

    // ---- 错键热力图弹窗 ----
    if app.show_heatmap {
        let screen = ui.max_rect();
        p.rect_filled(screen, paint::cr(0.0), OVERLAY);
        let modal = Rect::from_center_size(screen.center(), vec2(860.0, 470.0));
        p.rect_filled(
            modal.translate(vec2(0.0, 10.0)),
            paint::cr(22.0),
            Color32::from_rgba_premultiplied(0, 0, 0, 40),
        );
        p.rect(modal, paint::cr(22.0), CARD, Stroke::new(1.0, CARD_BORDER), eframe::egui::StrokeKind::Inside);
        paint::text_bold(
            &p,
            pos2(modal.left() + 28.0, modal.top() + 28.0),
            Align2::LEFT_CENTER,
            "累计错键热力图",
            17.0,
            TEXT,
        );
        paint::text(
            &p,
            pos2(modal.left() + 28.0, modal.top() + 50.0),
            Align2::LEFT_CENTER,
            "颜色越深，表示这个键按错得越多；键帽右上角数字为累计错误次数",
            12.0,
            TEXT_DIM,
        );
        let tab_w = 62.0;
        let tab_h = 26.0;
        let zh_r = Rect::from_min_size(pos2(modal.right() - 28.0 - tab_w, modal.top() + 16.0), vec2(tab_w, tab_h));
        let en_r = Rect::from_min_size(pos2(zh_r.left() - 6.0 - tab_w, zh_r.top()), vec2(tab_w, tab_h));
        let heat_zh = app.history_chart == ChartTab::Chinese;
        let (en_style, zh_style) = if heat_zh {
            (BtnStyle::ghost(), BtnStyle::soft())
        } else {
            (BtnStyle::soft(), BtnStyle::ghost())
        };
        if paint::button(ui, en_r, "heat-en", "英文", 12.5, &en_style).clicked() {
            app.history_chart = ChartTab::English;
        }
        if paint::button(ui, zh_r, "heat-zh", "中文", 12.5, &zh_style).clicked() {
            app.history_chart = ChartTab::Chinese;
        }
        let heat_zh = app.history_chart == ChartTab::Chinese;
        let mut map: HashMap<PhysKey, u32> = HashMap::new();
        for (ch, n) in app.history.mistake_totals(heat_zh) {
            if let Some((pk, _)) = key_for_char(ch) {
                *map.entry(pk).or_insert(0) += n;
            }
        }
        let heat: Vec<(PhysKey, u32)> = map.into_iter().collect();
        let kb_rect = Rect::from_min_size(
            pos2(modal.left() + 28.0, modal.top() + 72.0),
            vec2(modal.width() - 56.0, 290.0),
        );
        keyboard::draw_heat(ui, kb_rect, &heat);

        // 图例：少 → 多
        let ly = modal.top() + 394.0;
        paint::text(&p, pos2(modal.left() + 28.0, ly), Align2::LEFT_CENTER, "错误次数", 11.5, TEXT_DIM);
        let grad = Rect::from_min_size(pos2(modal.left() + 90.0, ly - 5.0), vec2(140.0, 10.0));
        let base = Color32::from_rgb(0xEE, 0xF2, 0xF7);
        let hot = Color32::from_rgb(0xDC, 0x26, 0x26);
        for i in 0..14 {
            let t0 = i as f32 / 14.0;
            let t1 = (i + 1) as f32 / 14.0;
            let c = mix(base, hot, 0.18 + 0.68 * (t0 + t1) * 0.5);
            p.rect_filled(
                Rect::from_min_size(pos2(grad.left() + grad.width() * t0, grad.top()), vec2(grad.width() / 14.0 + 0.5, 10.0)),
                paint::cr(0.0),
                c,
            );
        }
        paint::text(&p, pos2(grad.left() - 6.0, ly), Align2::RIGHT_CENTER, "少", 11.0, TEXT_FAINT);
        paint::text(&p, pos2(grad.right() + 6.0, ly), Align2::LEFT_CENTER, "多", 11.0, TEXT_FAINT);
        if heat.is_empty() {
            paint::text(
                &p,
                pos2(grad.right() + 34.0, ly),
                Align2::LEFT_CENTER,
                if heat_zh { "还没有中文练习的错键数据" } else { "还没有英文练习的错键数据" },
                11.5,
                TEXT_FAINT,
            );
        }
        let close_r = Rect::from_min_size(
            pos2(modal.right() - 28.0 - 120.0, modal.bottom() - 24.0 - 38.0),
            vec2(120.0, 38.0),
        );
        if paint::button(ui, close_r, "heat-close", "关闭", 13.5, &BtnStyle::primary()).clicked() {
            app.show_heatmap = false;
        }
        if ui.input(|i| i.key_pressed(eframe::egui::Key::Escape)) {
            app.show_heatmap = false;
        }
    }
}
