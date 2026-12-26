use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const MAX_RECORDS: usize = 500;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Record {
    pub ts: u64,
    /// "test" 限时测试 | "practice" 练习
    pub kind: String,
    /// 英文测试 / 键位练习 / 英文单词 / 英文文章 / 拼音词语
    pub mode: String,
    /// 具体项，如「60 秒」「第 1 关 · 基准键」「The Ocean」
    pub label: String,
    pub duration_secs: f64,
    /// 英文模式为 WPM（5 字符 = 1 词），拼音模式为 汉字/分
    pub speed: f64,
    pub accuracy: f32,
    pub errors: u32,
    pub chars: u32,
    /// 本组易错键（目标字符, 按错次数），只保留前几项；旧版数据无此字段
    #[serde(default)]
    pub mistakes: Vec<(char, u32)>,
    /// 打字游戏得分；非游戏记录为 0
    #[serde(default)]
    pub score: u32,
    /// 本组打错的词（汉字, 拼音, 错误次数），最多 10 个；旧数据无此字段
    #[serde(default)]
    pub wrong_words: Vec<(String, String, u32)>,
}

impl Record {
    pub fn is_pinyin(&self) -> bool {
        matches!(
            self.mode.as_str(),
            "拼音词语" | "中文文章" | "常见句子" | "常见对话" | "中文测试" | "错词复习"
        )
    }

    pub fn is_test(&self) -> bool {
        self.kind == "test"
    }

    pub fn speed_unit(&self) -> &'static str {
        if self.is_pinyin() { "字/分" } else { "WPM" }
    }
}

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("DAZI_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Library/Application Support/Dazi")
}

pub struct History {
    pub records: Vec<Record>,
    path: PathBuf,
    /// 读取历史文件时发现的问题（如文件损坏已备份），供界面提示
    pub load_warning: Option<String>,
}

impl History {
    pub fn load() -> Self {
        Self::load_from(data_dir().join("history.json"))
    }

    pub fn load_from(path: PathBuf) -> Self {
        let (records, load_warning) = match fs::read_to_string(&path) {
            Ok(s) => match serde_json::from_str::<Vec<Record>>(&s) {
                Ok(records) => (records, None),
                Err(_) => {
                    let backup = path.with_extension(format!("json.corrupt-{}", now_ts()));
                    let msg = if fs::rename(&path, &backup).is_ok() {
                        format!("成绩文件已损坏，原文件备份为 {}，当前从空记录开始", backup.display())
                    } else {
                        "成绩文件已损坏且备份失败，当前从空记录开始".to_string()
                    };
                    (Vec::new(), Some(msg))
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), None),
            Err(e) => (Vec::new(), Some(format!("读取成绩文件失败：{e}"))),
        };
        Self { records, path, load_warning }
    }

    pub fn push(&mut self, rec: Record) {
        self.records.push(rec);
        if self.records.len() > MAX_RECORDS {
            let extra = self.records.len() - MAX_RECORDS;
            self.records.drain(0..extra);
        }
        self.load_warning = None;
        self.save();
    }

    pub fn clear(&mut self) {
        self.records.clear();
        self.save();
    }

