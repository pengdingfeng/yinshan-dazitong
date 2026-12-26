#!/usr/bin/env python3
"""把 content/zh/*.src.txt 中文语料生成带拼音的 content/gen/zh_library.tsv。

依赖：pip install pypinyin jieba
用法：python3 scripts/gen_zh_library.py
源格式（每行一条，字段用 || 分隔，中文标点可保留，生成时自动去除）：
  articles_*.src.txt : 标题||分类||正文
  sentences.src.txt  : 分类||句子
  dialogues.src.txt  : 标题||分类||对话
输出格式（TSV）：
  kind<TAB>分类<TAB>标题<TAB>词|拼音 词|拼音 ...
  kind: article / sentence / dialogue；拼音小写、ü 记作 v
"""
import pathlib
import re
import sys

try:
    import jieba
except ImportError:  # 未 pip 安装时回退到本地工具缓存
    _fallback = pathlib.Path.home() / ".cache" / "dazi-tools" / "jieba-0.42.1"
    if _fallback.exists():
        sys.path.insert(0, str(_fallback))
    import jieba
from pypinyin import Style, load_phrases_dict, pinyin

# 金融/多音字修正（pypinyin 默认词典缺这些词或读错）
load_phrases_dict({
    "支行": [["zhī"], ["háng"]],
    "分行": [["fēn"], ["háng"]],
    "总行": [["zǒng"], ["háng"]],
    "跨行": [["kuà"], ["háng"]],
    "行内": [["háng"], ["nèi"]],
    "营业网点": [["yíng"], ["yè"], ["wǎng"], ["diǎn"]],
    "还款": [["huán"], ["kuǎn"]],
    "还款日": [["huán"], ["kuǎn"], ["rì"]],
    "还款期": [["huán"], ["kuǎn"], ["qī"]],
    "还款额": [["huán"], ["kuǎn"], ["é"]],
    "还款方式": [["huán"], ["kuǎn"], ["fāng"], ["shì"]],
    "较长": [["jiào"], ["cháng"]],
    "越长": [["yuè"], ["cháng"]],
    "长吟": [["cháng"], ["yín"]],
    "分内": [["fèn"], ["nèi"]],
    "长": [["cháng"]],
})

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "content" / "zh"
OUT = ROOT / "content" / "gen" / "zh_library.tsv"

ARTICLE_FILES = [
    "articles_bank.src.txt",
    "articles_finance.src.txt",
    "articles_rules.src.txt",
    "articles_docs.src.txt",
    "articles_lit.src.txt",
    "articles_life.src.txt",
    "articles_macro.src.txt",
]

# 金融/办公高频词，避免被分词切碎
EXTRA_WORDS = [
    "借记卡", "贷记卡", "信用卡", "手机银行", "网上银行", "理财产品", "存款保险", "反洗钱",
    "数字人民币", "大堂经理", "客户经理", "理财经理", "风险测评", "等额本息", "等额本金",
    "免息期", "征信报告", "对公账户", "对账单", "电子回单", "收款人", "验证码", "个人信息",
    "消费者权益", "可疑交易", "大额交易", "客户身份识别", "网点", "柜员", "回单", "凭证",
    "储蓄卡", "网上支付", "三方存管", "收入证明", "首付", "放款", "还款日", "账单日",
    "公积金", "理财规划", "便民服务", "适老化", "养老金融", "普惠金融", "绿色金融",
    "小微企业", "营业网点", "自助设备", "叫号机", "密码重置", "临时挂失", "短信提醒",
    "人脸识别", "身份证", "营业大厅", "金融消费者", "个人信息保护法", "网络安全法",
    "商业银行法", "监督管理", "防范意识", "风险提示", "服务质效", "晨会", "例会", "周报",
    "工作总结", "培训方案", "感谢信", "倡议书", "通知如下", "请批示", "妥否", "百草园",
    "三味书屋", "荷塘月色", "济南", "北平", "青岛", "杭州", "伦敦", "江南", "闰儿",
]

for w in EXTRA_WORDS:
    jieba.add_word(w)

DIGITS = str.maketrans("0123456789", "零一二三四五六七八九")


def is_han(ch: str) -> bool:
    return "\u4e00" <= ch <= "\u9fff"


def clean_text(text: str) -> str:
    return text.strip().translate(DIGITS)


