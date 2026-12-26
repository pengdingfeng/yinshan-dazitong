use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Rect, Ui};

use super::chrome;
use super::fonts;
use super::paint::{self, BtnStyle};
use super::theme::*;
use crate::app::{DaziApp, ExerciseKind};
use crate::content::zh::{self, ZhKind};
use crate::content::{articles, LESSONS};

fn section(p: &Painter, x: f32, y: f32, tile: (Color32, Color32, &'static str), title: &str, hint: &str) -> f32 {
    let r = Rect::from_min_size(pos2(x, y + 2.0), vec2(24.0, 24.0));
    paint::icon_tile(p, r, 8.0, tile.0, tile.1, tile.2, 13.0);
    let tr = paint::text_bold(p, pos2(x + 34.0, y + 14.5), Align2::LEFT_CENTER, title, 16.5, TEXT);
    if !hint.is_empty() {
        paint::text(p, pos2(tr.right() + 10.0, y + 15.0), Align2::LEFT_CENTER, hint, 12.0, TEXT_DIM);
    }
    y + 30.0
}

fn badge(p: &Painter, card: Rect, text: &str, dark: Color32, soft: Color32) {
    let g = p.layout_no_wrap(text.to_string(), FontId::new(12.0, fonts::bold()), dark);
    let bw = g.size().x + 22.0;
    let r = Rect::from_min_size(pos2(card.right() - 18.0 - bw, card.top() + 22.0), vec2(bw, 24.0));
    p.rect_filled(r, paint::cr(12.0), soft);
    p.galley(pos2(r.left() + 11.0, r.center().y - g.size().y * 0.5), g, dark);
}

/// 中文功能卡片（图标块 + 标题 + 计数 + 两行说明 + 双按钮）
#[allow(clippy::too_many_arguments)]
fn zh_card(
    ui: &mut Ui,
    p: &Painter,
    rect: Rect,
    tile: (Color32, Color32, &'static str),
    title: &str,
    count_text: &str,
    line1: &str,
    line2: &str,
    btn1: (&'static str, &'static str),
    btn2: (&'static str, &'static str),
    badge_dark: Color32,
    badge_soft: Color32,
) -> (bool, bool) {
    paint::card(p, rect);
    let tile_r = Rect::from_min_size(pos2(rect.left() + 20.0, rect.top() + 18.0), vec2(52.0, 52.0));
    paint::icon_tile(p, tile_r, 15.0, tile.0, tile.1, tile.2, 25.0);
    paint::text_bold(
        p,
        pos2(rect.left() + 86.0, rect.top() + 34.0),
        Align2::LEFT_CENTER,
        title,
        18.5,
        TEXT,
    );
    paint::text(
        p,
        pos2(rect.left() + 86.0, rect.top() + 56.0),
        Align2::LEFT_CENTER,
        "中文打字",
        11.5,
        TEXT_FAINT,
    );
    badge(p, rect, count_text, badge_dark, badge_soft);
    paint::text(p, rect.left_top() + vec2(22.0, 86.0), Align2::LEFT_TOP, line1, 12.5, TEXT_DIM);
    paint::text(p, rect.left_top() + vec2(22.0, 108.0), Align2::LEFT_TOP, line2, 12.5, TEXT_DIM);
    let b1 = Rect::from_min_size(pos2(rect.left() + 22.0, rect.bottom() - 20.0 - 38.0), vec2(118.0, 38.0));
    let b2 = Rect::from_min_size(pos2(b1.right() + 10.0, b1.top()), vec2(126.0, 38.0));
    let c1 = paint::button(ui, b1, btn1.0, btn1.1, 14.0, &BtnStyle::primary()).clicked();
    let c2 = paint::button(ui, b2, btn2.0, btn2.1, 14.0, &BtnStyle::soft()).clicked();
    (c1, c2)
}

pub fn show(ui: &mut Ui, app: &mut DaziApp) {
    let full = ui.max_rect();
    let p = ui.painter().clone();
    paint::page_bg(&p, full);
    let banner = chrome::banner(ui);
    let c = paint::below_banner(full, 1080.0);
    let x0 = c.left();
    let w = c.width();

    // ---- 顶栏右侧：统计胶囊 + 成绩记录 + 打字游戏 ----
    let hist_btn = Rect::from_min_size(pos2(c.right() - 118.0, banner.top() + 26.0), vec2(118.0, 36.0));
    if chrome::banner_button(ui, hist_btn, "go-history", "成绩记录") {
        app.open_history();
    }
    let game_btn = Rect::from_min_size(pos2(hist_btn.left() - 10.0 - 118.0, hist_btn.top()), vec2(118.0, 36.0));
    if chrome::banner_button(ui, game_btn, "go-game", "打字游戏") {
        app.open_game();
    }
    let stat_line = if app.history.records.is_empty() {
        "还没有练习记录 · 开始第一练吧".to_string()
    } else {
        let best_cn = app
            .history
            .records
            .iter()
            .filter(|r| r.is_pinyin())
            .map(|r| r.speed)
            .fold(0.0_f64, f64::max);
        if best_cn > 0.0 {
            format!("已练 {} 次 · 中文最佳 {:.0} 字/分", app.history.records.len(), best_cn)
        } else {
            format!("已练 {} 次 · 最佳 {:.0} WPM", app.history.records.len(), app.history.best_test_wpm())
        }
    };
    let pill_g = p.layout_no_wrap(stat_line.clone(), FontId::new(12.5, fonts::regular()), Color32::WHITE);
    let pill_w = pill_g.size().x + 30.0;
    let pill_r = Rect::from_min_size(
        pos2(game_btn.left() - 12.0 - pill_w, banner.top() + 27.0),
        vec2(pill_w, 34.0),
    );
    p.rect(
        pill_r,
        paint::cr(17.0),
        Color32::from_white_alpha(34),
        eframe::egui::Stroke::new(1.0, Color32::from_white_alpha(60)),
        eframe::egui::StrokeKind::Inside,
    );
    p.galley(pos2(pill_r.left() + 15.0, pill_r.center().y - pill_g.size().y * 0.5), pill_g, Color32::WHITE);

    // ---- 中文打字 ----
    let cn_y = c.top();
    let cn_h = 196.0;
    let cw = (w - 32.0) / 3.0;
    let cards_y = section(
        &p,
        x0,
        cn_y,
        (ORANGE_TOP, ORANGE_BOTTOM, "中"),
        "中文打字",
        "银行考试主攻 · 看汉字打拼音，目标 120 / 200 字/分",
    );

    // 中文文章
    let r1 = Rect::from_min_size(pos2(x0, cards_y), vec2(cw, cn_h));
    let (a_rand, a_lib) = zh_card(
        ui,
        &p,
        r1,
        (BLUE_TOP, BLUE_BOTTOM, "文"),
        "中文文章",
        &format!("{} 篇", zh::count_of(ZhKind::Article)),
        "金融、法规、公文、文学等按分类挑选",
        "汉字在上、拼音在下，词格逐词对照输入",
        ("zh-article-rand", "随机一篇"),
        ("zh-article-lib", "浏览文章库"),
        ACCENT_DARK,
        ACCENT_SOFT,
    );
    if a_rand {
        let n = zh::count_of(ZhKind::Article).max(1);
        let idx = app.rng.below(n);
        app.start_practice(ExerciseKind::ZhArticle(idx));
    }
    if a_lib {
        app.open_library(ZhKind::Article);
    }

    // 常见句子
    let r2 = Rect::from_min_size(pos2(x0 + cw + 16.0, cards_y), vec2(cw, cn_h));
    let (s_rand, s_lib) = zh_card(
        ui,
        &p,
        r2,
        (TEAL_TOP, TEAL_BOTTOM, "句"),
        "常见句子",
        &format!("{} 句", zh::count_of(ZhKind::Sentence)),
        "银行服务、办公职场、金融常识等场景句",
        &format!("每次连打 {} 句，适合短时高频训练", zh::SENTENCE_ROUND),
        ("zh-sent-rand", "开始练习"),
        ("zh-sent-lib", "浏览句库"),
        TEAL_BOTTOM,
        Color32::from_rgb(0xD3, 0xF5, 0xEE),
    );
    if s_rand {
        let n = zh::count_of(ZhKind::Sentence).max(1);
        let idx = app.rng.below(n);
        app.start_practice(ExerciseKind::ZhSentences(idx));
    }
    if s_lib {
        app.open_library(ZhKind::Sentence);
    }

    // 常见对话
    let r3 = Rect::from_min_size(pos2(x0 + (cw + 16.0) * 2.0, cards_y), vec2(cw, cn_h));
    let (d_rand, d_lib) = zh_card(
        ui,
        &p,
        r3,
        (ORANGE_TOP, ORANGE_BOTTOM, "话"),
        "常见对话",
        &format!("{} 段", zh::count_of(ZhKind::Dialogue)),
        "柜面业务、理财贷款、投诉回访等情景对话",
        "贴近网点真实用语，练手感也练业务表达",
        ("zh-dia-rand", "随机一段"),
        ("zh-dia-lib", "浏览对话库"),
        Color32::from_rgb(0xB4, 0x53, 0x09),
        Color32::from_rgb(0xFF, 0xEC, 0xCF),
    );
    if d_rand {
        let n = zh::count_of(ZhKind::Dialogue).max(1);
        let idx = app.rng.below(n);
        app.start_practice(ExerciseKind::ZhDialogue(idx));
    }
    if d_lib {
        app.open_library(ZhKind::Dialogue);
    }

    // ---- 英文打字 ----
    let en_y = cards_y + cn_h + 12.0;
    let row_a = section(
        &p,
        x0,
        en_y,
        (BLUE_TOP, BLUE_BOTTOM, "EN"),
        "英文打字",
        "按指法循序渐进",
    );
    let row_a_h = 162.0;

    // 键位练习
    let c1 = Rect::from_min_size(pos2(x0, row_a), vec2(480.0, row_a_h));
    paint::card(&p, c1);
    paint::icon_tile(
        &p,
        Rect::from_min_size(pos2(c1.left() + 20.0, c1.top() + 16.0), vec2(44.0, 44.0)),
        13.0,
        GREEN_T_TOP,
        GREEN_T_BOTTOM,
        "键",
        20.0,
    );
    paint::text_bold(&p, pos2(c1.left() + 76.0, c1.top() + 30.0), Align2::LEFT_CENTER, "键位练习", 17.0, TEXT);
    paint::text(
        &p,
        pos2(c1.left() + 76.0, c1.top() + 51.0),
        Align2::LEFT_CENTER,
        "基准键起步，字母 · 数字 · 符号逐排解锁",
        11.5,
        TEXT_DIM,
    );
    paint::text(
        &p,
        pos2(c1.right() - 18.0, c1.top() + 30.0),
        Align2::RIGHT_CENTER,
        "★ 完成 · ★★ ≥95% · ★★★ 满分",
        11.0,
        TEXT_FAINT,
    );
    let chip_w = (480.0 - 40.0 - 24.0) / 4.0;
    let chip_h = 30.0;
    let chips_y = c1.top() + 80.0;
    for (i, lesson) in LESSONS.iter().enumerate() {
        let col = i % 4;
        let row = i / 4;
        let r = Rect::from_min_size(
            pos2(c1.left() + 20.0 + col as f32 * (chip_w + 8.0), chips_y + row as f32 * (chip_h + 6.0)),
            vec2(chip_w, chip_h),
        );
        let short = lesson.name.split("· ").nth(1).unwrap_or(lesson.name);
        let stars = app.history.lesson_stars(lesson.name);
        let star_txt = if stars > 0 { format!(" {}", "★".repeat(stars as usize)) } else { String::new() };
        let label = format!("{}  {}{}", i + 1, short, star_txt);
        let style = if stars > 0 { BtnStyle::mint() } else { BtnStyle::soft() };
        if paint::button(ui, r, ("drill", i), &label, 12.0, &style).clicked() {
            app.start_practice(ExerciseKind::KeyDrill(i));
        }
    }

    // 单词练习 & 文章练习
    let c23w = (w - 480.0 - 32.0) / 2.0;
    let c2 = Rect::from_min_size(pos2(x0 + 480.0 + 16.0, row_a), vec2(c23w, row_a_h));
    paint::card(&p, c2);
    paint::icon_tile(
        &p,
        Rect::from_min_size(pos2(c2.left() + 20.0, c2.top() + 16.0), vec2(44.0, 44.0)),
        13.0,
        TEAL_TOP,
        TEAL_BOTTOM,
        "词",
        20.0,
    );
    paint::text_bold(&p, pos2(c2.left() + 76.0, c2.top() + 30.0), Align2::LEFT_CENTER, "单词练习", 17.0, TEXT);
    paint::text(
        &p,
        pos2(c2.left() + 76.0, c2.top() + 51.0),
        Align2::LEFT_CENTER,
        "常用英文单词随机组合，每轮 30 词",
        11.5,
        TEXT_DIM,
    );
    let start_words = Rect::from_min_size(pos2(c2.left() + 20.0, c2.bottom() - 16.0 - 38.0), vec2(118.0, 38.0));
    if paint::button(ui, start_words, "start-words", "开始练习", 14.0, &BtnStyle::primary()).clicked() {
        app.start_practice(ExerciseKind::Words);
    }

    let c3 = Rect::from_min_size(pos2(c2.right() + 16.0, row_a), vec2(c23w, row_a_h));
    paint::card(&p, c3);
    paint::icon_tile(
        &p,
        Rect::from_min_size(pos2(c3.left() + 20.0, c3.top() + 16.0), vec2(44.0, 44.0)),
        13.0,
        PURPLE_TOP,
        PURPLE_BOTTOM,
        "篇",
        20.0,
    );
    paint::text_bold(&p, pos2(c3.left() + 76.0, c3.top() + 30.0), Align2::LEFT_CENTER, "文章练习", 17.0, TEXT);
    paint::text(
        &p,
        pos2(c3.left() + 76.0, c3.top() + 51.0),
        Align2::LEFT_CENTER,
        "英文短文，含大小写与标点",
        11.5,
        TEXT_DIM,
    );
    for (i, a) in articles().iter().enumerate() {
        let rr = Rect::from_min_size(pos2(c3.left() + 10.0, c3.top() + 80.0 + i as f32 * 25.5), vec2(c23w - 20.0, 24.0));
        let resp = paint::hit(ui, rr, ("art", i));
        if resp.hovered() {
            p.rect_filled(rr, paint::cr(8.0), Color32::from_rgb(0xEE, 0xF4, 0xFF));
        }
        let col = if resp.hovered() { ACCENT } else { TEXT };
        paint::text(&p, pos2(rr.left() + 12.0, rr.center().y), Align2::LEFT_CENTER, &a.title, 12.5, col);
        paint::text(&p, pos2(rr.right() - 10.0, rr.center().y), Align2::RIGHT_CENTER, "开始 >", 12.0, ACCENT);
        if resp.clicked() {
            app.start_practice(ExerciseKind::Article(i));
        }
    }

    // ---- 拼音词语 · 限时测试 ----
    let row_b = section(
        &p,
        x0,
        row_a + row_a_h + 12.0,
        (PURPLE_TOP, PURPLE_BOTTOM, "拼"),
        "拼音词语 · 限时测试",
        "",
    );
    let row_b_h = 158.0;

    let b1 = Rect::from_min_size(pos2(x0, row_b), vec2(480.0, row_b_h));
    paint::card(&p, b1);
    paint::icon_tile(
        &p,
        Rect::from_min_size(pos2(b1.left() + 20.0, b1.top() + 14.0), vec2(40.0, 40.0)),
        12.0,
        ORANGE_TOP,
        ORANGE_BOTTOM,
        "拼",
        18.0,
    );
    paint::text_bold(&p, pos2(b1.left() + 72.0, b1.top() + 26.0), Align2::LEFT_CENTER, "拼音词语练习", 16.5, TEXT);
    paint::text(
        &p,
        pos2(b1.left() + 72.0, b1.top() + 47.0),
        Align2::LEFT_CENTER,
        "看汉字打拼音，词间按空格（ü 用 v 代替）",
        11.5,
        TEXT_DIM,
    );
    let start_py = Rect::from_min_size(pos2(b1.left() + 20.0, b1.bottom() - 16.0 - 36.0), vec2(118.0, 36.0));
    if paint::button(ui, start_py, "start-pinyin", "开始练习", 14.0, &BtnStyle::primary()).clicked() {
        app.start_practice(ExerciseKind::Pinyin);
    }
    paint::text(&p, pos2(b1.right() - 168.0, b1.top() + 84.0), Align2::LEFT_CENTER, "nihao", 14.5, ACCENT_DARK);
    paint::text_bold(&p, pos2(b1.right() - 176.0, b1.top() + 84.0), Align2::RIGHT_CENTER, "你好", 17.0, TEXT_DIM);

    let b2 = Rect::from_min_size(pos2(x0 + 480.0 + 16.0, row_b), vec2(w - 480.0 - 16.0, row_b_h));
    paint::card(&p, b2);
    paint::icon_tile(
        &p,
        Rect::from_min_size(pos2(b2.left() + 20.0, b2.top() + 14.0), vec2(40.0, 40.0)),
        12.0,
        ROSE_TOP,
        ROSE_BOTTOM,
        "测",
        18.0,
    );
    paint::text_bold(&p, pos2(b2.left() + 72.0, b2.top() + 24.0), Align2::LEFT_CENTER, "限时测试", 16.5, TEXT);
    paint::text(
        &p,
        pos2(b2.left() + 72.0, b2.top() + 44.0),
        Align2::LEFT_CENTER,
        "英文单词 30/60/120 秒记 WPM · 中文模拟考 3/5/10 分钟记 字/分",
        11.5,
        TEXT_DIM,
    );
    let bw = (b2.width() - 40.0 - 20.0) / 3.0;
    let styles = [BtnStyle::mint(), BtnStyle::soft(), BtnStyle::lilac()];
    let row1_y = b2.top() + 66.0;
    for (i, secs) in [30u32, 60, 120].iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(b2.left() + 20.0 + i as f32 * (bw + 10.0), row1_y),
            vec2(bw, 34.0),
        );
        if paint::button(ui, r, ("test", *secs), &format!("英文 {secs} 秒"), 13.5, &styles[i]).clicked() {
            app.start_practice(ExerciseKind::Test { secs: *secs });
        }
    }
    let row2_y = row1_y + 40.0;
    for (i, secs) in [180u32, 300, 600].iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(b2.left() + 20.0 + i as f32 * (bw + 10.0), row2_y),
            vec2(bw, 34.0),
        );
        if paint::button(ui, r, ("zhtest", *secs), &format!("中文 {} 分钟", secs / 60), 13.5, &styles[i]).clicked() {
            app.start_practice(ExerciseKind::ZhTest { secs: *secs });
        }
    }

    // ---- 页脚 ----
    let fy = row_b + row_b_h + 12.0;
    if let Some(warn) = app.history.load_warning.as_deref() {
        paint::text(&p, pos2(x0, fy), Align2::LEFT_TOP, warn, 11.5, Color32::from_rgb(0xB4, 0x53, 0x09));
    } else {
        paint::text(
            &p,
            pos2(x0, fy),
            Align2::LEFT_TOP,
            format!(
                "中文语料 {} 条 · 成绩只保存在本机 ~/Library/Application Support/Dazi/history.json",
                zh::items().len()
            ),
            11.5,
            TEXT_FAINT,
        );
    }
}