    /// 先写临时文件再原子替换，避免写入中途崩溃损坏历史文件
    fn save(&self) {
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.records) {
            let tmp = self.path.with_extension("json.tmp");
            if fs::write(&tmp, &json).is_ok() && fs::rename(&tmp, &self.path).is_ok() {
                return;
            }
            let _ = fs::write(&self.path, &json);
            let _ = fs::remove_file(&tmp);
        }
    }

    /// 导出为带 BOM 的 CSV（Excel 可直接打开），写到历史文件同目录
    pub fn export_csv(&self) -> std::io::Result<PathBuf> {
        let dir = self.path.parent().unwrap_or_else(|| std::path::Path::new("."));
        fs::create_dir_all(dir)?;
        let path = dir.join("成绩记录.csv");
        let mut out = String::from("\u{feff}时间,项目,详情,用时(秒),速度,单位,正确率(%),错误按键,输入字符\n");
        for r in &self.records {
            out.push_str(&format!(
                "{},{},{},{:.1},{:.1},{},{:.0},{},{}\n",
                csv_field(&format_ts(r.ts)),
                csv_field(&r.mode),
                csv_field(&r.label),
                r.duration_secs,
                r.speed,
                csv_field(r.speed_unit()),
                r.accuracy,
                r.errors,
                r.chars,
            ));
        }
        fs::write(&path, out)?;
        Ok(path)
    }

    pub fn best_test_wpm(&self) -> f64 {
        self.records
            .iter()
            .filter(|r| r.is_test() && !r.is_pinyin())
            .map(|r| r.speed)
            .fold(0.0, f64::max)
    }

    pub fn total_chars(&self) -> u32 {
        self.records.iter().map(|r| r.chars).sum()
    }

    /// 打字游戏历史最高分（没有记录则为 0）
    pub fn best_game_score(&self) -> u32 {
        self.records
            .iter()
            .filter(|r| r.mode == "打字游戏")
            .map(|r| r.score)
            .max()
            .unwrap_or(0)
    }

    /// 汇总英文 / 中文（拼音）易错键次数，次数降序、同次数按字符升序
    pub fn mistake_totals(&self, pinyin: bool) -> Vec<(char, u32)> {
        let mut map: BTreeMap<char, u32> = BTreeMap::new();
        for r in self.records.iter().filter(|r| r.is_pinyin() == pinyin) {
            for (c, n) in &r.mistakes {
                *map.entry(*c).or_insert(0) += *n;
            }
        }
        let mut v: Vec<(char, u32)> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v
    }

    /// 汇总历史上打错的词：按累计错误次数降序（同汉字合并），取前 limit 个
    pub fn review_words(&self, limit: usize) -> Vec<(String, String, u32)> {
        let mut map: BTreeMap<String, (String, u32)> = BTreeMap::new();
        for r in &self.records {
            for (hanzi, pinyin, n) in &r.wrong_words {
                let e = map.entry(hanzi.clone()).or_insert((pinyin.clone(), 0));
                e.1 += *n;
            }
        }
        let mut v: Vec<(String, String, u32)> = map.into_iter().map(|(h, (p, n))| (h, p, n)).collect();
        v.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
        v.truncate(limit);
        v
    }

    /// 键位练习某关卡的星级：0=未完成，1=完成过，2=最佳正确率 ≥95%，3=最佳正确率 100%
    pub fn lesson_stars(&self, label: &str) -> u8 {
        let mut best: Option<f32> = None;
        for r in self.records.iter().filter(|r| r.mode == "键位练习" && r.label == label) {
            best = Some(best.map_or(r.accuracy, |b: f32| b.max(r.accuracy)));
        }
        match best {
            None => 0,
            Some(a) if a >= 99.9 => 3,
            Some(a) if a >= 95.0 => 2,
            Some(_) => 1,
        }
    }
}

