"""Turns a results folder from compare.sh into a Markdown table (medians across rounds)."""

import glob
import json
import os
import sys
from collections import defaultdict
from statistics import median


def read_tsv(path):
    with open(path) as handle:
        return [line.rstrip("\n").split("\t") for line in handle if line.strip()]


folder = sys.argv[1]
sites = {row[0]: row[2] for row in read_tsv(os.path.join(folder, "sites.tsv"))}
endpoints = {row[0]: row[1] for row in read_tsv(os.path.join(folder, "endpoints.tsv"))}

runs = defaultdict(list)
for path in glob.glob(os.path.join(folder, "s*.e*.r*.json")):
    site, endpoint, _round = os.path.basename(path)[: -len(".json")].split(".")
    with open(path) as handle:
        data = json.load(handle)
    latency = data.get("latencyPercentiles") or {}
    codes = data.get("statusCodeDistribution") or {}
    errors = data.get("errorDistribution") or {}
    total = sum(codes.values()) + sum(errors.values())
    ok = sum(count for code, count in codes.items() if str(code).startswith("2"))
    runs[(endpoint, site)].append(
        {
            "rps": ok / total * (data["summary"].get("requestsPerSec") or 0) if total else 0,
            "p50": (latency.get("p50") or 0) * 1000,
            "p99": (latency.get("p99") or 0) * 1000,
            "ok": ok / total * 100 if total else 0,
        }
    )

print("| Endpoint | Runtime | Successful req/s | p50 ms | p99 ms | 2xx % |")
print("| --- | --- | ---: | ---: | ---: | ---: |")
for endpoint in sorted(endpoints, key=lambda e: int(e[1:])):
    rows = [(site, results) for (e, site), results in runs.items() if e == endpoint]
    rows.sort(key=lambda row: -median(r["rps"] for r in row[1]))
    for rank, (site, results) in enumerate(rows):
        name = sites.get(site, site) + (" 🏆" if rank == 0 and len(rows) > 1 else "")
        print(
            f"| {endpoints[endpoint]} | {name} | {median(r['rps'] for r in results):,.0f} | "
            f"{median(r['p50'] for r in results):.1f} | {median(r['p99'] for r in results):.1f} | "
            f"{min(r['ok'] for r in results):.1f} |"
        )
