"""Fit and check contest score models against a saved ContestRankTable."""

import argparse
import math
from html.parser import HTMLParser
from pathlib import Path
from statistics import mean


class RankTable(HTMLParser):
    def __init__(self):
        super().__init__()
        self.rows = []
        self.active = False
        self.cell = None

    def handle_starttag(self, tag, attrs):
        if tag == "table":
            self.active = dict(attrs).get("id") == "ContestRankTable"
        elif self.active and tag == "tr":
            self.rows.append([])
        elif self.active and tag in ("th", "td"):
            self.cell = []

    def handle_data(self, data):
        if self.cell is not None:
            self.cell.append(data)

    def handle_endtag(self, tag):
        if tag == "table":
            self.active = False
        elif tag in ("th", "td") and self.cell is not None:
            self.rows[-1].append("".join(self.cell).strip())
            self.cell = None


def samples(path):
    table = RankTable()
    table.feed(path.read_text(encoding="utf-8"))
    if len(table.rows) < 2:
        raise ValueError("缺少 ContestRankTable 表头或数据")
    header, *rows = table.rows
    ltp = [f"ltp-{libc}-{arch}" for libc in ("glibc", "musl") for arch in ("la", "rv")]
    columns = header[6:-1]
    if (len(columns) != 42 or len(set(columns)) != 42 or header[-1] != "rank"
            or sorted(c for c in columns if c.startswith("ltp-")) != ltp):
        raise ValueError("榜单列与 42 项评分格式不符")
    for row in rows:
        if len(row) != len(header):
            raise ValueError("榜单行与表头列数不一致")
        scores = dict(zip(columns, map(float, row[6:-1])))
        total = float(row[-1])
        if not all(math.isfinite(x) and x >= 0 for x in [total, *scores.values()]):
            raise ValueError(f"第 {row[0]} 名分数无效")
        x = tuple(scores.pop(c) for c in ltp)
        contribution = total - math.fsum(scores.values())
        if contribution > 1000.00005 and abs(contribution - sum(x)) <= 0.00005:
            print(f"排除原始分直加记录：#{row[0]}，LTP 差额 {contribution:.4f}")
            continue
        yield x, contribution


def power(x, a=4.1466, p=0.56):
    return min(1000, a * sum(x) ** p)


def fit_power(data):
    # Reproduce the earlier discrete search on the trimmed sample.
    kept = [(x, y) for x, y in data if abs(power(x) - y) <= 50]
    candidates = []
    for i in range(30, 81):
        p = i / 100
        points = [(sum(x) ** p, y) for x, y in kept]
        for z, y in points:
            if z:
                a = y / z
                loss = sum((min(1000, a * t) - v) ** 2 for t, v in points)
                candidates.append((loss, a, p))
    if not candidates:
        raise ValueError("幂函数拟合缺少有效非零样本")
    _, a, p = min(candidates)
    print(f"幂函数重拟合：a={a:.8f}, p={p:.2f}")
    report("幂函数筛选后", kept, lambda x: power(x, a, p))


def log_score(x, pair=1, cap=10000, k=9):
    first = x[0] + x[pair]
    second = sum(x) - first
    return 500 * sum(math.log1p(k * min(s / cap, 1)) for s in (first, second)) / math.log1p(k)


def fit_log(data):
    for pair, name in enumerate(("按 libc", "按架构", "交叉配对"), 1):
        loss, cap, k = min(
            (sum((log_score(x, pair, cap, k) - y) ** 2 for x, y in data), cap, k)
            for cap in range(5000, 15001, 100)
            for k in range(1, 21)
        )
        print(f"{name}：T={cap}, k={k}, RMSE={math.sqrt(loss / len(data)):.8f}")


def report(name, data, model):
    errors = [abs(model(x) - y) for x, y in data]
    print(f"{name} n={len(data)}, RMSE={math.sqrt(mean(e*e for e in errors)):.8f}, "
          f"MAE={mean(errors):.8f}, max={max(errors):.8f}, "
          f"超出四位小数舍入误差={sum(e > 0.00005 for e in errors)}")
    return max(errors)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("html", type=Path)
    args = parser.parse_args()
    try:
        data = list(samples(args.html))
        if not data:
            raise ValueError("没有可用的榜单记录")
        print(f"LTP 全零={sum(sum(x) == 0 for x, _ in data)}, "
              f"差额约 1000={sum(abs(y - 1000) <= 0.00005 for _, y in data)}")
        report("原幂函数", data, power)
        fit_power(data)
        fit_log(data)
        if report("文档对数模型", data, log_score) > 0.00005:
            parser.exit(1, "存在超出舍入误差的样本，请复核模型适用范围。\n")
    except (OSError, ValueError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
