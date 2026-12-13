"""Print one Markdown table per endpoint from the JMeter reports of a run.

    python3 bench/jmeter/compare.py bench/results/jmeter/<run>

<run> holds one folder per site, each with site.tsv and report/statistics.json (made by run.sh).
"""

import json
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__.strip(), file=sys.stderr)
        return 1

    run = Path(sys.argv[1])
    sites = []
    for folder in sorted(p for p in run.iterdir() if (p / "report" / "statistics.json").is_file()):
        host, _, runtime = (folder / "site.tsv").read_text().strip().partition("\t")
        stats = json.loads((folder / "report" / "statistics.json").read_text())
        sites.append((runtime or host, stats))

    if not sites:
        print(f"No reports in {run}", file=sys.stderr)
        return 1

    labels = []
    for _, stats in sites:
        labels += [label for label in stats if label != "Total" and label not in labels]
    # The order of bench.jmx; any other label goes last.
    order = ["/api/plaintext", "/api/json", "/api/db", "/api/queries", "/api/worlds", "/todos"]
    labels.sort(key=lambda label: next((i for i, path in enumerate(order) if path in label), len(order)))

    print(f"# JMeter results: {run.name}\n")
    print("Requests per second (higher is better) and response times in ms (lower is better).\n")
    for label in labels:
        print(f"## {label}\n")
        print("| Runtime | Req/s | Mean | Median | p95 | p99 | Errors |")
        print("|---|---:|---:|---:|---:|---:|---:|")
        for runtime, stats in sites:
            row = stats.get(label)
            if row is None:
                print(f"| {runtime} | - | - | - | - | - | - |")
                continue
            print(f"| {runtime} | {row['throughput']:,.0f} | {row['meanResTime']:.1f} | {row['medianResTime']:.1f} "
                  f"| {row['pct2ResTime']:.1f} | {row['pct3ResTime']:.1f} | {row['errorPct']:.2f}% |")
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
