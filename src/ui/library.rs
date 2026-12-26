use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, Stroke, StrokeKind, Ui};

use super::chrome;
use super::fonts;
use super::paint::{self, BtnStyle};
use super::theme::*;
use crate::app::{DaziApp, ExerciseKind, Page};
use crate::content::zh::{self, ZhItem, ZhKind};

const PAGE_SIZE: usize = 8;
const SIDEBAR_W: f32 = 228.0;

fn kind_colors(kind: ZhKind) -> (Color32, Color32) {
    match kind {
        ZhKind::Article => (BLUE_TOP, BLUE_BOTTOM),
        ZhKind::Sentence => (TEAL_TOP, TEAL_BOTTOM),
        ZhKind::Dialogue => (ORANGE_TOP, ORANGE_BOTTOM),
    }
}

fn kind_glyph(kind: ZhKind) -> &'static str {
    match kind {
        ZhKind::Article => "文",
        ZhKind::Sentence => "句",
        ZhKind::Dialogue => "话",
    }
}

fn filtered_of(all: &[(usize, &'static ZhItem)], cat: Option<&'static str>) -> Vec<(usize, &'static ZhItem)> {
    all.iter()
        .copied()
        .filter(|(_, it)| cat.is_none_or(|c| it.category == c))
        .collect()
}

pub fn show(ui: &mut Ui, app: &mut DaziApp) {
    let Page::Library(mut st) = std::mem::replace(&mut app.page, Page::Home) else {
        return;
    };
    let full = ui.max_rect();
    let p = ui.painter().clone();
    paint::page_bg(&p, full);
    chrome::banner(ui);
    let c = paint::below_banner(full, 1080.0);
    let x0 = c.left();
    let crumbs_y = c.top() + 17.0;

    // 分类合法性校验
    if let Some(cat) = st.category {
        if !zh::categories(st.tab).contains(&cat) {
            st.category = None;
        }
    }

    // ---- 面包屑 ----
    if chrome::breadcrumb(ui, x0, crumbs_y, &["首页", "中文内容库"], "lib-back") {
        app.page = Page::Home;
        return;
    }
    paint::text(
        &p,
        pos2(c.right(), crumbs_y),
        Align2::RIGHT_CENTER,
        "中文录入：看汉字打拼音，词间按空格",
        12.0,
        TEXT_FAINT,
    );

    // ---- 左侧：类型 + 分类（金山「课程选择」风格） ----
    let top = c.top() + 44.0;
    let bottom = c.bottom();
    let side = Rect::from_min_size(pos2(x0, top), vec2(SIDEBAR_W, bottom - top));
    paint::card(&p, side);

    paint::text(
        &p,
        pos2(side.left() + 20.0, side.top() + 18.0),
        Align2::LEFT_CENTER,
        "内容类型",
        11.5,
        TEXT_FAINT,
    );
    let mut y = side.top() + 34.0;
    for tab in ZhKind::ALL {
        let r = Rect::from_min_size(pos2(side.left() + 10.0, y), vec2(SIDEBAR_W - 20.0, 42.0));
        let resp = paint::hit(ui, r, ("lib-tab", tab as u8));
        let active = st.tab == tab;
        let hovered = resp.hovered();
        if active {
            p.rect_filled(r, paint::cr(11.0), ACCENT_SOFT);
            p.rect_filled(
                Rect::from_min_size(pos2(r.left(), r.center().y - 10.0), vec2(4.0, 20.0)),
                paint::cr(2.0),
                ACCENT,
            );
        } else if hovered {
            p.rect_filled(r, paint::cr(11.0), Color32::from_rgb(0xF1, 0xF5, 0xF9));
        }
        let (gt, gb) = kind_colors(tab);
        let ic = Rect::from_min_size(pos2(r.left() + 14.0, r.center().y - 13.0), vec2(26.0, 26.0));
        paint::icon_tile(&p, ic, 8.0, gt, gb, kind_glyph(tab), 13.0);
        paint::text_bold(
            &p,
            pos2(r.left() + 50.0, r.center().y),
            Align2::LEFT_CENTER,
            tab.label(),
            14.0,
            if active { ACCENT_DARK } else { TEXT },
        );
        paint::text(
            &p,
            pos2(r.right() - 14.0, r.center().y),
            Align2::RIGHT_CENTER,
            format!("{}", zh::count_of(tab)),
            12.0,
            if active { ACCENT_DARK } else { TEXT_FAINT },
        );
        if resp.clicked() && !active {
            st.tab = tab;
            st.category = None;
            st.page = 0;
        }
        y += 46.0;
    }

    // 分隔线
    let div_y = y + 8.0;
    p.line_segment(
        [pos2(side.left() + 18.0, div_y), pos2(side.right() - 18.0, div_y)],
        Stroke::new(1.0, Color32::from_rgb(0xE8, 0xED, 0xF5)),
    );
    paint::text(
        &p,
        pos2(side.left() + 20.0, div_y + 20.0),
        Align2::LEFT_CENTER,
        "分类筛选",
        11.5,
        TEXT_FAINT,
    );

    let mut cy = div_y + 36.0;
    let cats = zh::categories(st.tab);
    for opt in std::iter::once(None).chain(cats.iter().copied().map(Some)) {
        let label = opt.unwrap_or("全部");
        let r = Rect::from_min_size(pos2(side.left() + 10.0, cy), vec2(SIDEBAR_W - 20.0, 36.0));
        let resp = paint::hit(ui, r, ("lib-cat", label));
        let active = st.category == opt;
        let hovered = resp.hovered();
        if active {
            p.rect_filled(r, paint::cr(9.0), ACCENT_SOFT);
            p.rect_filled(
                Rect::from_min_size(pos2(r.left(), r.center().y - 8.0), vec2(4.0, 16.0)),
                paint::cr(2.0),
                ACCENT,
            );
        } else if hovered {
            p.rect_filled(r, paint::cr(9.0), Color32::from_rgb(0xF1, 0xF5, 0xF9));
        }
        let dot = Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), vec2(8.0, 8.0));
        let dot_col = if active {
            ACCENT
        } else if opt.is_none() {
            TEXT_FAINT
        } else {
            Color32::from_rgb(0x93, 0xC5, 0xFD)
        };
        p.rect_filled(dot, paint::cr(4.0), dot_col);
        paint::text(
            &p,
            pos2(r.left() + 42.0, r.center().y),
            Align2::LEFT_CENTER,
            label,
            if active { 13.5 } else { 13.0 },
            if active { ACCENT_DARK } else { TEXT },
        );
        if let Some(cat) = opt {
            let n = zh::items().iter().filter(|it| it.kind == st.tab && it.category == cat).count();
            paint::text(
                &p,
                pos2(r.right() - 14.0, r.center().y),
                Align2::RIGHT_CENTER,
                format!("{n}"),
                11.5,
                if active { ACCENT_DARK } else { TEXT_FAINT },
            );
        }
        if resp.clicked() && !active {
            st.category = opt;
            st.page = 0;
        }
        cy += 38.0;
    }

    // ---- 右侧：列表 ----
    let all: Vec<(usize, &'static ZhItem)> = zh::items()
        .iter()
        .filter(|it| it.kind == st.tab)
        .enumerate()
        .collect();
    let filtered = filtered_of(&all, st.category);
    let pages = filtered.len().div_ceil(PAGE_SIZE).max(1);
    if st.page >= pages {
        st.page = pages - 1;
    }

    let rx = x0 + SIDEBAR_W + 16.0;
    let rw = c.right() - rx;
    let unit = st.tab.measure_word();
    let cat_name = st.category.unwrap_or("全部");
    paint::text_bold(
        &p,
        pos2(rx, top + 17.0),
        Align2::LEFT_CENTER,
        format!("{} · {cat_name}", st.tab.label()),
        16.0,
        TEXT,
    );
    paint::text(
        &p,
        pos2(rx + 132.0, top + 18.0),
        Align2::LEFT_CENTER,
        format!("共 {} {unit}", filtered.len()),
        12.5,
        TEXT_DIM,
    );
    let rand_btn = Rect::from_min_size(pos2(c.right() - 112.0, top + 1.0), vec2(112.0, 34.0));
    if paint::button(ui, rand_btn, "lib-random", "随机开始", 13.5, &BtnStyle::primary()).clicked() && !filtered.is_empty() {
        let idx = app.rng.below(filtered.len());
        let kind = match st.tab {
            ZhKind::Article => ExerciseKind::ZhArticle(filtered[idx].0),
            ZhKind::Sentence => ExerciseKind::ZhSentences(filtered[idx].0),
            ZhKind::Dialogue => ExerciseKind::ZhDialogue(filtered[idx].0),
        };
        app.start_practice(kind);
        return;
    }

    let list_y = top + 42.0;
    let row_h = 58.0;
    let row_gap = 6.0;
    let start = st.page * PAGE_SIZE;
    let (kt, kb) = kind_colors(st.tab);
    let mut start_kind: Option<ExerciseKind> = None;
    for (vi, (idx, it)) in filtered.iter().skip(start).take(PAGE_SIZE).enumerate() {
        let r = Rect::from_min_size(pos2(rx, list_y + vi as f32 * (row_h + row_gap)), vec2(rw, row_h));
        let resp = paint::hit(ui, r, ("lib-row", *idx));
        let hovered = resp.hovered();
        if hovered {
            p.rect_filled(r.translate(vec2(0.0, 2.0)), paint::cr(14.0), SHADOW);
            p.rect(r, paint::cr(14.0), Color32::from_rgb(0xF7, 0xFA, 0xFF), Stroke::new(1.2, ACCENT), StrokeKind::Inside);
        } else {
            paint::card_small(&p, r);
        }

        // 序号色块
        let num_r = Rect::from_min_size(pos2(r.left() + 12.0, r.center().y - 15.0), vec2(30.0, 30.0));
        paint::icon_tile(&p, num_r, 9.0, kt, kb, &format!("{:02}", idx + 1), 11.5);

        // 标题 / 句子
        let title = if it.kind == ZhKind::Sentence { it.hanzi.as_str() } else { it.title.as_str() };
        let title_size = if it.kind == ZhKind::Sentence { 14.5 } else { 15.0 };
        let tr = paint::text_bold(
            &p,
            pos2(r.left() + 54.0, r.center().y),
            Align2::LEFT_CENTER,
            title,
            title_size,
            if hovered { ACCENT_DARK } else { TEXT },
        );

        // 分类标签
        let cat_g = p.layout_no_wrap(it.category.clone(), FontId::new(11.5, fonts::regular()), TEXT_DIM);
        let cat_w = cat_g.size().x + 18.0;
        let cat_r = Rect::from_min_size(pos2(tr.right() + 12.0, r.center().y - 10.5), vec2(cat_w, 21.0));
        if cat_r.right() < r.right() - 214.0 {
            p.rect_filled(cat_r, paint::cr(10.5), Color32::from_rgb(0xF1, 0xF5, 0xF9));
            p.galley(pos2(cat_r.left() + 9.0, cat_r.center().y - cat_g.size().y * 0.5), cat_g, TEXT_DIM);
        }

        // 体量
        let meta = format!("{} 词 · {} 字", it.pt.phrases.len(), it.hanzi_count);
        paint::text(
            &p,
            pos2(r.right() - 86.0, r.center().y),
            Align2::RIGHT_CENTER,
            meta,
            12.0,
            TEXT_DIM,
        );

        // 开始胶囊
        let go = Rect::from_min_size(pos2(r.right() - 74.0, r.center().y - 14.0), vec2(58.0, 28.0));
        if hovered {
            p.rect_filled(go, paint::cr(14.0), ACCENT);
            p.text(go.center(), Align2::CENTER_CENTER, "开始", FontId::new(12.5, fonts::bold()), Color32::WHITE);
        } else {
            p.rect_filled(go, paint::cr(14.0), ACCENT_SOFT);
            p.text(go.center(), Align2::CENTER_CENTER, "开始", FontId::new(12.5, fonts::bold()), ACCENT_DARK);
        }

        if resp.clicked() {
            start_kind = Some(match it.kind {
                ZhKind::Article => ExerciseKind::ZhArticle(*idx),
                ZhKind::Sentence => ExerciseKind::ZhSentences(*idx),
                ZhKind::Dialogue => ExerciseKind::ZhDialogue(*idx),
            });
        }
    }

    // ---- 分页 ----
    let foot_y = list_y + PAGE_SIZE as f32 * (row_h + row_gap) + 8.0;
    paint::text(
        &p,
        pos2(rx, foot_y + 16.0),
        Align2::LEFT_CENTER,
        format!("第 {} / {} 页 · 每页 {} {unit}", st.page + 1, pages, PAGE_SIZE),
        12.5,
        TEXT_DIM,
    );
    let next_r = Rect::from_min_size(pos2(c.right() - 88.0, foot_y), vec2(88.0, 34.0));
    let page_text_x = next_r.left() - 44.0;
    let prev_r = Rect::from_min_size(pos2(page_text_x - 44.0 - 84.0, foot_y), vec2(84.0, 34.0));
    paint::text(
        &p,
        pos2(page_text_x, foot_y + 17.0),
        Align2::CENTER_CENTER,
        format!("{}/{}", st.page + 1, pages),
        13.0,
        TEXT_DIM,
    );
    if st.page > 0 {
        if paint::button(ui, prev_r, "lib-prev", "上一页", 13.0, &BtnStyle::ghost()).clicked() {
            st.page -= 1;
        }
    } else {
        paint::text(&p, prev_r.center(), Align2::CENTER_CENTER, "上一页", 13.0, TEXT_FAINT);
    }
    if st.page + 1 < pages {
        if paint::button(ui, next_r, "lib-next", "下一页", 13.0, &BtnStyle::soft()).clicked() {
            st.page += 1;
        }
    } else {
        paint::text(&p, next_r.center(), Align2::CENTER_CENTER, "下一页", 13.0, TEXT_FAINT);
    }

    if let Some(kind) = start_kind {
        app.start_practice(kind);
        return;
    }
    app.page = Page::Library(st);
}
