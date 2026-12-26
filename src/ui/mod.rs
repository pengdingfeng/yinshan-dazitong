pub mod chrome;
pub mod fonts;
pub mod game;
pub mod history;
pub mod home;
pub mod keyboard;
pub mod library;
pub mod paint;
pub mod practice;
pub mod theme;

#[cfg(test)]
mod smoke_tests {
    use super::*;
    use crate::app::{ChartTab, DaziApp, ExerciseKind, Page, PracticeState};
    use crate::content::zh::ZhKind;
    use crate::engine::rng::Rng;
    use crate::store::{History, Record};
    use eframe::egui::{self, pos2, vec2};
    use std::time::Instant;

    fn seeded_app(tag: &str) -> DaziApp {
        let dir = std::env::temp_dir().join(format!("dazi_ui_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut history = History::load_from(dir.join("history.json"));
        let mut zh = Record {
            ts: 1_797_724_800,
            kind: "test".into(),
            mode: "中文测试".into(),
            label: "3 分钟".into(),
            duration_secs: 180.0,
            speed: 110.0,
            accuracy: 96.0,
            errors: 4,
            chars: 330,
            mistakes: vec![('n', 2), ('e', 1)],
            score: 0,
            wrong_words: vec![("取款".into(), "qukuan".into(), 2)],
        };
        history.push(zh.clone());
        zh.mode = "英文测试".into();
        zh.label = "60 秒".into();
        zh.speed = 40.0;
        zh.mistakes = vec![('e', 3)];
        history.push(zh);
        DaziApp {
            page: Page::Home,
            history,
            rng: Rng::new(7),
            confirm_clear: None,
            history_page: 0,
            history_chart: ChartTab::Chinese,
            export_note: None,
            blind_mode: false,
            show_heatmap: false,
        }
    }

    fn render(app: &mut DaziApp) {
        let ctx = egui::Context::default();
        fonts::install(&ctx);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(1140.0, 780.0))),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| match &app.page {
            Page::Home => home::show(ui, app),
            Page::Practice(_) => practice::show(ui, app),
            Page::History => history::show(ui, app),
            Page::Library(_) => library::show(ui, app),
            Page::Game(_) => game::show(ui, app),
        });
    }

    #[test]
    fn home_library_and_history_pages_render_without_panic() {
        let mut app = seeded_app("pages");
        render(&mut app);

        app.open_library(ZhKind::Sentence);
        render(&mut app);

        app.open_history();
        render(&mut app);
        app.history_chart = ChartTab::English;
        render(&mut app);
        // 热力图弹窗（中文 / 英文 Tab）
        app.show_heatmap = true;
        render(&mut app);
        app.history_chart = ChartTab::Chinese;
        render(&mut app);
    }

    #[test]
    fn practice_result_modal_shows_delta_and_saves_record() {
        let mut app = seeded_app("modal");
        let before = app.history.records.len();
        let mut ps = PracticeState::new(ExerciseKind::ZhTest { secs: 180 }, &mut app.rng);
        while !ps.session.is_finished() {
            let ch = ps.session.expected().expect("未完成前应有下一字符");
            ps.session.type_char(ch, Instant::now());
        }
        app.page = Page::Practice(ps);
        // 第一帧：结算并保存，弹层展示「较上次」与易错键
        render(&mut app);
        match &app.page {
            Page::Practice(ps) => {
                assert!(ps.result.is_some());
                assert!(ps.prev_delta.is_some(), "同模式已有历史，应计算与上次的差值");
            }
            _ => panic!("练习页不应被切走"),
        }
        assert_eq!(app.history.records.len(), before + 1);
        let saved = app.history.records.last().unwrap();
        assert_eq!(saved.mode, "中文测试");
        assert!(saved.mistakes.is_empty(), "全对输入不应有易错键");
    }

    #[test]
    fn blind_mode_and_wrong_word_review_render() {
        let mut app = seeded_app("blind");
        let words = vec![
            ("取款".to_string(), "qukuan".to_string()),
            ("转账".to_string(), "zhuanzhang".to_string()),
        ];
        app.start_practice(ExerciseKind::WrongWords(words));
        app.blind_mode = true;
        if let Page::Practice(ps) = &mut app.page {
            let ch = ps.session.chars()[0];
            let wrong = if ch == 'q' { 'w' } else { 'q' };
            ps.session.type_char(wrong, Instant::now());
            while !ps.session.is_finished() {
                let c = ps.session.expected().expect("未完成前应有下一字符");
                ps.session.type_char(c, Instant::now());
            }
        }
        render(&mut app);
        match &app.page {
            Page::Practice(ps) => {
                assert!(ps.result.is_some());
                assert_eq!(ps.kind.mode(), "错词复习");
                assert!(!ps.wrong_words.is_empty(), "按错后应统计到错词");
                assert_eq!(ps.wrong_words[0].0, "取款");
            }
            _ => panic!("应在练习页"),
        }
        let saved = app.history.records.last().unwrap();
        assert_eq!(saved.mode, "错词复习");
        assert_eq!(saved.wrong_words[0].0, "取款");
        assert!(saved.is_pinyin());
    }

    #[test]
    fn game_page_renders_and_saves_result() {
        let mut app = seeded_app("game");
        app.open_game();
        render(&mut app);
        // 模拟字母雨进行中：手动放一个字母、打中一个、漏掉三个结束
        match &mut app.page {
            Page::Game(gs) => {
                gs.drops.push(crate::app::GameDrop { ch: 'a', x: 0.5, y: 0.6, speed: 0.1, color: 0 });
                gs.score = 30;
                gs.lives = 1;
                gs.drops.push(crate::app::GameDrop { ch: 'b', x: 0.3, y: 1.2, speed: 0.1, color: 1 });
                // y >= 1 会在 advance 里判为漏掉；为保持 dt 有效，把 last_tick 推到刚过去
                gs.finished = false;
                let _ = &gs.result;
            }
            _ => panic!("应在游戏页"),
        }
        let before = app.history.records.len();
        // 兜底：直接把 lives 置零并走 advance 结束，测试渲染与结算保存
        if let Page::Game(gs) = &mut app.page {
            gs.lives = 0;
            let now = std::time::Instant::now();
            let mut rng = Rng::new(11);
            gs.advance(now + std::time::Duration::from_secs(1), &mut rng);
        }
        render(&mut app);
        assert_eq!(app.history.records.len(), before + 1);
        let saved = app.history.records.last().unwrap();
        assert_eq!(saved.mode, "打字游戏");
        assert_eq!(saved.score, 30);
    }
}
