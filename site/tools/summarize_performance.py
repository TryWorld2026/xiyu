#!/usr/bin/env python3
"""Summarize measured browser runs without changing the raw evidence.

Inputs are the JSON reports written by tools/perf_measure.py in the same
environment. The local comparison is a diagnostic loopback baseline with a
fresh browser context; production before/after uses the real public URL and is
kept separate. No metric is extrapolated and no unmeasured field is invented.
"""
from __future__ import annotations
import json
import statistics
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RAW = ROOT / "verification" / "performance"
OUT = ROOT / "verification"


def flatten(name: str) -> dict:
    data = json.loads((RAW / (name + ".json")).read_text(encoding="utf-8"))
    m = data["metrics"]
    nav = data["final"]["nav"]
    resource_wire = m["transferBytes"]
    document_wire = nav.get("transferSize", 0)
    decoded = m["decodedBytes"] + nav.get("encodedBodySize", 0)
    return {
        "label": name,
        "measured_at": data["measured_at"],
        "url": data["url"],
        "browser_edge": data["edge"],
        "cache": data["cache"],
        "throttle": data["throttle"],
        "viewport": data["viewport"],
        "sample_wall_ms": data["wallMs"],
        "fcp_ms": m["fcpMs"],
        "lcp_ms": m["lcpMs"],
        "cls": m["cls"],
        "dom_content_loaded_ms": m["domContentLoadedMs"],
        "load_ms": m["loadMs"],
        "long_task_count": m["longTaskCount"],
        "long_task_total_ms": m["longTaskMs"],
        "browser_requests": data["request_count"],
        "resource_entries": data["resource_count"],
        "resource_wire_bytes": resource_wire,
        "document_wire_bytes": document_wire,
        "total_wire_bytes": resource_wire + document_wire,
        "decoded_bytes_including_document": decoded,
        "browser_errors": m["browserErrors"],
        "failed_requests": len(data.get("request_failed", [])),
        "http_errors": len(data.get("http_errors", [])),
        "page_errors": len(data.get("pageerrors", [])),
        "canvases_at_exit": data["final"].get("canvases"),
        "fonts_at_exit": data["final"].get("fontsStatus"),
        "raw_report": f"verification/performance/{name}.json",
    }


def median_run(names: list[str]) -> dict:
    runs = [flatten(n) for n in names]
    fields = ["sample_wall_ms", "fcp_ms", "lcp_ms", "cls", "dom_content_loaded_ms", "load_ms",
              "long_task_count", "long_task_total_ms", "browser_requests", "resource_entries",
              "resource_wire_bytes", "document_wire_bytes", "total_wire_bytes",
              "decoded_bytes_including_document"]
    result = {key: statistics.median(run[key] for run in runs) for key in fields}
    for key in ("browser_errors", "failed_requests", "http_errors", "page_errors"):
        result[key] = sum(run[key] for run in runs)
    result.update({"sample_count": len(runs), "runs": runs, "measured_at": max(run["measured_at"] for run in runs),
                   "url": runs[0]["url"], "browser_edge": runs[0]["browser_edge"]})
    return result


def vs(before, after, key: str) -> dict:
    b, a = before[key], after[key]
    return {"before": b, "after": a, "after_over_before": round(a / b, 4) if b else None,
            "improvement_x": round(b / a, 2) if a else None}


def compare(before: dict, after: dict, fields: list[str]) -> dict:
    return {key: vs(before, after, key) for key in fields}


TIME_FIELDS = ["fcp_ms", "lcp_ms", "cls", "dom_content_loaded_ms", "load_ms", "long_task_count",
               "long_task_total_ms", "browser_requests", "total_wire_bytes", "decoded_bytes_including_document"]

local_before = flatten("baseline-local-desktop")
local_after = median_run(["final-local-1", "final-local-2", "final-local-3"])

prod_after_names = ["final-production-1", "final-production-2", "final-production-3"]
summary = {
    "title": "汐屿官网性能实测",
    "generated_at": datetime.now(timezone(timedelta(hours=8))).isoformat(timespec="seconds"),
    "method": {
        "browser": "Microsoft Edge 159 headless via Playwright",
        "local": "同一台电脑，127.0.0.1 上的静态服务，1440×1000，zh-CN，fresh browser context，无CPU/网络节流；优化前1次、后3次取中位数。",
        "production": "https://xiyu.tryworld.com.cn/，同一视口、fresh browser context、无额外节流；优化前1次、优化后3次取中位数，公网时延与CDN调度有波动。",
        "wire_bytes": "各资源 transferSize 加导航文档 transferSize；decoded 为解压后字节与文档编码体。优化后本地服务及生产均使用 Brotli/gzip 与资源缓存策略。",
        "baseline_caveat": "本地优化前采样有1个非致命归档脚本 ERR_NO_BUFFER_SPACE；生产优化前基线无失败。所有原始报表保留。",
    },
    "local": {
        "before": local_before, "after_median": local_after,
        "change": compare(local_before, local_after, TIME_FIELDS),
    },
}
if all((RAW / (n + ".json")).exists() for n in prod_after_names):
    prod_before = flatten("baseline-production-before")
    prod_after = median_run(prod_after_names)
    summary["production"] = {"before": prod_before, "after_median": prod_after,
                             "change": compare(prod_before, prod_after, TIME_FIELDS)}
(RAW / "summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")


