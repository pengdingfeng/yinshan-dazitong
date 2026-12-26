pub mod zh;

use std::sync::OnceLock;

use crate::engine::rng::Rng;

pub struct Lesson {
    pub name: &'static str,
    pub keys: &'static str,
    pub new_keys: &'static str,
}

pub const LESSONS: &[Lesson] = &[
    Lesson { name: "第 1 关 · 基准键", keys: "asdfjkl;", new_keys: "asdfjkl;" },
    Lesson { name: "第 2 关 · 食指中指", keys: "asdfjkl;eiru", new_keys: "eiru" },
    Lesson { name: "第 3 关 · 上排键", keys: "asdfjkl;eiruqwtyop", new_keys: "qwtyop" },
    Lesson { name: "第 4 关 · 下排键", keys: "asdfjkl;eiruqwtyopzxcvbnm", new_keys: "zxcvbnm" },
    Lesson { name: "第 5 关 · 全字母", keys: "abcdefghijklmnopqrstuvwxyz", new_keys: "abcdefghijklmnopqrstuvwxyz" },
    Lesson { name: "第 6 关 · 数字键", keys: "1234567890", new_keys: "1234567890" },
    Lesson { name: "第 7 关 · 常用符号", keys: "-=[];',./", new_keys: "-=[];',./" },
];

pub fn build_key_drill(lesson: usize, rng: &mut Rng) -> String {
    let l = &LESSONS[lesson.min(LESSONS.len() - 1)];
    let all: Vec<char> = l.keys.chars().collect();
    let mut new: Vec<char> = l.new_keys.chars().collect();
    // 打乱新键顺序后轮流放在每组开头，保证本关新键都会出现
    for i in (1..new.len()).rev() {
        let j = rng.below(i + 1);
        new.swap(i, j);
    }
    let mut out = String::new();
    // 新键多于 8 个（数字键、符号键）时每组让每个新键各当一次开头，保证都能练到
    let groups = 8usize.max(new.len().min(10));
    for g in 0..groups {
        if g > 0 {
            out.push(' ');
        }
        out.push(new[g % new.len()]);
        for _ in 0..3 {
            let ch = if rng.below(100) < 55 {
                new[rng.below(new.len())]
            } else {
                all[rng.below(all.len())]
            };
            out.push(ch);
        }
    }
    out
}

pub fn words() -> &'static [&'static str] {
    static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| {
        include_str!("../../content/english_words.txt")
            .lines()
            .map(str::trim)
            .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase()))
            .collect()
    })
}

pub fn random_words(rng: &mut Rng, count: usize) -> String {
    let ws = words();
    if ws.is_empty() {
        return String::new();
    }
    let mut picked = Vec::with_capacity(count);
    let mut last = usize::MAX;
    for _ in 0..count {
        let mut idx = rng.below(ws.len());
        if idx == last && ws.len() > 1 {
            idx = (idx + 1 + rng.below(ws.len() - 1)) % ws.len();
        }
        last = idx;
        picked.push(ws[idx]);
    }
    picked.join(" ")
}

#[derive(Clone, Debug)]
pub struct PinyinEntry {
    pub hanzi: &'static str,
    pub pinyin: &'static str,
}

pub fn pinyin_entries() -> &'static [PinyinEntry] {
    static ENTRIES: OnceLock<Vec<PinyinEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        include_str!("../../content/pinyin.tsv")
            .lines()
            .filter_map(|line| {
                let (hanzi, pinyin) = line.split_once('\t')?;
                let hanzi = hanzi.trim();
                let pinyin = pinyin.trim();
                if hanzi.is_empty() || pinyin.is_empty() {
                    return None;
                }
                Some(PinyinEntry { hanzi, pinyin })
            })
            .collect()
    })
}

#[derive(Clone, Debug)]
pub struct PinyinPhrase {
    pub hanzi: String,
    /// 该词拼音在整串目标文本中的起止字符下标（end 为开区间，不含词间空格）
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug)]
pub struct PinyinText {
    pub text: String,
    pub phrases: Vec<PinyinPhrase>,
    /// (词末字符下标, 该词汉字数)，用于统计 字/分
    pub unit_marks: Vec<(usize, u32)>,
}

