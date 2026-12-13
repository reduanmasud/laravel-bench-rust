#!/usr/bin/env bash
# Run bench.jmx against one site from the command line and build JMeter's HTML report.
#
#   bench/jmeter/run.sh php                      # https://laravel-bench-php.1wp.site
#   bench/jmeter/run.sh go rust                  # several sites, one after another
#   bench/jmeter/run.sh my-app.example.com       # any other host
#
# Settings, all optional: THREADS=20 DURATION=30 RAMPUP=5 WARMUP=10 (seconds).
# Each endpoint gets its own DURATION, so one site takes about WARMUP + 6 x DURATION seconds.
# Never benchmark from the JMeter window: it slows the load generator down. Use this script.
set -euo pipefail

if [ "$#" -lt 1 ]; then
    echo "Usage: $0 <php|go|rust|host> [...]" >&2
    exit 1
fi

THREADS=${THREADS:-20}
DURATION=${DURATION:-30}
RAMPUP=${RAMPUP:-5}
WARMUP=${WARMUP:-10}

here=$(cd "$(dirname "$0")" && pwd)
jmeter=$("$here/jmeter.sh" --path)
stamp=$(date -u +%Y%m%dT%H%M%SZ)

for target in "$@"; do
    case "$target" in
        php | go | rust) host="laravel-bench-$target.1wp.site" ;;
        *) host=${target#https://}; host=${host%%/*} ;;
    esac
    name=${target//[^A-Za-z0-9._-]/_}
    out="$here/../results/jmeter/$stamp/$name"
    mkdir -p "$out"
    out=$(cd "$out" && pwd)

    runtime=$(curl -fsS "https://$host/" | grep -o '"runtime":"[^"]*"' | head -1 | cut -d'"' -f4 || true)
    echo "== $host (${runtime:-unknown runtime}): $THREADS users, ${DURATION}s per endpoint, warm-up ${WARMUP}s"
    printf '%s\t%s\n' "$host" "${runtime:-$host}" > "$out/site.tsv"

    # The report keeps every sample whose label does not start with WARMUP, at one-second detail.
    "$jmeter" -n -t "$here/bench.jmx" \
        -Jhost="$host" -Jthreads="$THREADS" -Jduration="$DURATION" -Jrampup="$RAMPUP" -Jwarmup="$WARMUP" \
        -Jjmeter.reportgenerator.sample_filter='^(?!WARMUP).*' \
        -Jjmeter.reportgenerator.overall_granularity=1000 \
        -l "$out/results.jtl" -j "$out/jmeter.log" -e -o "$out/report"

    echo "Report: $out/report/index.html"
done

python3 "$here/compare.py" "$here/../results/jmeter/$stamp" | tee "$here/../results/jmeter/$stamp/summary.md"
