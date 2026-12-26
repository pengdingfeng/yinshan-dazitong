use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::content::zh::{self, ZhKind, SENTENCE_ROUND};
use crate::content::{articles, build_key_drill, random_pinyin, random_words, PinyinText, LESSONS};
use crate::engine::keymap::PhysKey;
use crate::engine::rng::Rng;
use crate::engine::session::{ErrorPolicy, SessionResult, TypingSession};
use crate::store::{History, Record};
use crate::ui;

pub enum Page {
    Home,
    Practice(PracticeState),
    History,
    Library(LibraryState),
    Game(GameState),
}

pub struct LibraryState {
    pub tab: ZhKind,
    pub category: Option<&'static str>,
    pub page: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExerciseKind {
    KeyDrill(usize),
    Words,
    Article(usize),
    Pinyin,
    ZhArticle(usize),
    ZhSentences(usize),
    ZhDialogue(usize),
    Test { secs: u32 },
    ZhTest { secs: u32 },
    /// 错词复习：(汉字, 拼音) 列表
    WrongWords(Vec<(String, String)>),
}

impl ExerciseKind {
    pub fn is_test(&self) -> bool {
        matches!(self, ExerciseKind::Test { .. } | ExerciseKind::ZhTest { .. })
    }

    /// 限时秒数（仅限时测试类）
    pub fn test_secs(&self) -> Option<u32> {
        match self {
            ExerciseKind::Test { secs } | ExerciseKind::ZhTest { secs } => Some(*secs),
            _ => None,
        }
    }

    /// 拼音录入类：按「字/分」计速
    pub fn is_pinyin(&self) -> bool {
        matches!(
            self,
            ExerciseKind::Pinyin
                | ExerciseKind::ZhArticle(_)
                | ExerciseKind::ZhSentences(_)
                | ExerciseKind::ZhDialogue(_)
                | ExerciseKind::ZhTest { .. }
                | ExerciseKind::WrongWords(_)
        )
    }

    pub fn mode(&self) -> &'static str {
        match self {
            ExerciseKind::KeyDrill(_) => "键位练习",
            ExerciseKind::Words => "英文单词",
            ExerciseKind::Article(_) => "英文文章",
            ExerciseKind::Pinyin => "拼音词语",
            ExerciseKind::ZhArticle(_) => "中文文章",
            ExerciseKind::ZhSentences(_) => "常见句子",
            ExerciseKind::ZhDialogue(_) => "常见对话",
            ExerciseKind::Test { .. } => "英文测试",
            ExerciseKind::ZhTest { .. } => "中文测试",
            ExerciseKind::WrongWords(_) => "错词复习",
        }
    }

    pub fn kind(&self) -> &'static str {
        if self.is_test() { "test" } else { "practice" }
    }

    pub fn label(&self) -> String {
        match self {
            ExerciseKind::KeyDrill(i) => LESSONS[(*i).min(LESSONS.len() - 1)].name.to_string(),
            ExerciseKind::Words => "随机单词".to_string(),
            ExerciseKind::Article(i) => {
                let arts = articles();
                arts[(*i).min(arts.len() - 1)].title.clone()
            }
            ExerciseKind::Pinyin => "随机词语".to_string(),
            ExerciseKind::ZhArticle(i) => zh::nth_of(ZhKind::Article, *i).title.clone(),
            ExerciseKind::ZhSentences(_) => format!("共 {SENTENCE_ROUND} 句"),
            ExerciseKind::ZhDialogue(i) => zh::nth_of(ZhKind::Dialogue, *i).title.clone(),
            ExerciseKind::Test { secs } => format!("{secs} 秒"),
            ExerciseKind::ZhTest { secs } => format!("{} 分钟", secs / 60),
            ExerciseKind::WrongWords(words) => format!("{} 词", words.len()),
        }
    }

    pub fn title(&self) -> String {
        match self {
            ExerciseKind::KeyDrill(i) => LESSONS[(*i).min(LESSONS.len() - 1)].name.to_string(),
            ExerciseKind::Words => "英文单词练习".to_string(),
            ExerciseKind::Article(_) => format!("文章练习 · {}", self.label()),
            ExerciseKind::Pinyin => "拼音词语练习".to_string(),
            ExerciseKind::ZhArticle(_) => format!("中文文章 · {}", self.label()),
            ExerciseKind::ZhSentences(_) => "常见句子练习".to_string(),
            ExerciseKind::ZhDialogue(_) => format!("常见对话 · {}", self.label()),
            ExerciseKind::Test { secs } => format!("限时测试 · {secs} 秒"),
            ExerciseKind::ZhTest { secs } => format!("中文模拟考 · {} 分钟", secs / 60),
            ExerciseKind::WrongWords(_) => "错词复习".to_string(),
        }
    }

    /// 「换一组」：文章/对话取下一篇，句子换一组随机，其余重新随机
    pub fn next_group(&self, rng: &mut Rng) -> ExerciseKind {
        match self {
            ExerciseKind::Article(i) => ExerciseKind::Article((i + 1) % articles().len()),
            ExerciseKind::ZhArticle(i) => ExerciseKind::ZhArticle((i + 1) % zh::count_of(ZhKind::Article)),
            ExerciseKind::ZhDialogue(i) => ExerciseKind::ZhDialogue((i + 1) % zh::count_of(ZhKind::Dialogue)),
            ExerciseKind::ZhSentences(_) => {
                ExerciseKind::ZhSentences(rng.below(zh::count_of(ZhKind::Sentence).max(1)))
            }
            ExerciseKind::WrongWords(words) => {
                let mut w = words.clone();
                for i in (1..w.len()).rev() {
                    let j = rng.below(i + 1);
                    w.swap(i, j);
                }
                ExerciseKind::WrongWords(w)
            }
            other => other.clone(),
        }
    }
}

