use std::sync::OnceLock;

use super::{PinyinPhrase, PinyinText};
use crate::engine::rng::Rng;

pub const SENTENCE_ROUND: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ZhKind {
    Article,
    Sentence,
    Dialogue,
}

impl ZhKind {
    pub const ALL: [ZhKind; 3] = [ZhKind::Article, ZhKind::Sentence, ZhKind::Dialogue];

    pub fn label(self) -> &'static str {
        match self {
            ZhKind::Article => "中文文章",
            ZhKind::Sentence => "常见句子",
            ZhKind::Dialogue => "常见对话",
        }
    }

    pub fn measure_word(self) -> &'static str {
        match self {
            ZhKind::Article => "篇",
            ZhKind::Sentence => "句",
            ZhKind::Dialogue => "段",
        }
    }

    fn from_api(s: &str) -> Option<Self> {
        match s {
            "article" => Some(Self::Article),
            "sentence" => Some(Self::Sentence),
            "dialogue" => Some(Self::Dialogue),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ZhItem {
    pub kind: ZhKind,
    pub category: String,
    pub title: String,
    /// 纯汉字文本（去标点），用于列表展示与字数统计
    pub hanzi: String,
    /// 可直接录入的拼音流（词|拼音 序列 + 单元标记）
    pub pt: PinyinText,
    pub hanzi_count: u32,
}

fn parse() -> Vec<ZhItem> {
    let mut out = Vec::new();
    for line in include_str!("../../content/gen/zh_library.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(4, '\t');
        let (Some(kind), Some(cat), Some(title), Some(words)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Some(kind) = ZhKind::from_api(kind) else { continue };

        let mut text = String::new();
        let mut phrases = Vec::new();
        let mut unit_marks = Vec::new();
        let mut hanzi = String::new();
        let mut idx = 0usize;
        let mut first = true;
        for tok in words.split_whitespace() {
            let Some((han, py)) = tok.split_once('|') else { continue };
            if han.is_empty() || py.is_empty() {
                continue;
            }
            if !first {
                text.push(' ');
                idx += 1;
            }
            first = false;
            let start = idx;
            let end = start + py.chars().count();
            idx = end;
            text.push_str(py);
            phrases.push(PinyinPhrase { hanzi: han.to_string(), start, end });
            unit_marks.push((end - 1, han.chars().count() as u32));
            hanzi.push_str(han);
        }
        if phrases.is_empty() {
            continue;
        }
        let hanzi_count = hanzi.chars().count() as u32;
        out.push(ZhItem {
            kind,
            category: cat.to_string(),
            title: title.to_string(),
            hanzi,
            pt: PinyinText { text, phrases, unit_marks },
            hanzi_count,
        });
    }
    out
}

pub fn items() -> &'static [ZhItem] {
    static ITEMS: OnceLock<Vec<ZhItem>> = OnceLock::new();
    ITEMS.get_or_init(parse)
}

pub fn count_of(kind: ZhKind) -> usize {
    items().iter().filter(|it| it.kind == kind).count()
}

/// 第 n 个该类条目（越界取最后一个）
pub fn nth_of(kind: ZhKind, n: usize) -> &'static ZhItem {
    let list: Vec<&'static ZhItem> = items().iter().filter(|it| it.kind == kind).collect();
    list[n.min(list.len().saturating_sub(1))]
}

pub fn categories(kind: ZhKind) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for it in items().iter().filter(|it| it.kind == kind) {
        if !out.contains(&it.category.as_str()) {
            out.push(it.category.as_str());
        }
    }
    out
}

pub fn concat_stream(list: &[&ZhItem]) -> PinyinText {
    let mut text = String::new();
    let mut phrases = Vec::new();
    let mut unit_marks = Vec::new();
    let mut offset = 0usize;
    for (i, it) in list.iter().enumerate() {
        if i > 0 {
            text.push(' ');
            offset += 1;
        }
        text.push_str(&it.pt.text);
        for p in &it.pt.phrases {
            phrases.push(PinyinPhrase {
                hanzi: p.hanzi.clone(),
                start: offset + p.start,
                end: offset + p.end,
            });
        }
        for (end_idx, units) in &it.pt.unit_marks {
            unit_marks.push((offset + end_idx, *units));
        }
        offset += it.pt.text.chars().count();
    }
    PinyinText { text, phrases, unit_marks }
}

fn empty_pt() -> PinyinText {
    PinyinText { text: String::new(), phrases: Vec::new(), unit_marks: Vec::new() }
}

/// 中文限时测试需要的汉字总量：按 240 字/分上界预留余量
pub fn timed_test_hanzi(secs: u32) -> u32 {
    secs.saturating_mul(4) + 100
}

/// 随机抽取若干条中文语料拼接成连续拼音流，汉字总量不少于 need_hanzi
pub fn random_stream(rng: &mut Rng, need_hanzi: u32) -> PinyinText {
    let all = items();
    let mut idxs: Vec<usize> = (0..all.len()).collect();
    for i in 0..idxs.len() {
        let j = i + rng.below(idxs.len() - i);
        idxs.swap(i, j);
    }
    let mut picked: Vec<&ZhItem> = Vec::new();
    let mut total = 0u32;
    for &i in &idxs {
        if total >= need_hanzi {
            break;
        }
        picked.push(&all[i]);
        total += all[i].hanzi_count;
    }
    concat_stream(&picked)
}

