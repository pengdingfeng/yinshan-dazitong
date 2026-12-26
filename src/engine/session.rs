use std::collections::BTreeMap;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharState {
    Pending,
    Correct,
    Wrong,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorPolicy {
    /// 必须按对才前进；按错只提示，不移动光标
    Block,
    /// 按错也前进并标红，可用退格修正（限时测试用）
    Advance,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypeOutcome {
    Hit,
    Miss,
    Blocked,
    Finished,
    Ignored,
}

#[derive(Clone, Debug)]
pub struct SessionResult {
    pub duration_secs: f64,
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f32,
    pub wrong_keystrokes: u32,
    pub correct_chars: u32,
    pub timed_out: bool,
    pub units: u32,
    /// 本组按错的「目标字符」及次数，按次数降序
    pub mistakes: Vec<(char, u32)>,
    /// 本组每次按错时的光标位置（用于定位打错的词）
    pub wrong_positions: Vec<usize>,
}

pub struct TypingSession {
    chars: Vec<char>,
    states: Vec<CharState>,
    cursor: usize,
    policy: ErrorPolicy,
    limit: Option<Duration>,
    unit_marks: Vec<(usize, u32)>,
    started: Option<Instant>,
    finished: Option<Instant>,
    timed_out: bool,
    keystrokes: u32,
    correct_keystrokes: u32,
    wrong_keystrokes: u32,
    /// 目标字符 -> 按错次数
    wrong_by_char: BTreeMap<char, u32>,
    /// 每次按错时的光标位置
    wrong_positions: Vec<usize>,
}

impl TypingSession {
    pub fn new(text: &str, policy: ErrorPolicy, limit: Option<Duration>, unit_marks: Vec<(usize, u32)>) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let states = vec![CharState::Pending; chars.len()];
        Self {
            chars,
            states,
            cursor: 0,
            policy,
            limit,
            unit_marks,
            started: None,
            finished: None,
            timed_out: false,
            keystrokes: 0,
            correct_keystrokes: 0,
            wrong_keystrokes: 0,
            wrong_by_char: BTreeMap::new(),
            wrong_positions: Vec::new(),
        }
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn states(&self) -> &[CharState] {
        &self.states
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn expected(&self) -> Option<char> {
        self.chars.get(self.cursor).copied()
    }

    pub fn is_finished(&self) -> bool {
        self.finished.is_some()
    }

    pub fn type_char(&mut self, ch: char, now: Instant) -> TypeOutcome {
        if self.is_finished() || self.cursor >= self.chars.len() {
            return TypeOutcome::Ignored;
        }
        if self.started.is_none() {
            self.started = Some(now);
        }
        self.keystrokes += 1;
        if ch == self.chars[self.cursor] {
            self.states[self.cursor] = CharState::Correct;
            self.correct_keystrokes += 1;
            self.cursor += 1;
            if self.cursor >= self.chars.len() {
                self.finished = Some(now);
                return TypeOutcome::Finished;
            }
            TypeOutcome::Hit
        } else {
            self.wrong_keystrokes += 1;
            *self.wrong_by_char.entry(self.chars[self.cursor]).or_insert(0) += 1;
            self.wrong_positions.push(self.cursor);
            self.states[self.cursor] = CharState::Wrong;
            if self.policy == ErrorPolicy::Advance {
                self.cursor += 1;
                if self.cursor >= self.chars.len() {
                    self.finished = Some(now);
                    return TypeOutcome::Finished;
                }
                TypeOutcome::Miss
            } else {
                TypeOutcome::Blocked
            }
        }
    }

    pub fn backspace(&mut self) -> bool {
        if self.policy != ErrorPolicy::Advance || self.is_finished() || self.cursor == 0 {
            return false;
        }
        self.cursor -= 1;
        self.states[self.cursor] = CharState::Pending;
        true
    }

    /// 限时模式到点收卷；返回 true 表示本次调用令会话结束
    pub fn tick(&mut self, now: Instant) -> bool {
        if self.is_finished() {
            return false;
        }
        if let (Some(limit), Some(started)) = (self.limit, self.started) {
            if now.saturating_duration_since(started) >= limit {
                self.finished = Some(started + limit);
                self.timed_out = true;
                return true;
            }
        }
        false
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        match (self.started, self.finished) {
            (Some(s), Some(f)) => f.saturating_duration_since(s),
            (Some(s), None) => now.saturating_duration_since(s),
            _ => Duration::ZERO,
        }
    }

    pub fn correct_chars(&self) -> u32 {
        self.states.iter().filter(|s| **s == CharState::Correct).count() as u32
    }

    pub fn wrong_chars(&self) -> u32 {
        self.states.iter().filter(|s| **s == CharState::Wrong).count() as u32
    }

    pub fn wrong_keystrokes(&self) -> u32 {
        self.wrong_keystrokes
    }

    /// 本组易错键：目标字符 + 按错次数，次数降序、同次数按字符升序
    pub fn mistakes(&self) -> Vec<(char, u32)> {
        let mut v: Vec<(char, u32)> = self.wrong_by_char.iter().map(|(c, n)| (*c, *n)).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v
    }

    pub fn wrong_positions(&self) -> &[usize] {
        &self.wrong_positions
    }

    pub fn accuracy(&self) -> f32 {
        if self.keystrokes == 0 {
            return 100.0;
        }
        self.correct_keystrokes as f32 / self.keystrokes as f32 * 100.0
    }

    pub fn wpm(&self, now: Instant) -> f64 {
        let secs = self.elapsed(now).as_secs_f64();
        if secs < 0.2 {
            return 0.0;
        }
        self.correct_chars() as f64 / 5.0 / (secs / 60.0)
    }

    pub fn raw_wpm(&self, now: Instant) -> f64 {
        let secs = self.elapsed(now).as_secs_f64();
        if secs < 0.2 {
            return 0.0;
        }
        (self.correct_chars() + self.wrong_chars()) as f64 / 5.0 / (secs / 60.0)
    }

    pub fn completed_units(&self) -> u32 {
        self.unit_marks
            .iter()
            .filter(|(end_idx, _)| self.cursor > *end_idx)
            .map(|(_, units)| *units)
            .sum()
    }

    pub fn units_per_min(&self, now: Instant) -> f64 {
        let secs = self.elapsed(now).as_secs_f64();
        if secs < 0.2 {
            return 0.0;
        }
        self.completed_units() as f64 / (secs / 60.0)
    }

    pub fn result(&self, now: Instant) -> SessionResult {
        SessionResult {
            duration_secs: self.elapsed(now).as_secs_f64(),
            wpm: self.wpm(now),
            raw_wpm: self.raw_wpm(now),
            accuracy: self.accuracy(),
            wrong_keystrokes: self.wrong_keystrokes,
            correct_chars: self.correct_chars(),
            timed_out: self.timed_out,
            units: self.completed_units(),
            mistakes: self.mistakes(),
            wrong_positions: self.wrong_positions.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t0() -> Instant {
        Instant::now()
    }

    #[test]
    fn block_policy_requires_correct_key() {
        let start = t0();
        let mut s = TypingSession::new("ab", ErrorPolicy::Block, None, vec![]);
        assert_eq!(s.type_char('x', start), TypeOutcome::Blocked);
        assert_eq!(s.cursor(), 0);
        assert_eq!(s.states()[0], CharState::Wrong);
        assert_eq!(s.wrong_keystrokes(), 1);
        assert_eq!(s.type_char('a', start + Duration::from_secs(1)), TypeOutcome::Hit);
        assert_eq!(s.cursor(), 1);
        assert_eq!(s.states()[0], CharState::Correct);
        assert_eq!(s.type_char('b', start + Duration::from_secs(2)), TypeOutcome::Finished);
        assert!(s.is_finished());
        assert_eq!(s.type_char('c', start + Duration::from_secs(3)), TypeOutcome::Ignored);
    }

    #[test]
    fn advance_policy_marks_wrong_and_backspace_fixes() {
        let start = t0();
        let mut s = TypingSession::new("abc", ErrorPolicy::Advance, None, vec![]);
        assert_eq!(s.type_char('a', start), TypeOutcome::Hit);
        assert_eq!(s.type_char('x', start + Duration::from_millis(500)), TypeOutcome::Miss);
        assert_eq!(s.cursor(), 2);
        assert_eq!(s.states(), &[CharState::Correct, CharState::Wrong, CharState::Pending]);
        assert!(s.backspace());
        assert_eq!(s.cursor(), 1);
        assert_eq!(s.states()[1], CharState::Pending);
        assert_eq!(s.type_char('b', start + Duration::from_secs(1)), TypeOutcome::Hit);
        assert_eq!(s.type_char('c', start + Duration::from_secs(2)), TypeOutcome::Finished);
    }

    #[test]
    fn wpm_and_accuracy_math() {
        let start = t0();
        // 25 个正确字符 -> 5 words，用时 60s -> 5 WPM
        let text = "a".repeat(25);
        let mut s = TypingSession::new(&text, ErrorPolicy::Block, None, vec![]);
        for i in 0..25 {
            s.type_char('a', start + Duration::from_secs_f64(i as f64 * 2.0));
        }
        let end = start + Duration::from_secs(60);
        assert!(s.is_finished());
        let r = s.result(end);
        assert!((r.duration_secs - 48.0).abs() < 1e-6);
        assert!((r.wpm - 25.0 / 5.0 / (48.0 / 60.0)).abs() < 1e-6);
        assert_eq!(r.accuracy, 100.0);
    }

    #[test]
    fn accuracy_counts_wrong_keystrokes() {
        let start = t0();
        let mut s = TypingSession::new("ab", ErrorPolicy::Block, None, vec![]);
        s.type_char('a', start);
        s.type_char('x', start + Duration::from_secs(1));
        s.type_char('b', start + Duration::from_secs(2));
        // 2 次正确 + 1 次错误 -> 66.7%
        assert!((s.accuracy() - 66.666_67).abs() < 0.01);
    }

    #[test]
    fn timed_test_finishes_on_limit() {
        let start = t0();
        let mut s = TypingSession::new("abcdef", ErrorPolicy::Advance, Some(Duration::from_secs(60)), vec![]);
        s.type_char('a', start);
        assert!(!s.tick(start + Duration::from_secs(59)));
        assert!(s.tick(start + Duration::from_secs(60)));
        assert!(s.is_finished());
        s.tick(start + Duration::from_secs(70));
        let r = s.result(start + Duration::from_secs(70));
        assert!(r.timed_out);
        assert!((r.duration_secs - 60.0).abs() < 1e-6);
    }

    #[test]
    fn advance_typos_in_word_stay_aligned() {
        let start = t0();
        let target = "friend it student some over forest black day could tell would table after";
        let typed = "frjend it studemt some over forast black day could tell would tablr after";
        let mut s = TypingSession::new(target, ErrorPolicy::Advance, None, vec![]);
        for (i, ch) in typed.chars().enumerate() {
            s.type_char(ch, start + Duration::from_millis(i as u64 * 60));
        }
        assert!(s.is_finished());
        let r = s.result(start + Duration::from_secs(30));
        assert_eq!(r.correct_chars, 69);
        assert_eq!(r.wrong_keystrokes, 4);
        assert!((r.accuracy - (69.0 / 73.0 * 100.0)).abs() < 0.05);
    }

    #[test]
    fn completed_units_track_hanzi_phrases() {
        let start = t0();
        // "nihao " = 6 chars, phrase ends at index 4（"你好" 2 字）
        let mut s = TypingSession::new("nihao ", ErrorPolicy::Advance, None, vec![(4, 2)]);
        for (i, ch) in "nihao".chars().enumerate() {
            s.type_char(ch, start + Duration::from_secs(i as u64));
        }
        assert_eq!(s.completed_units(), 2);
        assert_eq!(s.units_per_min(start + Duration::from_secs(5)), 24.0);
        s.type_char(' ', start + Duration::from_secs(6));
        assert!(s.is_finished());
    }

    #[test]
    fn mistakes_track_expected_char_frequency() {
        let start = t0();
        let mut s = TypingSession::new("aba", ErrorPolicy::Block, None, vec![]);
        assert_eq!(s.type_char('x', start), TypeOutcome::Blocked); // 目标 a
        assert_eq!(s.type_char('y', start), TypeOutcome::Blocked); // 目标 a
        assert_eq!(s.type_char('a', start), TypeOutcome::Hit);
        assert_eq!(s.type_char('z', start), TypeOutcome::Blocked); // 目标 b
        assert_eq!(s.type_char('b', start), TypeOutcome::Hit);
        assert_eq!(s.type_char('a', start), TypeOutcome::Finished);
        assert_eq!(s.mistakes(), vec![('a', 2), ('b', 1)]);
        assert_eq!(s.result(start).mistakes, s.mistakes());
        // 两次按错都发生在光标 0（目标 a），第三次在光标 1（目标 b）
        assert_eq!(s.wrong_positions(), &[0, 0, 1]);
    }

    #[test]
    fn advance_policy_mistakes_count_per_target() {
        let start = t0();
        let mut s = TypingSession::new("abc", ErrorPolicy::Advance, None, vec![]);
        s.type_char('a', start);
        s.type_char('x', start); // 目标 b
        s.type_char('y', start); // 目标 c
        assert!(s.is_finished());
        assert_eq!(s.mistakes(), vec![('b', 1), ('c', 1)]);
    }
}