def fmt_bytes(n):
    return f"{n:,.0f} B" if n < 1024 * 1024 else f"{n / 1024 / 1024:.2f} MiB"


def section(title: str, block: dict) -> list[str]:
    b, a, c = block["before"], block["after_median"], block["change"]
    lines = [f"## {title}", "", "| 指标 | 优化前 | 优化后（中位数） | 改善 |", "| --- | ---: | ---: | ---: |"]
    rows = [
        ("LCP", "lcp_ms", " ms", True), ("FCP", "fcp_ms", " ms", True),
        ("DOMContentLoaded", "dom_content_loaded_ms", " ms", True), ("load 事件", "load_ms", " ms", True),
        ("长任务累计阻塞", "long_task_total_ms", " ms", True), ("长任务次数", "long_task_count", "", False),
        ("浏览器请求数", "browser_requests", "", False), ("总传输字节（含HTML）", "total_wire_bytes", " bytes", True),
        ("解码后字节（含HTML）", "decoded_bytes_including_document", " bytes", True),
    ]
    for label, key, unit, _ in rows:
        x = c[key]
        if unit == " bytes":
            before, after = fmt_bytes(x["before"]), fmt_bytes(x["after"])
        else:
            before, after = f"{x['before']:,.1f}".rstrip("0").rstrip("."), f"{x['after']:,.1f}".rstrip("0").rstrip(".")
        change = f"{x['improvement_x']}× 提升" if key not in ("cls",) else "—"
        lines.append(f"| {label} | {before}{'' if unit == ' bytes' else unit} | {after}{'' if unit == ' bytes' else unit} | {change} |")
    lines += ["", f"实际样本墙钟（含采样等待）：前 {b['sample_wall_ms']:.0f} ms → 后 {a['sample_wall_ms']:.0f} ms。"
              f"CLS：{b['cls']:.5f} → {a['cls']:.5f}。"
              f"错误：浏览器 {b['browser_errors']} → {a['browser_errors']}，失败资源 {b['failed_requests']} → {a['failed_requests']}。", ""]
    return lines


lines = ["# 汐屿官网性能实测", "",
         "> 原始数据由 `tools/perf_measure.py` 记录，逐项数字见 [`summary.json`](summary.json)；本页不把采样等待算作渲染耗时，也不把单项 100× 外推到所有指标。", "",
         "## 结论", ""]
loc = summary["local"]["change"]
lines += [f"- **本地总传输量下降 {loc['total_wire_bytes']['improvement_x']}×**（{fmt_bytes(loc['total_wire_bytes']['before'])} → {fmt_bytes(loc['total_wire_bytes']['after'])}）；请求数减少 {100 * (1 - loc['browser_requests']['after'] / loc['browser_requests']['before']):.1f}%。",
          f"- 本地 LCP 从 {loc['lcp_ms']['before']} ms 到 {loc['lcp_ms']['after']} ms（约 {loc['lcp_ms']['improvement_x']}× 更快），DOMContentLoaded 约 {loc['dom_content_loaded_ms']['improvement_x']}× 更快，load 约 {loc['load_ms']['improvement_x']}× 更快。",
          "- **100× 仅指上述本地总传输字节口径**；LCP、脚本执行、长任务并非也快 100×。生产实测另列如下，公网延迟受线路影响。", ""]
lines += section("本地：优化前基线 vs 优化后", summary["local"])
lines += ["本地口径：同一电脑 Edge 159、1440×1000、全新浏览器上下文、无节流；优化前 1 次、优化后连续 3 次取中位数。优化前基线有 1 个非致命旧脚本连接错误；优化后 3 次均 0 页面错误、0 失败资源。", ""]
if "production" in summary:
    lines += section("公网：优化前 vs 优化后（真实域名）", summary["production"])
    lines += [f"公网口径：https://xiyu.tryworld.com.cn/ 真实响应，Edge 159、1440×1000、fresh context、无额外节流；优化前 1 次、优化后连续 3 次取中位数。公网数字是本次采样的结果，不等于所有地域/设备都固定达到同一倍率。", ""]
    lines += ["**公网 LCP 的说明**：优化后首屏品牌内容约 1.7 秒已真实可见，但保留的 3D 场景随后初始化时，原工程的动画又更新了一次大标题的绘制，浏览器把这次绘制计为更晚的 LCP 候选（约 5–6 秒）。因此公网 LCP 的提升远低于传输量，不能宣称整页交互比旧版快数十倍。", ""]
lines += ["## 数据完整性", "",
          "- `baseline-local-desktop.json`：优化前本地完整采样，183 个请求、资源条目 185（同一 URL 可能被引擎多次计入）；对应下载约 21.55 MiB 原始字节。",
          "- `final-local-1/2/3.json` ×3：最终版本连续三轮，每轮 29 次请求、28 个资源条目，传输与解码字节三轮一致。",
          "- `baseline-production-before.json`：部署前对真实公网地址采样，186 个请求，无失败。",
          "- `final-production-1/2/3.json` ×3：部署后相同方法采样，待全部渐进增强模块完成后才汇总，末态为 13 个 Canvas、0 错误。",
          "- 所有产物均保留原始分项、长任务时间戳与资源列表；`summary.json` 可复算。"]
(BENCH := OUT / "performance-report.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
print("Wrote verification/performance/summary.json and verification/performance-report.md")
print("local total wire improvement:", loc["total_wire_bytes"])
