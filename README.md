# Laravel Rust benchmark app

One of three apps that are the same site on three Laravel runtimes:
**[Laravel PHP](https://github.com/reduanmasud/laravel-bench-php)**, **[Laravel Go](https://github.com/reduanmasud/laravel-bench-go)** and
**[Laravel Rust](https://github.com/reduanmasud/laravel-bench-rust)** (three repositories). Same routes, same database schema,
same seeded rows, same JSON, same React pages. Only the runtime differs, so you can deploy all three
and load-test them side by side.

This one is **Laravel Rust**: Laravel for Rust (`laravel-rust` 0.3.0), its model macros, Inertia v3 + React.

## What the site has

| Test | Endpoint | What it measures |
| --- | --- | --- |
| Plain text | `GET /api/plaintext` | Routing and a `text/plain` "Hello, World!", no database |
| JSON | `GET /api/json` | Encoding `{"message":"Hello, World!"}`, no database |
| Single query | `GET /api/db` | One random row from `worlds` through the ORM |
| Multiple queries | `GET /api/queries?queries=20` | N random rows, one query each (N is 1 to 500, bad values count as 1) |
| List | `GET /api/worlds` | 100 rows in one ordered query |
| Full page | `GET /todos` | Session, Inertia page render and a query: the whole web stack |

Also: `/` (home page that names the runtime) and a working todo app at `/todos`
(add, tick done, delete) for the video.

API routes have no session or CSRF; web routes (`/`, `/todos`) have the framework's full web
middleware. Sessions, cache and queue use the `database` driver in all three, the framework default.

### The data

The `worlds` table holds 10,000 rows with `random_number = (id × 7919) mod 10000 + 1`, written by a
migration, so every app has byte-for-byte the same data after `migrate`. `GET /api/worlds` returns
identical JSON on all three.

## Deploy on xCloud

1. Add site → **Deploy via Git** → pick this repository → framework **Laravel**, runtime **Rust**.
2. Choose **MySQL** for the database (the crate is built with the `database-mysql` feature).
3. Each deploy runs `cargo build --release`, builds the frontend (`npm ci && npm run build`), runs
   `migrate --force` and restarts the app. `migrate` **seeds the 10,000 benchmark rows**.
   The first build compiles every dependency: expect several minutes (about 6 on a 6-core machine, longer on a small server).
4. In the site's `.env`: `APP_ENV=production`, `APP_DEBUG=false`, and `APP_URL` set to the site's
   real URL. In production the app only answers requests for `APP_URL`'s host (others get `400`).

Deploy the three apps the same way: **same server size, same region, same MySQL version**. Putting
all three on one server is the fairest setup, since the benchmark script tests one site at a time.

## Run the benchmark

From a separate machine (another VPS in the same region is best, so the load generator doesn't
steal CPU from the apps):

```bash
git clone <this repo> && cd laravel-bench-rust
bench/compare.sh https://php.example.com https://go.example.com https://rust.example.com
```

`compare.sh` downloads [oha](https://github.com/hatoo/oha) if it isn't installed, warms each
endpoint up, then runs every endpoint against each site in turn and prints a Markdown table
(successful requests/s, p50, p99, share of 2xx responses). Raw JSON and the table are saved in
`bench/results/<time>/`.

Settings (environment variables):

| Variable | Default | Meaning |
| --- | --- | --- |
| `DURATION` | `30s` | Length of each measured run |
| `CONNECTIONS` | `64` | Concurrent connections |
| `WARMUP` | `10s` | Unmeasured run before each test |
| `ROUNDS` | `1` | Repeat everything; the table shows medians (use 3 for the final numbers) |
| `ENDPOINTS` | all six | Space-separated paths, e.g. `"/api/json /api/db"` |

Example for the final run: `ROUNDS=3 DURATION=60s bench/compare.sh <php> <go> <rust>`.

### Keep it fair

- All three: `APP_ENV=production`, `APP_DEBUG=false`, MySQL, same server plan.
- PHP: run `php artisan optimize` on deploy and keep OPcache on. Never benchmark `php artisan serve`.
- Test over HTTPS on all three or HTTP on all three, not a mix.
- Turn off any page cache or CDN in front of the sites, or every runtime just measures the cache.
- Look at the `2xx %` column: a run with errors is not a valid result.

## Run it locally

```bash
npm ci && npm run build
cp .env.example .env     # set DATABASE_URL=mysql://user:pass@127.0.0.1:3306/db
cargo run -- key:generate && cargo run -- migrate
cargo run --release      # http://localhost:8000
```

## Tests

```bash
cargo test   # needs DATABASE_URL pointing at a MySQL server
```