def char_pinyin(clause: str):
    """对一段纯汉字取拼音，返回 [(汉字, 拼音)]。"""
    reps = pinyin(clause, style=Style.NORMAL)
    out = []
    for ch, rep in zip(clause, reps):
        py = (rep[0] if rep else "").replace("ü", "v").lower()
        py = re.sub(r"[^a-z]", "", py)
        if not py:
            raise ValueError(f"空拼音: {ch} in {clause[:20]}")
        out.append((ch, py))
    return out


def clauses(text: str):
    """按标点/空白切成纯汉字短语，避免分词跨句合并。"""
    return [c for c in re.split(r"[^\u4e00-\u9fff]+", text) if c]


def tokenize_text(text: str):
    tokens = []
    for clause in clauses(text):
        tokens.extend(segment(char_pinyin(clause)))
    return tokens


def segment(pairs):
    """用 jieba 分词，把 (汉字, 拼音) 序列聚成 词|拼音 列表。"""
    text = "".join(ch for ch, _ in pairs)
    if not text:
        return []
    words = [w for w in jieba.lcut(text) if w]
    result = []
    idx = 0
    for w in words:
        han_chars = [c for c in w if is_han(c)]
        if not han_chars:
            continue
        take = len(han_chars)
        chunk = pairs[idx:idx + take]
        if len(chunk) != take:
            raise ValueError(f"分词对齐失败: {w} in {text[:20]}")
        han = "".join(c for c, _ in chunk)
        py = "".join(p for _, p in chunk)
        result.append(f"{han}|{py}")
        idx += take
    if idx != len(pairs):
        raise ValueError(f"分词未覆盖全部汉字: {idx}/{len(pairs)} in {text[:20]}")
    return result


def read_lines(name):
    path = SRC / name
    return [l for l in path.read_text(encoding="utf-8").splitlines() if l.strip()]


def main():
    rows = []  # (kind, category, title, tokens)
    errors = []

    for fname in ARTICLE_FILES:
        for line in read_lines(fname):
            parts = line.split("||")
            if len(parts) != 3:
                errors.append(f"{fname}: 字段数错误 {line[:30]}")
                continue
            title, cat, body = (p.strip() for p in parts)
            try:
                tokens = tokenize_text(clean_text(body))
            except Exception as e:  # noqa: BLE001
                errors.append(f"{fname} [{title}]: {e}")
                continue
            rows.append(("article", cat, title, tokens))

    for line in read_lines("sentences.src.txt"):
        parts = line.split("||")
        if len(parts) != 2:
            errors.append(f"sentences: 字段数错误 {line[:30]}")
            continue
        cat, sent = (p.strip() for p in parts)
        try:
            tokens = tokenize_text(clean_text(sent))
        except Exception as e:  # noqa: BLE001
            errors.append(f"sentences [{sent[:10]}]: {e}")
            continue
        title = "".join(t.split("|")[0] for t in tokens)
        rows.append(("sentence", cat, title, tokens))

    for line in read_lines("dialogues.src.txt"):
        parts = line.split("||")
        if len(parts) != 3:
            errors.append(f"dialogues: 字段数错误 {line[:30]}")
            continue
        title, cat, body = (p.strip() for p in parts)
        try:
            tokens = tokenize_text(clean_text(body))
        except Exception as e:  # noqa: BLE001
            errors.append(f"dialogues [{title}]: {e}")
            continue
        rows.append(("dialogue", cat, title, tokens))

    if errors:
        print("发现错误：", file=sys.stderr)
        for e in errors:
            print(" -", e, file=sys.stderr)
        sys.exit(1)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8") as f:
        f.write("# kind\tcategory\ttitle\twords(词|拼音 以空格分隔)\n")
        for kind, cat, title, tokens in rows:
            f.write(f"{kind}\t{cat}\t{title}\t{' '.join(tokens)}\n")

    # 统计
    from collections import Counter

    kinds = Counter(r[0] for r in rows)
    cats = Counter((r[0], r[1]) for r in rows)
    hanzi = sum(len("".join(t.split("|")[0] for t in r[3])) for r in rows)
    print(f"已写入 {OUT.relative_to(ROOT)}: {len(rows)} 条, 共 {hanzi} 汉字")
    for (k, c), n in cats.items():
        print(f"  {k:8s} {c}: {n}")
    art_lens = sorted(len("".join(t.split("|")[0] for t in r[3])) for r in rows if r[0] == "article")
    print(f"文章字数: min={art_lens[0]} max={art_lens[-1]} avg={sum(art_lens)//len(art_lens)}")


if __name__ == "__main__":
    main()
