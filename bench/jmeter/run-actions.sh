#!/usr/bin/env bash
# Run actions.jmx (view, search, update, create + delete todos) at several load levels.
#
#   bench/jmeter/run-actions.sh php go rust                     # 50, 100 and 500 users
#   LEVELS="50" DURATION=60 bench/jmeter/run-actions.sh php      # one level
#
# Each virtual user is a real visitor: its own cookies, Laravel session and CSRF token.
# Every action runs for DURATION seconds at each level; one site and level takes about
# WARMUP + 4 x DURATION seconds. The sites take turns at each level, so they face the same network.
# Settings, all optional: LEVELS="50 100 500" DURATION=60 WARMUP=15, RAMPUP (default: users / 10 seconds).
set -euo pipefail

if [ "$#" -lt 1 ]; then
    echo "Usage: $0 <php|go|rust|host> [...]" >&2
    exit 1
fi

LEVELS=${LEVELS:-50 100 500}
DURATION=${DURATION:-60}
WARMUP=${WARMUP:-15}

here=$(cd "$(dirname "$0")" && pwd)
jmeter=$("$here/jmeter.sh" --path)
stamp=$(date -u +%Y%m%dT%H%M%SZ)
root="$here/../results/jmeter-actions/$stamp"

# 500 users need more heap than JMeter's default 1 GB, and a file handle per connection.
export HEAP=${HEAP:--Xms1g -Xmx4g}
ulimit -n 65536 2>/dev/null || ulimit -n "$(ulimit -Hn)"

for users in $LEVELS; do
    rampup=${RAMPUP:-$(( users / 10 > 5 ? users / 10 : 5 ))}
    for target in "$@"; do
        case "$target" in
            php | go | rust) host="laravel-bench-$target.1wp.site" ;;
            *) host=${target#https://}; host=${host%%/*} ;;
        esac
        name=${target//[^A-Za-z0-9._-]/_}
        out="$root/$users/$name"
        mkdir -p "$out"
        out=$(cd "$out" && pwd)

        runtime=$(curl -fsS "https://$host/" | grep -o '"runtime":"[^"]*"' | head -1 | cut -d'"' -f4 || true)
        echo "== $users users on $host (${runtime:-unknown runtime}): ${DURATION}s per action, ramp-up ${rampup}s"
        printf '%s\t%s\t%s\n' "$host" "${runtime:-$host}" "$users" > "$out/site.tsv"

        # The report leaves out the warm-up, each user's first visit and the helper that finds a new todo.
        "$jmeter" -n -t "$here/actions.jmx" \
            -Jhost="$host" -Jthreads="$users" -Jduration="$DURATION" -Jrampup="$rampup" -Jwarmup="$WARMUP" \
            -JCookieManager.save.cookies=true \
            -Jjmeter.reportgenerator.sample_filter='^(?!WARMUP|SETUP|HELPER).*' \
            -Jjmeter.reportgenerator.overall_granularity=1000 \
            -l "$out/results.jtl" -j "$out/jmeter.log" -e -o "$out/report"

        echo "Report: $out/report/index.html"
        python3 "$here/cleanup.py" "$host" "$out/results.jtl" | tee "$out/cleanup.txt"
    done
done

python3 "$here/compare_actions.py" "$root" | tee "$root/summary.md"