/// 从第 start 句起顺序取 count 句（越界循环）
pub fn sentence_round_from(start_global: usize, count: usize) -> PinyinText {
    let sents: Vec<&'static ZhItem> = items().iter().filter(|it| it.kind == ZhKind::Sentence).collect();
    if sents.is_empty() {
        return empty_pt();
    }
    let start = start_global % sents.len();
    let n = count.min(sents.len());
    let picked: Vec<&ZhItem> = (0..n).map(|k| sents[(start + k) % sents.len()]).collect();
    concat_stream(&picked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_counts() {
        assert_eq!(count_of(ZhKind::Article), 100);
        assert!(count_of(ZhKind::Sentence) >= 120, "sentences: {}", count_of(ZhKind::Sentence));
        assert!(count_of(ZhKind::Dialogue) >= 20, "dialogues: {}", count_of(ZhKind::Dialogue));
        assert!(categories(ZhKind::Article).len() >= 7);
        assert!(categories(ZhKind::Sentence).len() >= 5);
        assert!(categories(ZhKind::Dialogue).len() >= 4);
    }

    #[test]
    fn every_phrase_is_well_formed() {
        for it in items() {
            assert!(!it.title.is_empty(), "empty title in {:?}", it.kind);
            let chars: Vec<char> = it.pt.text.chars().collect();
            assert_eq!(it.pt.phrases.len(), it.pt.unit_marks.len());
            let mut expect_start = 0usize;
            let mut hanzi_total = 0u32;
            for (pi, p) in it.pt.phrases.iter().enumerate() {
                assert_eq!(p.start, expect_start, "{} {:?}", it.title, p.hanzi);
                assert!(p.end > p.start, "empty pinyin in {} {:?}", it.title, p.hanzi);
                let py: String = chars[p.start..p.end].iter().collect();
                assert!(
                    py.chars().all(|c| c.is_ascii_lowercase()),
                    "bad pinyin {} in {} ({})",
                    py,
                    it.title,
                    p.hanzi
                );
                assert!(
                    p.hanzi.chars().all(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)),
                    "bad hanzi {:?} in {}",
                    p.hanzi,
                    it.title
                );
                let (mark_idx, units) = it.pt.unit_marks[pi];
                assert_eq!(mark_idx, p.end - 1);
                assert_eq!(units, p.hanzi.chars().count() as u32);
                hanzi_total += units;
                expect_start = p.end;
                if pi + 1 < it.pt.phrases.len() {
                    assert_eq!(chars[p.end], ' ', "missing space after {:?} in {}", p.hanzi, it.title);
                    expect_start += 1;
                }
            }
            assert_eq!(expect_start, chars.len());
            assert_eq!(hanzi_total, it.hanzi.chars().count() as u32, "{}", it.title);
            assert_eq!(it.hanzi_count, hanzi_total);
        }
    }

    #[test]
    fn polyphones_are_read_correctly() {
        let all: String = items()
            .iter()
            .map(|it| {
                it.pt
                    .phrases
                    .iter()
                    .map(|p| format!("{}|{}", p.hanzi, &it.pt.text[p.start..p.end]))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join(" ");
        for good in [
            "支行|zhihang",
            "还款|huankuan",
            "快乐|kuaile",
            "音乐|yinyue",
            "重新|chongxin",
            "较长|jiaochang",
            "银行|yinhang",
            "行业|hangye",
            "觉得|juede",
            "出差|chuchai",
        ] {
            assert!(all.contains(good), "missing expected reading: {good}");
        }
        for bad in ["支行|zhixing", "还款|haikuan", "较长|jiaozhang", "长|zhang "] {
            assert!(!all.contains(bad), "wrong reading present: {bad}");
        }
    }

    #[test]
    fn sentence_round_concatenates_cleanly() {
        let pt = sentence_round_from(0, SENTENCE_ROUND);
        let sents: Vec<&ZhItem> = items().iter().filter(|it| it.kind == ZhKind::Sentence).collect();
        let expect_words: usize = (0..SENTENCE_ROUND).map(|k| sents[k].pt.phrases.len()).sum();
        let expect_hanzi: u32 = (0..SENTENCE_ROUND).map(|k| sents[k].hanzi_count).sum();
        assert_eq!(pt.phrases.len(), expect_words);
        assert_eq!(pt.unit_marks.iter().map(|(_, n)| *n).sum::<u32>(), expect_hanzi);
        // 连续校验
        let chars: Vec<char> = pt.text.chars().collect();
        let mut expect_start = 0usize;
        for p in &pt.phrases {
            assert_eq!(p.start, expect_start);
            expect_start = p.end;
            if expect_start < chars.len() {
                assert_eq!(chars[expect_start], ' ');
                expect_start += 1;
            }
        }
        assert_eq!(expect_start, chars.len());
        // 循环取句不越界
        let wrapped = sentence_round_from(sents.len() - 2, 5);
        let expect5: usize = [sents.len() - 2, sents.len() - 1, 0, 1, 2]
            .iter()
            .map(|&i| sents[i].pt.phrases.len())
            .sum();
        assert_eq!(wrapped.phrases.len(), expect5);
    }

    #[test]
    fn random_stream_reaches_requested_hanzi() {
        let mut rng = Rng::new(9);
        for secs in [180u32, 300, 600] {
            let need = timed_test_hanzi(secs);
            let pt = random_stream(&mut rng, need);
            let total: u32 = pt.unit_marks.iter().map(|(_, n)| *n).sum();
            assert!(total >= need, "secs={secs} total={total} need={need}");
            let chars: Vec<char> = pt.text.chars().collect();
            assert_eq!(pt.phrases.len(), pt.unit_marks.len());
            let mut expect_start = 0usize;
            for p in &pt.phrases {
                assert_eq!(p.start, expect_start);
                let py: String = chars[p.start..p.end].iter().collect();
                assert!(py.chars().all(|c| c.is_ascii_lowercase()));
                expect_start = p.end;
                if expect_start < chars.len() {
                    assert_eq!(chars[expect_start], ' ');
                    expect_start += 1;
                }
            }
            assert_eq!(expect_start, chars.len());
        }
    }
}
