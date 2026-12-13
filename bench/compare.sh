#!/usr/bin/env bash
# Load-test the same endpoints on the Laravel PHP, Go and Rust sites and print one table.
#
#   bench/compare.sh https://php.example.com https://go.example.com https://rust.example.com
#
# Run it from a machine other than the servers (another VPS in the same region is best), so the
# load generator does not compete with the apps for CPU. Settings, all optional:
#   DURATION=30s CONNECTIONS=64 WARMUP=10s ROUNDS=1 ENDPOINTS="/api/json /api/db"
set -euo pipefail

if [ "$#" -lt 1 ]; then
    echo "Usage: $0 <url> [<url> ...]   e.g. $0 https://php.example.com https://go.example.com https://rust.example.com" >&2
    exit 1
fi

DURATION=${DURATION:-30s}
CONNECTIONS=${CONNECTIONS:-64}
WARMUP=${WARMUP:-10s}
ROUNDS=${ROUNDS:-1}
ENDPOINTS=${ENDPOINTS:-"/api/plaintext /api/json /api/db /api/queries?queries=20 /api/worlds /todos"}

here=$(cd "$(dirname "$0")" && pwd)
oha=$("$here/oha.sh")
out="$here/results/$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "$out"

echo "Duration $DURATION per test, $CONNECTIONS connections, warm-up $WARMUP, $ROUNDS round(s). Results: $out"

site=0
for url in "$@"; do
    site=$((site + 1))
    url=${url%/}
    runtime=$(curl -fsS "$url/" | grep -o '"runtime":"[^"]*"' | head -1 | cut -d'"' -f4 || true)
    echo "$url -> ${runtime:-unknown runtime}"
    printf 's%s\t%s\t%s\n' "$site" "$url" "${runtime:-$url}" >> "$out/sites.tsv"
done
endpoint_id=0
for endpoint in $ENDPOINTS; do
    endpoint_id=$((endpoint_id + 1))
    printf 'e%s\t%s\n' "$endpoint_id" "$endpoint" >> "$out/endpoints.tsv"
done

for round in $(seq 1 "$ROUNDS"); do
    endpoint_id=0
    for endpoint in $ENDPOINTS; do
        endpoint_id=$((endpoint_id + 1))
        # The sites take turns on each endpoint, so a noisy minute on the network hits all of them.
        site=0
        for url in "$@"; do
            site=$((site + 1))
            url=${url%/}
            echo "round $round: $url$endpoint"
            "$oha" -z "$WARMUP" -c "$CONNECTIONS" --no-tui --output-format json "$url$endpoint" > /dev/null
            "$oha" -z "$DURATION" -c "$CONNECTIONS" --no-tui --output-format json "$url$endpoint" > "$out/s$site.e$endpoint_id.r$round.json"
        done
    done
done

python3 "$here/report.py" "$out" | tee "$out/report.md"