fn csv_field(s: &str) -> String {
    if s.chars().any(|c| matches!(c, ',' | '"' | '\n' | '\r')) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 按北京时间（UTC+8）格式化时间戳
pub fn format_ts(ts: u64) -> String {
    let secs = ts + 8 * 3600;
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, rem / 3600, (rem % 3600) / 60)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(ts: u64) -> Record {
        Record {
            ts,
            kind: "test".into(),
            mode: "英文测试".into(),
            label: "60 秒".into(),
            duration_secs: 60.0,
            speed: 42.5,
            accuracy: 96.0,
            errors: 3,
            chars: 250,
            mistakes: vec![],
            score: 0,
            wrong_words: vec![],
        }
    }

    #[test]
    fn format_ts_matches_beijing_time() {
        // 2026-12-20 00:00:00 UTC = 2026-12-20 08:00 北京时间
        let ts = 1797724800;
        assert_eq!(format_ts(ts), "2026-12-20 08:00");
        assert_eq!(format_ts(1797724800 - 8 * 3600), "2026-12-20 00:00");
    }

    #[test]
    fn history_roundtrip_and_trim() {
        let path = std::env::temp_dir().join(format!("dazi_test_{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        let mut h = History::load_from(path.clone());
        for i in 0..(MAX_RECORDS + 5) {
            h.push(sample(i as u64));
        }
        let loaded = History::load_from(path.clone());
        assert_eq!(loaded.records.len(), MAX_RECORDS);
        assert_eq!(loaded.records[0].ts, 5);
        assert_eq!(loaded.records.last().unwrap(), &sample((MAX_RECORDS + 4) as u64));
        assert_eq!(loaded.best_test_wpm(), 42.5);
        assert!(loaded.load_warning.is_none());
        assert!(!path.with_extension("json.tmp").exists(), "临时文件应已被替换");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupted_history_is_backed_up_not_lost() {
        let dir = std::env::temp_dir().join(format!("dazi_corrupt_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history.json");
        fs::write(&path, "{ not valid json").unwrap();
        let h = History::load_from(path.clone());
        assert!(h.records.is_empty());
        assert!(h.load_warning.is_some());
        assert!(!path.exists(), "损坏原文件应被移走备份");
        let backup = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .find(|e| e.file_name().to_string_lossy().contains(".json.corrupt-"))
            .expect("应生成 .json.corrupt-* 备份");
        assert_eq!(fs::read_to_string(backup.path()).unwrap(), "{ not valid json");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_csv_contains_records() {
        let dir = std::env::temp_dir().join(format!("dazi_csv_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history.json");
        let mut h = History::load_from(path.clone());
        let mut rec = sample(0);
        rec.mode = "中文测试".into();
        rec.label = "3 分钟".into();
        rec.speed = 128.4;
        rec.accuracy = 97.5;
        h.push(rec);
        let csv = h.export_csv().unwrap();
        assert_eq!(csv, dir.join("成绩记录.csv"));
        let content = fs::read_to_string(&csv).unwrap();
        assert!(content.starts_with('\u{feff}'));
        assert!(content.contains("时间,项目,详情"));
        assert!(content.contains("中文测试,3 分钟,60.0,128.4,字/分,98,3,250"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_record_without_mistakes_still_parses() {
        let json = r#"[{"ts":1,"kind":"practice","mode":"拼音词语","label":"随机词语",
            "duration_secs":30.0,"speed":80.0,"accuracy":99.0,"errors":1,"chars":50}]"#;
        let recs: Vec<Record> = serde_json::from_str(json).expect("旧版记录应可反序列化");
        assert_eq!(recs.len(), 1);
        assert!(recs[0].mistakes.is_empty());
        assert!(recs[0].is_pinyin());
    }

    #[test]
    fn mistake_totals_aggregate_and_split_by_language() {
        let dir = std::env::temp_dir().join(format!("dazi_mis_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut h = History::load_from(dir.join("history.json"));
        let mut en = sample(0);
        en.mistakes = vec![('e', 2), ('r', 1)];
        h.push(en);
        let mut zh = sample(1);
        zh.mode = "中文测试".into();
        zh.mistakes = vec![('n', 3), ('g', 1)];
        h.push(zh);
        let mut zh2 = sample(2);
        zh2.mode = "中文文章".into();
        zh2.mistakes = vec![('n', 2), ('e', 1)];
        h.push(zh2);
        assert_eq!(h.mistake_totals(false), vec![('e', 2), ('r', 1)]);
        assert_eq!(h.mistake_totals(true), vec![('n', 5), ('e', 1), ('g', 1)]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn best_game_score_tracks_game_records_only() {
        let dir = std::env::temp_dir().join(format!("dazi_game_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut h = History::load_from(dir.join("history.json"));
        assert_eq!(h.best_game_score(), 0);
        let mut g1 = sample(1);
        g1.mode = "打字游戏".into();
        g1.score = 120;
        let mut g2 = sample(2);
        g2.mode = "打字游戏".into();
        g2.score = 320;
        h.push(g1);
        h.push(g2);
        h.push(sample(3));
        assert_eq!(h.best_game_score(), 320);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn review_words_aggregate_and_rank() {
        let dir = std::env::temp_dir().join(format!("dazi_ww_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut h = History::load_from(dir.join("history.json"));
        let mut r1 = sample(1);
        r1.mode = "中文文章".into();
        r1.wrong_words = vec![
            ("取款".into(), "qukuan".into(), 2),
            ("转账".into(), "zhuanzhang".into(), 1),
        ];
        let mut r2 = sample(2);
        r2.mode = "中文测试".into();
        r2.wrong_words = vec![("取款".into(), "qukuan".into(), 1), ("凭证".into(), "pingzheng".into(), 3)];
        h.push(r1);
        h.push(r2);
        let top = h.review_words(10);
        assert_eq!(
            top,
            vec![
                ("凭证".to_string(), "pingzheng".to_string(), 3),
                ("取款".to_string(), "qukuan".to_string(), 3),
                ("转账".to_string(), "zhuanzhang".to_string(), 1),
            ]
        );
        assert_eq!(h.review_words(1).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lesson_stars_follow_best_accuracy() {
        let dir = std::env::temp_dir().join(format!("dazi_star_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut h = History::load_from(dir.join("history.json"));
        let label = "第 1 关 · 基准键";
        assert_eq!(h.lesson_stars(label), 0);
        let mut r = sample(1);
        r.mode = "键位练习".into();
        r.label = label.into();
        r.accuracy = 90.0;
        h.push(r.clone());
        assert_eq!(h.lesson_stars(label), 1);
        r.ts = 2;
        r.accuracy = 96.0;
        h.push(r.clone());
        assert_eq!(h.lesson_stars(label), 2);
        r.ts = 3;
        r.accuracy = 100.0;
        h.push(r);
        assert_eq!(h.lesson_stars(label), 3);
        assert_eq!(h.lesson_stars("第 2 关 · 食指中指"), 0);
        let _ = fs::remove_dir_all(&dir);
    }
}