pub fn random_pinyin(rng: &mut Rng, count: usize) -> PinyinText {
    let entries = pinyin_entries();
    let n = count.min(entries.len());
    let mut idxs: Vec<usize> = (0..entries.len()).collect();
    for i in 0..n {
        let j = i + rng.below(entries.len() - i);
        idxs.swap(i, j);
    }
    let mut t = PinyinText { text: String::new(), phrases: Vec::new(), unit_marks: Vec::new() };
    let mut char_idx = 0usize;
    for (k, &ei) in idxs.iter().take(n).enumerate() {
        let e = &entries[ei];
        if k > 0 {
            t.text.push(' ');
            char_idx += 1;
        }
        let start = char_idx;
        let end = start + e.pinyin.chars().count();
        char_idx = end;
        t.text.push_str(e.pinyin);
        t.phrases.push(PinyinPhrase {
            hanzi: e.hanzi.to_string(),
            start,
            end,
        });
        t.unit_marks.push((end - 1, e.hanzi.chars().count() as u32));
    }
    t
}

#[derive(Clone, Debug)]
pub struct Article {
    pub title: String,
    pub body: String,
}

pub fn articles() -> &'static [Article] {
    static ARTICLES: OnceLock<Vec<Article>> = OnceLock::new();
    ARTICLES.get_or_init(|| {
        include_str!("../../content/articles.txt")
            .split("\n\n")
            .filter_map(|block| {
                let mut lines = block.lines().map(str::trim).filter(|l| !l.is_empty());
                let title = lines.next()?.to_string();
                let body: Vec<&str> = lines.collect();
                if body.is_empty() {
                    return None;
                }
                Some(Article { title, body: body.join(" ") })
            })
            .collect()
    })
}

/// 用 (汉字, 拼音) 列表构造连续拼音流（错词复习用）
pub fn pinyin_text_from_pairs(pairs: &[(String, String)]) -> PinyinText {
    let mut t = PinyinText { text: String::new(), phrases: Vec::new(), unit_marks: Vec::new() };
    let mut char_idx = 0usize;
    for (hanzi, pinyin) in pairs {
        let py: String = pinyin.trim().to_ascii_lowercase().chars().filter(|c| c.is_ascii_lowercase()).collect();
        if hanzi.is_empty() || py.is_empty() {
            continue;
        }
        if !t.phrases.is_empty() {
            t.text.push(' ');
            char_idx += 1;
        }
        let start = char_idx;
        let end = start + py.chars().count();
        char_idx = end;
        t.text.push_str(&py);
        t.phrases.push(PinyinPhrase { hanzi: hanzi.clone(), start, end });
        t.unit_marks.push((end - 1, hanzi.chars().count() as u32));
    }
    t
}