pub struct PracticeState {
    pub kind: ExerciseKind,
    pub session: TypingSession,
    pub pinyin: Option<PinyinText>,
    pub flash: Option<(PhysKey, bool, Instant)>,
    pub saved: bool,
    pub result: Option<SessionResult>,
    /// 结算时与上一次同模式成绩的差值（本组 - 上次）
    pub prev_delta: Option<f64>,
    /// 本组打错的词（汉字, 拼音, 错误次数），结算时计算
    pub wrong_words: Vec<(String, String, u32)>,
}

impl PracticeState {
    pub fn new(kind: ExerciseKind, rng: &mut Rng) -> Self {
        let mut pinyin: Option<PinyinText> = None;
        let policy;
        let limit;
        let text: String;
        match &kind {
            ExerciseKind::KeyDrill(i) => {
                text = build_key_drill(*i, rng);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::Words => {
                text = random_words(rng, 30);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::Article(i) => {
                let arts = articles();
                let a = &arts[(*i).min(arts.len() - 1)];
                text = a.body.clone();
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::Pinyin => {
                let pt = random_pinyin(rng, 10);
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::ZhArticle(i) => {
                let pt = zh::nth_of(ZhKind::Article, *i).pt.clone();
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::ZhSentences(start) => {
                let pt = zh::sentence_round_from(*start, SENTENCE_ROUND);
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::ZhDialogue(i) => {
                let pt = zh::nth_of(ZhKind::Dialogue, *i).pt.clone();
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = None;
            }
            ExerciseKind::Test { secs } => {
                let count = match *secs {
                    0..=30 => 90,
                    31..=60 => 170,
                    _ => 300,
                };
                text = random_words(rng, count);
                policy = ErrorPolicy::Advance;
                limit = Some(Duration::from_secs(*secs as u64));
            }
            ExerciseKind::ZhTest { secs } => {
                // 中文模拟考：按 240 字/分上限随机拼接多篇语料，答错不前进（和中文练习一致）
                let need = zh::timed_test_hanzi(*secs);
                let pt = zh::random_stream(rng, need);
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = Some(Duration::from_secs(*secs as u64));
            }
            ExerciseKind::WrongWords(words) => {
                let pt = crate::content::pinyin_text_from_pairs(words);
                text = pt.text.clone();
                pinyin = Some(pt);
                policy = ErrorPolicy::Block;
                limit = None;
            }
        }
        let marks = pinyin.as_ref().map(|pt| pt.unit_marks.clone()).unwrap_or_default();
        let session = TypingSession::new(&text, policy, limit, marks);
        Self { kind, session, pinyin, flash: None, saved: false, result: None, prev_delta: None, wrong_words: Vec::new() }
    }

    pub fn speed_of(&self, r: &SessionResult) -> f64 {
        if self.kind.is_pinyin() {
            pinyin_speed(r)
        } else {
            r.wpm
        }
    }

    pub fn speed_unit(&self) -> &'static str {
        if self.kind.is_pinyin() { "字/分" } else { "WPM" }
    }
}

pub fn pinyin_speed(r: &SessionResult) -> f64 {
    r.units as f64 / (r.duration_secs.max(0.5) / 60.0)
}

pub fn make_record(kind: &ExerciseKind, r: &SessionResult) -> Record {
    let speed = if kind.is_pinyin() { pinyin_speed(r) } else { r.wpm };
    Record {
        ts: crate::store::now_ts(),
        kind: kind.kind().to_string(),
        mode: kind.mode().to_string(),
        label: kind.label(),
        duration_secs: r.duration_secs,
        speed,
        accuracy: r.accuracy,
        errors: r.wrong_keystrokes,
        chars: r.correct_chars,
        mistakes: r.mistakes.iter().take(10).copied().collect(),
        score: 0,
        wrong_words: Vec::new(),
    }
}

// ---------------- 打字游戏「字母雨」 ----------------

pub const GAME_LIVES: u8 = 3;

#[derive(Clone, Debug)]
pub struct GameDrop {
    pub ch: char,
    /// 横向位置 0..1
    pub x: f32,
    /// 纵向进度 0..1（1 = 触底）
    pub y: f32,
    /// 每秒下落进度
    pub speed: f32,
    pub color: usize,
}

#[derive(Clone, Debug)]
pub struct GamePopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub good: bool,
    pub at: Instant,
}

#[derive(Clone, Debug)]
pub struct GameResult {
    pub score: u32,
    pub max_combo: u32,
    pub hits: u32,
    pub misses: u32,
    pub wrong: u32,
    pub duration_secs: f32,
    pub accuracy: f32,
    pub wpm: f64,
    pub best: u32,
    pub new_best: bool,
    pub mistakes: Vec<(char, u32)>,
}

pub struct GameState {
    pub drops: Vec<GameDrop>,
    pub popups: Vec<GamePopup>,
    pub score: u32,
    pub combo: u32,
    pub max_combo: u32,
    pub lives: u8,
    pub hits: u32,
    pub misses: u32,
    pub wrong: u32,
    wrong_by_char: BTreeMap<char, u32>,
    pub elapsed: f32,
    spawn_acc: f32,
    last_tick: Instant,
    pub best_before: u32,
    pub finished: bool,
    pub result: Option<GameResult>,
    pub saved: bool,
}

impl GameState {
    pub fn new(best_before: u32) -> Self {
        Self {
            drops: Vec::new(),
            popups: Vec::new(),
            score: 0,
            combo: 0,
            max_combo: 0,
            lives: GAME_LIVES,
            hits: 0,
            misses: 0,
            wrong: 0,
            wrong_by_char: BTreeMap::new(),
            elapsed: 0.0,
            spawn_acc: 0.0,
            last_tick: Instant::now(),
            best_before,
            finished: false,
            result: None,
            saved: false,
        }
    }

    /// 随时间解锁字母池：先基准行，再上排，最后全部
    fn letter_pool(elapsed: f32) -> &'static str {
        if elapsed < 12.0 {
            "asdfghjkl"
        } else if elapsed < 26.0 {
            "asdfghjklqwertyuiop"
        } else {
            "abcdefghijklmnopqrstuvwxyz"
        }
    }

    fn spawn_interval(elapsed: f32) -> f32 {
        (1.05 - elapsed * 0.0075).max(0.45)
    }

    fn fall_speed(elapsed: f32) -> f32 {
        (0.105 + elapsed * 0.0011).min(0.22)
    }

    /// 按真实时间推进：生成、下落、漏掉扣命、过期弹字
    pub fn advance(&mut self, now: Instant, rng: &mut Rng) {
        if self.finished {
            self.last_tick = now;
            return;
        }
        let dt = now.saturating_duration_since(self.last_tick).as_secs_f32().min(0.1);
        self.last_tick = now;
        if dt <= 0.0 {
            return;
        }
        self.elapsed += dt;
        self.spawn_acc += dt;
        let interval = Self::spawn_interval(self.elapsed);
        while self.spawn_acc >= interval && self.drops.len() < 9 {
            self.spawn_acc -= interval;
            self.spawn(rng);
        }
        for d in &mut self.drops {
            d.y += d.speed * dt;
        }
        let mut escaped: Vec<GameDrop> = Vec::new();
        self.drops.retain(|d| {
            if d.y >= 1.0 {
                escaped.push(d.clone());
                false
            } else {
                true
            }
        });
        for d in escaped {
            self.misses += 1;
            self.combo = 0;
            self.lives = self.lives.saturating_sub(1);
            self.popups.push(GamePopup { x: d.x, y: 1.0, text: "漏掉".into(), good: false, at: now });
            if self.lives == 0 {
                self.finish();
                break;
            }
        }
        self.popups.retain(|p| now.saturating_duration_since(p.at).as_secs_f32() < 0.7);
    }

    fn spawn(&mut self, rng: &mut Rng) {
        let pool: Vec<char> = Self::letter_pool(self.elapsed).chars().collect();
        let mut ch = pool[rng.below(pool.len())];
        for _ in 0..6 {
            if !self.drops.iter().any(|d| d.ch == ch) {
                break;
            }
            ch = pool[rng.below(pool.len())];
        }
        let pick_x = |rng: &mut Rng| 0.04 + (rng.below(920) as f32) / 1000.0 * 0.92;
        let mut x = pick_x(rng);
        for _ in 0..6 {
            if !self.drops.iter().any(|d| (d.x - x).abs() < 0.13) {
                break;
            }
            x = pick_x(rng);
        }
        let base = Self::fall_speed(self.elapsed);
        let jitter = 0.9 + (rng.below(200) as f32) / 1000.0;
        self.drops.push(GameDrop { ch, x, y: 0.0, speed: base * jitter, color: rng.below(6) });
    }

    /// 按下一个字母：打中屏上最靠下的同字母返回 true，否则记一次按错
    pub fn press_char(&mut self, ch: char, now: Instant) -> bool {
        if self.finished {
            return false;
        }
        let c = ch.to_ascii_lowercase();
        if !c.is_ascii_alphabetic() {
            return false;
        }
        let idx = self
            .drops
            .iter()
            .enumerate()
            .filter(|(_, d)| d.ch == c)
            .max_by(|a, b| a.1.y.partial_cmp(&b.1.y).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i);
        if let Some(i) = idx {
            let d = self.drops.remove(i);
            self.hits += 1;
            self.combo += 1;
            self.max_combo = self.max_combo.max(self.combo);
            self.score += 10;
            self.popups.push(GamePopup { x: d.x, y: d.y, text: "+10".into(), good: true, at: now });
            true
        } else {
            self.wrong += 1;
            self.combo = 0;
            *self.wrong_by_char.entry(c).or_insert(0) += 1;
            self.popups.push(GamePopup { x: 0.5, y: 0.94, text: "按错".into(), good: false, at: now });
            false
        }
    }

    fn finish(&mut self) {
        self.finished = true;
        let total = self.hits + self.wrong;
        let accuracy = if total == 0 { 100.0 } else { self.hits as f32 / total as f32 * 100.0 };
        let secs = self.elapsed.max(0.5);
        let mut mistakes: Vec<(char, u32)> = self.wrong_by_char.iter().map(|(c, n)| (*c, *n)).collect();
        mistakes.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        self.result = Some(GameResult {
            score: self.score,
            max_combo: self.max_combo,
            hits: self.hits,
            misses: self.misses,
            wrong: self.wrong,
            duration_secs: self.elapsed,
            accuracy,
            wpm: self.hits as f64 / 5.0 / (secs as f64 / 60.0),
            best: self.best_before.max(self.score),
            new_best: self.score > self.best_before,
            mistakes,
        });
    }
}

pub fn make_game_record(r: &GameResult) -> Record {
    Record {
        ts: crate::store::now_ts(),
        kind: "practice".into(),
        mode: "打字游戏".into(),
        label: "字母雨".into(),
        duration_secs: r.duration_secs as f64,
        speed: r.wpm,
        accuracy: r.accuracy,
        errors: r.wrong + r.misses,
        chars: r.hits,
        mistakes: r.mistakes.iter().take(10).copied().collect(),
        score: r.score,
        wrong_words: Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChartTab {
    English,
    Chinese,
}

pub struct DaziApp {
    pub page: Page,
    pub history: History,
    pub rng: Rng,
    pub confirm_clear: Option<Instant>,
    pub history_page: usize,
    pub history_chart: ChartTab,
    /// 导出 CSV 的即时反馈（文案, 时间）
    pub export_note: Option<(String, Instant)>,
    /// 盲打模式：中文练习隐藏拼音与下一键提示
    pub blind_mode: bool,
    /// 成绩页：是否打开错键热力图弹窗
    pub show_heatmap: bool,
}

impl DaziApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::fonts::install(&cc.egui_ctx);
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        Self {
            page: Page::Home,
            history: History::load(),
            rng: Rng::from_time(),
            confirm_clear: None,
            history_page: 0,
            history_chart: ChartTab::English,
            export_note: None,
            blind_mode: false,
            show_heatmap: false,
        }
    }

    pub fn start_practice(&mut self, kind: ExerciseKind) {
        let ps = PracticeState::new(kind, &mut self.rng);
        self.page = Page::Practice(ps);
    }

    pub fn open_history(&mut self) {
        self.history_page = 0;
        self.confirm_clear = None;
        self.page = Page::History;
    }

    pub fn open_library(&mut self, tab: ZhKind) {
        self.page = Page::Library(LibraryState { tab, category: None, page: 0 });
    }

    pub fn open_game(&mut self) {
        let best = self.history.best_game_score();
        self.page = Page::Game(GameState::new(best));
    }
}

impl eframe::App for DaziApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ui::theme::BG))
            .show(ui, |ui| match &self.page {
                Page::Home => ui::home::show(ui, self),
                Page::Practice(_) => ui::practice::show(ui, self),
                Page::History => ui::history::show(ui, self),
                Page::Library(_) => ui::library::show(ui, self),
                Page::Game(_) => ui::game::show(ui, self),
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zh_test_is_timed_pinyin_test() {
        let k = ExerciseKind::ZhTest { secs: 180 };
        assert!(k.is_test());
        assert!(k.is_pinyin());
        assert_eq!(k.kind(), "test");
        assert_eq!(k.mode(), "中文测试");
        assert_eq!(k.label(), "3 分钟");
        assert_eq!(k.title(), "中文模拟考 · 3 分钟");
        assert_eq!(k.test_secs(), Some(180));
        let mut rng = Rng::new(3);
        let ps = PracticeState::new(k, &mut rng);
        let pt = ps.pinyin.as_ref().expect("中文模拟考应有词格数据");
        let total: u32 = pt.unit_marks.iter().map(|(_, n)| *n).sum();
        assert!(total >= zh::timed_test_hanzi(180));
        assert_eq!(ps.speed_unit(), "字/分");
    }

    #[test]
    fn game_hit_miss_finish_and_record() {
        let mut rng = Rng::new(42);
        let mut g = GameState::new(50);
        let t0 = Instant::now();
        g.drops.push(GameDrop { ch: 'a', x: 0.3, y: 0.5, speed: 0.1, color: 0 });
        g.drops.push(GameDrop { ch: 'a', x: 0.7, y: 0.8, speed: 0.1, color: 1 });
        // 同字母取最靠下的击落
        assert!(g.press_char('A', t0));
        assert_eq!((g.score, g.combo, g.max_combo), (10, 1, 1));
        assert_eq!(g.drops.len(), 1);
        assert_eq!(g.drops[0].x, 0.3);
        // 按错计错并断连击
        assert!(!g.press_char('z', t0));
        assert_eq!((g.wrong, g.combo), (1, 0));
        // 漏掉扣命
        g.drops.clear();
        g.drops.push(GameDrop { ch: 'b', x: 0.5, y: 0.98, speed: 0.1, color: 0 });
        g.advance(t0 + Duration::from_millis(200), &mut rng);
        g.advance(t0 + Duration::from_millis(400), &mut rng);
        assert_eq!((g.misses, g.lives), (1, 2));
        assert!(g.drops.is_empty());
        // 命耗尽后结束并结算
        g.lives = 1;
        g.drops.push(GameDrop { ch: 'c', x: 0.5, y: 0.98, speed: 0.1, color: 0 });
        g.advance(t0 + Duration::from_millis(600), &mut rng);
        g.advance(t0 + Duration::from_millis(800), &mut rng);
        assert!(g.finished);
        let r = g.result.clone().expect("结束后应有结算");
        assert_eq!((r.score, r.max_combo, r.hits, r.misses, r.wrong), (10, 1, 1, 2, 1));
        assert!((r.accuracy - 50.0).abs() < 0.01);
        assert_eq!((r.best, r.new_best), (50, false));
        assert_eq!(r.mistakes, vec![('z', 1)]);
        let rec = make_game_record(&r);
        assert_eq!(rec.mode, "打字游戏");
        assert_eq!(rec.label, "字母雨");
        assert_eq!(rec.score, 10);
        assert_eq!(rec.kind, "practice");
    }

    #[test]
    fn game_new_best_is_flagged() {
        let mut g = GameState::new(0);
        let now = Instant::now();
        g.drops.push(GameDrop { ch: 'a', x: 0.5, y: 0.5, speed: 0.1, color: 0 });
        g.press_char('a', now);
        g.lives = 1;
        g.drops.push(GameDrop { ch: 'b', x: 0.5, y: 0.99, speed: 0.2, color: 0 });
        let mut rng = Rng::new(1);
        g.advance(now + Duration::from_millis(200), &mut rng);
        let r = g.result.clone().unwrap();
        assert_eq!((r.score, r.best, r.new_best), (10, 10, true));
    }
}
