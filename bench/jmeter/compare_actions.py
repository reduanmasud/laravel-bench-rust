"""Print one Markdown table per action from a run-actions.sh run: every runtime at every load level.

    python3 bench/jmeter/compare_actions.py bench/results/jmeter-actions/<run>

<run> holds <users>/<site>/ folders, each with site.tsv and report/statistics.json.
"""

import json
import sys
from pathlib import Path

ORDER = ["View list", "Search", "Update: mark done", "Update: reopen", "Create", "Delete"]


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__.strip(), file=sys.stderr)
        return 1

    run = Path(sys.argv[1])
    rows = []
    for stats_file in sorted(run.glob("*/*/report/statistics.json"), key=lambda p: (int(p.parts[-4]), p.parts[-3])):
        host, runtime, users = (stats_file.parents[1] / "site.tsv").read_text().strip().split("\t")
        rows.append((runtime or host, int(users), json.loads(stats_file.read_text())))

    if not rows:
        print(f"No reports in {run}", file=sys.stderr)
        return 1

    labels = sorted({label for _, _, stats in rows for label in stats if label != "Total"},
                    key=lambda label: ORDER.index(label) if label in ORDER else len(ORDER))

    print(f"# JMeter todo actions: {run.name}\n")
    print("Users = requests in flight at once. Req/s higher is better; times in ms, lower is better.\n")
    for label in labels:
        print(f"## {label}\n")
        print("| Users | Runtime | Requests | Req/s | Mean | Median | p95 | p99 | Max | Errors |")
        print("|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|")
        for runtime, users, stats in rows:
            row = stats.get(label)
            if row is None:
                continue
            print(f"| {users} | {runtime} | {row['sampleCount']:,} | {row['throughput']:,.1f} | {row['meanResTime']:.0f} "
                  f"| {row['medianResTime']:.0f} | {row['pct2ResTime']:.0f} | {row['pct3ResTime']:.0f} "
                  f"| {row['maxResTime']:.0f} | {row['errorPct']:.2f}% |")
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
