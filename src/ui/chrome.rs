use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui};

use super::fonts;
use super::paint;
use super::theme::*;

/// 绘制贯穿窗口宽度的蓝色渐变顶栏（金山打字通风格头图），返回顶栏矩形
pub fn banner(ui: &Ui) -> Rect {
    let full = ui.max_rect();
    let rect = Rect::from_min_max(pos2(full.left(), full.top()), pos2(full.right(), full.top() + paint::BANNER_H));
    let p = ui.painter();
    paint::grad_rect(p, rect, 0.0, BANNER_TOP, BANNER_BOTTOM);

    let x0 = full.center().x - 538.0; // 与内容区左右对齐（1080 宽居中）

    // 装饰光斑
    p.circle_filled(pos2(x0 + 860.0, rect.top() - 24.0), 96.0, Color32::from_white_alpha(12));
    p.circle_filled(pos2(x0 + 980.0, rect.bottom() + 26.0), 78.0, Color32::from_white_alpha(9));
    p.circle_filled(pos2(x0 + 430.0, rect.top() - 40.0), 92.0, Color32::from_white_alpha(8));
    p.circle_filled(pos2(x0 + 560.0, rect.bottom() + 30.0), 54.0, Color32::from_white_alpha(9));

    // 装饰键盘字母块（半透明，错落摆放）
    let tiles: [(&str, f32, f32, u8); 4] = [
        ("A", 500.0, 12.0, 30),
        ("B", 552.0, 24.0, 22),
        ("C", 604.0, 10.0, 26),
        ("打", 656.0, 22.0, 18),
    ];
    for (ch, dx, dy, a) in tiles {
        let r = Rect::from_min_size(pos2(x0 + dx, rect.top() + dy), vec2(46.0, 46.0));
        p.rect(
            r,
            paint::cr(11.0),
            Color32::from_white_alpha(a),
            Stroke::new(1.2, Color32::from_white_alpha(52)),
            StrokeKind::Inside,
        );
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            ch,
            FontId::new(21.0, fonts::bold()),
            Color32::from_white_alpha(92),
        );
    }

    // 四色风车 Logo
    pinwheel(p, pos2(x0 + 36.0, rect.top() + 43.0), 34.0);
    // 标题与标语
    paint::text_bold(
        p,
        pos2(x0 + 76.0, rect.top() + 33.0),
        Align2::LEFT_CENTER,
        "银山打字通",
        25.0,
        Color32::WHITE,
    );
    paint::text(
        p,
        pos2(x0 + 77.0, rect.top() + 60.0),
        Align2::LEFT_CENTER,
        "48 小时成为打字高手 · 银行打字考试 120 / 200 字/分",
        12.0,
        Color32::from_white_alpha(214),
    );

    // 底部一条亮线
    p.line_segment(
        [pos2(rect.left(), rect.bottom() - 0.5), pos2(rect.right(), rect.bottom() - 0.5)],
        Stroke::new(1.0, Color32::from_white_alpha(60)),
    );
    rect
}

/// 四色风车（橙 蓝 绿 黄，致敬金山打字通）
pub fn pinwheel(p: &Painter, center: Pos2, s: f32) {
    let l = s * 0.60;
    let w = s * 0.67;
    // (旋转角, 颜色)：270=左上橙，0=右上蓝，90=右下绿，180=左下黄
    let blades = [
        (270.0_f32, [0xFF, 0xB2, 0x3E]),
        (90.0, [0x6F, 0xD9, 0x6A]),
        (0.0, [0x4E, 0x9B, 0xFF]),
        (180.0, [0xFF, 0xE4, 0x4D]),
    ];
    let local = [(0.0, 0.0), (0.0, -l), (w, -l), (w, w - l)];
    for (deg, rgb) in blades {
        let a = deg.to_radians();
        let (sa, ca) = (a.sin(), a.cos());
        let pts: Vec<Pos2> = local
            .iter()
            .map(|(x, y)| {
                let rx = x * ca - y * sa;
                let ry = x * sa + y * ca;
                pos2(center.x + rx, center.y + ry)
            })
            .collect();
        let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        p.add(Shape::convex_polygon(pts, col, Stroke::new(1.2, Color32::from_white_alpha(235))));
    }
}

/// 顶栏标题右侧的白色胶囊按钮（用于「成绩记录」）
pub fn banner_button(ui: &mut Ui, rect: Rect, id: &'static str, label: &str) -> bool {
    paint::button(ui, rect, id, label, 13.5, &paint::BtnStyle::white()).clicked()
}

/// 顶栏下的面包屑导航行：返回按钮 + 「首页 › 分组 › 当前」
/// 返回 true 表示点了返回
pub fn breadcrumb(ui: &mut Ui, x0: f32, y_center: f32, parts: &[&str], id: &'static str) -> bool {
    let p = ui.painter().clone();
    let back = Rect::from_min_size(pos2(x0, y_center - 17.0), vec2(84.0, 34.0));
    let clicked = paint::back_button(ui, back, id).clicked();
    let mut x = back.right() + 16.0;
    let n = parts.len();
    for (i, part) in parts.iter().enumerate() {
        let is_last = i + 1 == n;
        let r = if is_last {
            paint::text_bold(&p, pos2(x, y_center), Align2::LEFT_CENTER, *part, 14.5, TEXT)
        } else {
            paint::text(&p, pos2(x, y_center), Align2::LEFT_CENTER, *part, 13.5, TEXT_DIM)
        };
        x = r.right() + 8.0;
        if !is_last {
            paint::text(&p, pos2(x, y_center), Align2::LEFT_CENTER, ">", 13.0, TEXT_FAINT);
            x += 12.0;
        }
    }
    clicked
}
