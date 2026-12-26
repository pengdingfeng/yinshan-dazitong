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
        }
        let marks = pinyin.as_ref().map(|pt| pt.unit_marks.clone()).unwrap_or_default();
        let session = TypingSession::new(&text, policy, limit, marks);
        Self { kind, session, pinyin, flash: None, saved: false, result: None, prev_delta: None }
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
}