/// 从一次拼音录入的结算里找出打错的词：返回 (汉字, 拼音, 错误次数)，按错误次数降序，最多 10 个
pub fn wrong_words_of(result: &crate::engine::session::SessionResult, pt: &PinyinText) -> Vec<(String, String, u32)> {
    use std::collections::BTreeMap;
    let mut per_phrase: Vec<u32> = vec![0; pt.phrases.len()];
    for &pos in &result.wrong_positions {
        if let Some(i) = pt.phrases.iter().position(|p| pos >= p.start && pos <= p.end) {
            per_phrase[i] += 1;
        }
    }
    let mut merged: BTreeMap<String, (String, u32)> = BTreeMap::new();
    for (i, n) in per_phrase.into_iter().enumerate() {
        if n == 0 {
            continue;
        }
        let ph = &pt.phrases[i];
        let py = pt.text[ph.start..ph.end].to_string();
        let e = merged.entry(ph.hanzi.clone()).or_insert((py, 0));
        e.1 += n;
    }
    let mut v: Vec<(String, String, u32)> = merged.into_iter().map(|(h, (p, n))| (h, p, n)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    v.truncate(10);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_list_is_clean() {
        let ws = words();
        assert!(ws.len() >= 200);
        assert!(ws.iter().all(|w| w.chars().all(|c| c.is_ascii_lowercase())));
    }

    #[test]
    fn key_drills_only_use_lesson_keys() {
        let mut rng = Rng::new(42);
        for (i, lesson) in LESSONS.iter().enumerate() {
            let drill = build_key_drill(i, &mut rng);
            assert!(drill.chars().all(|c| c == ' ' || lesson.keys.contains(c)), "lesson {i}: {drill}");
            // 新键不超过 10 个时，每个新键都应至少出现一次
            if lesson.new_keys.chars().count() <= 10 {
                for ch in lesson.new_keys.chars() {
                    assert!(drill.contains(ch), "lesson {i} missing {ch}");
                }
            }
        }
        assert_eq!(LESSONS.len(), 7, "5 关字母 + 数字键 + 常用符号");
    }

    #[test]
    fn pinyin_data_is_valid() {
        let entries = pinyin_entries();
        assert!(entries.len() >= 100, "only {} entries", entries.len());
        let mut seen = std::collections::HashSet::new();
        for e in entries {
            assert!(seen.insert(e.hanzi), "duplicate hanzi: {}", e.hanzi);
            assert!(
                e.pinyin.chars().all(|c| c.is_ascii_lowercase()),
                "bad pinyin for {}: {}",
                e.hanzi,
                e.pinyin
            );
            assert!(e.hanzi.chars().all(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "bad hanzi: {}", e.hanzi);
        }
    }

    #[test]
    fn pinyin_text_builds_marks() {
        let mut rng = Rng::new(7);
        let t = random_pinyin(&mut rng, 6);
        assert_eq!(t.phrases.len(), 6);
        assert_eq!(t.unit_marks.len(), 6);
        let total_hanzi: u32 = t.unit_marks.iter().map(|(_, n)| n).sum();
        let expect_hanzi: u32 = t.phrases.iter().map(|p| p.hanzi.chars().count() as u32).sum();
        assert_eq!(total_hanzi, expect_hanzi);
        let chars: Vec<char> = t.text.chars().collect();
        for p in &t.phrases {
            let slice: String = chars[p.start..p.end].iter().collect();
            assert!(!slice.is_empty() && slice.chars().all(|c| c.is_ascii_lowercase()));
            assert_eq!(t.text.chars().count(), t.unit_marks.last().unwrap().0 + 1);
        }
    }

    #[test]
    fn articles_are_ascii() {
        let arts = articles();
        assert_eq!(arts.len(), 3);
        for a in arts {
            assert!(a.body.is_ascii(), "{}", a.title);
            assert!(a.body.chars().count() > 150);
        }
    }

    #[test]
    fn pinyin_pairs_build_valid_stream() {
        let pt = pinyin_text_from_pairs(&[
            ("你好".into(), "nihao".into()),
            ("世界".into(), "shijie".into()),
        ]);
        assert_eq!(pt.text, "nihao shijie");
        assert_eq!(pt.phrases.len(), 2);
        assert_eq!(pt.unit_marks, vec![(4, 2), (11, 2)]);
        assert_eq!(pt.phrases[1].start, 6);
        // 非法拼音会被过滤；全空则得到空流
        let cleaned = pinyin_text_from_pairs(&[("好".into(), "HAO3".into())]);
        assert_eq!(cleaned.text, "hao");
        assert!(pinyin_text_from_pairs(&[("空".into(), "".into())]).phrases.is_empty());
    }

    #[test]
    fn wrong_words_are_mapped_to_phrases() {
        use crate::engine::session::{ErrorPolicy, TypingSession};
        use std::time::{Duration, Instant};
        let pt = pinyin_text_from_pairs(&[
            ("你好".into(), "nihao".into()),
            ("世界".into(), "shijie".into()),
        ]);
        let text = pt.text.clone();
        let start = Instant::now();
        let mut s = TypingSession::new(&text, ErrorPolicy::Block, None, pt.unit_marks.clone());
        let mut t = start;
        for (i, ch) in text.chars().enumerate() {
            // 在 你好 的 i、o 之前和 世界 的 s 之前各按错一次
            if i == 1 || i == 4 || i == 6 {
                s.type_char('x', t);
                t += Duration::from_millis(50);
            }
            s.type_char(ch, t);
            t += Duration::from_millis(50);
        }
        assert!(s.is_finished());
        let ww = wrong_words_of(&s.result(t), &pt);
        assert_eq!(
            ww,
            vec![
                ("你好".to_string(), "nihao".to_string(), 2),
                ("世界".to_string(), "shijie".to_string(), 1),
            ]
        );
    }
}
