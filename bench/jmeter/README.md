# Benchmarking with JMeter

[Apache JMeter](https://jmeter.apache.org/) is a load-testing tool. You describe the load in a
**test plan** (`bench.jmx` here), and JMeter plays it against a site with many **virtual users**,
then reports how many requests per second the site answered and how long each one took.

This plan sends the same load to the Laravel PHP, Go and Rust sites, so their reports compare
directly. It tests the same endpoints as `bench/compare.sh` (oha).

## Install (once)

JMeter needs Java 17 or later. Without sudo, into `~/.local/share`:

```bash
cd ~/.local/share
curl -LO https://downloads.apache.org/jmeter/binaries/apache-jmeter-5.6.3.tgz
tar xzf apache-jmeter-5.6.3.tgz
# Java 21 runtime from Adoptium (skip if `java -version` already shows 17+)
mkdir -p jre21 && curl -L "https://api.adoptium.net/v3/binary/latest/21/ga/linux/x64/jre/hotspot/normal/eclipse" \
  | tar xz -C jre21 --strip-components=1
```

`bench/jmeter/jmeter.sh` finds both there, or uses `jmeter` and `java` from your PATH.

## Look at the plan in the JMeter window

```bash
bench/jmeter/jmeter.sh
```

The tree on the left is the plan. Click any item to see its settings:

| Item | What it does |
|---|---|
| **Laravel PHP vs Go vs Rust** (Test Plan) | The root. *Run Thread Groups consecutively* is ticked, so each endpoint is tested on its own. |
| **HTTP Request Defaults (the site)** | The host every request goes to. It reads `-Jhost=...`; it defaults to the PHP site. |
| **HTTP Header Manager** | Headers on every request (gzip, a User-Agent). |
| **Every response must be 200** | A Response Assertion: anything other than HTTP 200 counts as an error. |
| **0. Warm-up** | Calls every endpoint briefly so caches and connection pools are warm. Left out of the report. |
| **1. Plaintext … 6. Inertia page** | Thread Groups. Each one is *N* virtual users repeating one request for a fixed time. |
| **Summary Report** | A live table of results while you run in the window. |
| **View Results Tree** | Every request and response, for debugging. Disabled: it is slow. |

A Thread Group's settings: **Number of Threads** is the number of virtual users, **Ramp-up period** is
how many seconds it takes to start them all, and **Duration** is how long they keep sending requests.
Here they read `${__P(threads,20)}` and similar, which means "the `threads` property, or 20 if it is not set",
so you change them from the command line instead of editing the plan.

To try it in the window: press the green ▶ **Start** button, watch **Summary Report**, and press
the broom icon to clear results. To point it at another site, change *Server Name or IP* in
**HTTP Request Defaults**, but do not save that change. Use the window to learn and to build the plan,
not to measure: drawing the GUI uses CPU that the load generator needs.

## Run a benchmark (command line)

```bash
bench/jmeter/run.sh php go rust
```

`run.sh` runs JMeter without the window (`-n`), once per site, and then prints one table per endpoint.
It accepts `php`, `go`, `rust` (the xCloud staging sites) or any host name.

| Setting | Default | Meaning |
|---|---|---|
| `THREADS` | 20 | Virtual users per endpoint |
| `DURATION` | 30 | Seconds per endpoint |
| `RAMPUP` | 5 | Seconds to start all users |
| `WARMUP` | 10 | Seconds of warm-up (not reported) |

Example: `THREADS=64 DURATION=60 bench/jmeter/run.sh php go rust` takes about 6 x 60 + 10 seconds per site.

Everything lands in `bench/results/jmeter/<time>/` (git ignores it):

- `<site>/report/index.html` is JMeter's dashboard. Open it in a browser.
- `<site>/results.jtl` holds every request (CSV). The dashboard is built from it.
- `summary.md` holds the comparison tables.

## Read the report

- **Throughput (req/s)**: how many requests the site answered per second. Higher is better.
- **Average / Median / 90th / 95th / 99th pct**: response times in milliseconds. The 99th percentile
  means 99% of requests were faster than this. Lower is better, and p95/p99 show the slow tail.
- **Error %**: requests that were not HTTP 200. Anything above 0 means the numbers are suspect.
- **Charts → Over Time**: throughput and response time second by second. The endpoints run one after
  another, so you see six blocks.

## Getting fair numbers

- **Distance matters most.** Response time includes the network trip. Run from far away and every
  runtime shows the same ~200 ms, because the network is what you are measuring. For real numbers,
  run from a machine in the same region as the servers (another small server in the same location),
  never on the servers themselves.
- Same server size, same database, same plan, same settings for each runtime.
- Watch the error rate. A CDN in front of the sites (Cloudflare on the staging domains) may slow
  or block one IP that sends a lot of traffic.
- Run each site more than once, and take turns (`php go rust`, then `rust go php`).
- With 20 users, each waiting for its answer before sending the next request, a site cannot exceed
  `20 / response time` requests per second. If every runtime hits the same ceiling, add users or move closer.

## Todo actions at 50, 100 and 500 users

`actions.jmx` acts like real visitors. Each virtual user gets its own cookies, so it has its own
Laravel session and CSRF token, just like a browser tab. Then it does one action again and again:

| Action | Requests | What it measures |
|---|---|---|
| View list | `GET /todos` | the newest 50 of 10,000 todos |
| Search | `GET /todos?search=invoice` | `LIKE %word%` over 10,000 titles; each word matches 500 |
| Update | `POST` then `DELETE /todos/{id}/completion` | mark a seeded todo done, then reopen it |
| Create, delete | `POST /todos`, then `DELETE /todos/{id}` | add a todo with a unique title, then remove it |

```bash
bench/jmeter/run-actions.sh php go rust                       # 50, 100, 500 users, 60 s per action
LEVELS="50" DURATION=30 bench/jmeter/run-actions.sh php       # one level, shorter
```

- **Users** are requests in flight at once: 50 users means 50 requests are always waiting for an answer.
- The sites take turns at each level, so a slow minute on the network hits all of them.
- After each run, `cleanup.py` deletes leftover test todos and reopens seeded ones: a run can end
  between the two steps of an action. Every site starts the next level with the same 10,000 todos.
- Results: `bench/results/jmeter-actions/<time>/<users>/<site>/report/index.html`, and
  `summary.md` with every runtime and level side by side.
- The report leaves out the warm-up (`WARMUP`), each user's first visit (`SETUP`) and the search that
  finds the id of a new todo (`HELPER`).
- 500 users from one machine is a lot for Cloudflare. If errors appear at 500 only, look at the
  response codes in the report first (403 or 429 means Cloudflare said no, not the app).

## Page load in a browser

`bench/pageload/measure.mjs` opens each page in headless Chrome, as a visitor would:

```bash
cd bench/pageload && npm install && npx playwright install chromium
node measure.mjs php go rust                    # 10 runs of /, /todos and a search
```

Each run loads a page twice in a fresh browser profile: **first visit** (empty cache, new
connection) and **repeat visit** (cached files, open connection). It records:

- **TTFB**: time to first byte, from the click until the first byte of HTML arrives.
- **Server wait**: the part of TTFB spent waiting for the server after the request was sent.
- **FCP**: first contentful paint, when the visitor first sees something.
- **LCP**: largest contentful paint, when the main content is visible.
- **DOMContentLoaded** and **load**: the HTML is parsed, then every file has loaded.
- **Requests** and **transfer KB**: how many files and how much data the page needed.

Results: `bench/results/pageload/<time>/raw.csv` (every run) and `summary.md` (medians).
