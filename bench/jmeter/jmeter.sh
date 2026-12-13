#!/usr/bin/env bash
# Start JMeter. With no arguments it opens the window with bench.jmx loaded.
#
#   bench/jmeter/jmeter.sh             # the JMeter window, for building and exploring the plan
#   bench/jmeter/jmeter.sh -n -t ...   # any jmeter arguments
#   bench/jmeter/jmeter.sh --path      # print the jmeter command it found
#
# It uses `jmeter` from PATH, or JMeter 5.6.3 and Java 21 under ~/.local/share
# (see README.md for the two-minute install).
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
share=${XDG_DATA_HOME:-$HOME/.local/share}

if [ -x "$share/apache-jmeter-5.6.3/bin/jmeter" ]; then
    jmeter="$share/apache-jmeter-5.6.3/bin/jmeter"
elif command -v jmeter > /dev/null; then
    jmeter=$(command -v jmeter)
else
    echo "JMeter is not installed: see bench/jmeter/README.md" >&2
    exit 1
fi
if ! command -v java > /dev/null && [ -z "${JAVA_HOME:-}" ] && [ -x "$share/jre21/bin/java" ]; then
    export JAVA_HOME="$share/jre21"
fi

if [ "${1:-}" = "--path" ]; then
    # run.sh calls JMeter through this script so JAVA_HOME is set the same way.
    echo "$here/jmeter.sh"
    exit 0
fi
if [ "$#" -eq 0 ]; then
    exec "$jmeter" -t "$here/bench.jmx"
fi
exec "$jmeter" "$@"
