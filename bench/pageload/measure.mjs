// Load each page in headless Chrome and record what a visitor waits for.
//
//   node bench/pageload/measure.mjs php go rust            # the xCloud staging sites
//   RUNS=10 PAGES="/ /todos" node bench/pageload/measure.mjs my-app.example.com
//
// Each run opens a fresh browser profile and loads the page twice:
//   cold  - first visit: empty cache, new DNS lookup, TCP and TLS connection
//   warm  - the same page again: cached assets, connection reused
// The sites take turns in every run, so a slow minute on the network hits all of them.
// Results: bench/results/pageload/<time>/raw.csv and summary.md (medians).

import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const RUNS = Number(process.env.RUNS ?? 10);
const PAGES = (process.env.PAGES ?? '/ /todos /todos?search=invoice').split(/\s+/).filter(Boolean);
const SETTLE_MS = Number(process.env.SETTLE_MS ?? 500);

const targets = process.argv.slice(2);
if (targets.length === 0) {
    console.error('Usage: node bench/pageload/measure.mjs <php|go|rust|host> [...]');
    process.exit(1);
}
const sites = targets.map((t) => {
    const host = ['php', 'go', 'rust'].includes(t)
        ? `laravel-bench-${t}.1wp.site`
        : t.replace(/^https?:\/\//, '').split('/')[0];
    return { name: t, origin: `https://${host}` };
});

// Collected in the page from its first byte: LCP and layout shifts only reach observers.
const observe = () => {
    window.__bench = { lcp: 0, cls: 0 };
    new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) window.__bench.lcp = entry.startTime;
    }).observe({ type: 'largest-contentful-paint', buffered: true });
    new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) if (!entry.hadRecentInput) window.__bench.cls += entry.value;
    }).observe({ type: 'layout-shift', buffered: true });
};

const collect = () => {
    const nav = performance.getEntriesByType('navigation')[0];
    const resources = performance.getEntriesByType('resource');
    const fcp = performance.getEntriesByName('first-contentful-paint')[0];
    const round = (n) => Math.round(n * 10) / 10;
    return {
        dns_ms: round(nav.domainLookupEnd - nav.domainLookupStart),
        connect_ms: round(nav.connectEnd - nav.connectStart),
        tls_ms: round(nav.secureConnectionStart > 0 ? nav.connectEnd - nav.secureConnectionStart : 0),
        server_wait_ms: round(nav.responseStart - nav.requestStart),
        ttfb_ms: round(nav.responseStart - nav.startTime),
        html_download_ms: round(nav.responseEnd - nav.responseStart),
        fcp_ms: round(fcp ? fcp.startTime : 0),
        lcp_ms: round(window.__bench.lcp),
        dom_content_loaded_ms: round(nav.domContentLoadedEventEnd - nav.startTime),
        load_ms: round(nav.loadEventEnd - nav.startTime),
        cls: Math.round(window.__bench.cls * 1000) / 1000,
        requests: resources.length + 1,
        transfer_kb: round((nav.transferSize + resources.reduce((sum, r) => sum + r.transferSize, 0)) / 1024),
        html_kb: round(nav.transferSize / 1024),
    };
};

async function load(page, url) {
    const response = await page.goto(url, { waitUntil: 'networkidle', timeout: 60_000 });
    await page.waitForTimeout(SETTLE_MS);
    return { status: response?.status() ?? 0, ...(await page.evaluate(collect)) };
}

const here = dirname(fileURLToPath(import.meta.url));
const stamp = new Date()
    .toISOString()
    .replace(/[-:]/g, '')
    .replace(/\.\d+Z$/, 'Z');
const out = join(here, '..', 'results', 'pageload', stamp);
mkdirSync(out, { recursive: true });

const browser = await chromium.launch();
const rows = [];
const runtimes = {};

for (let run = 1; run <= RUNS; run++) {
    for (const site of sites) {
        for (const path of PAGES) {
            const context = await browser.newContext();
            await context.addInitScript(observe);
            const page = await context.newPage();
            try {
                for (const visit of ['cold', 'warm']) {
                    const m = await load(page, site.origin + path);
                    if (!runtimes[site.name]) {
                        runtimes[site.name] = await page
                            .evaluate(() => {
                                const el = document.querySelector('[data-page]');
                                const json = el?.tagName === 'SCRIPT' ? el.textContent : el?.getAttribute('data-page');
                                return json ? JSON.parse(json).props?.runtime : null;
                            })
                            .catch(() => null);
                    }
                    rows.push({
                        runtime: runtimes[site.name] ?? site.name,
                        site: site.origin,
                        page: path,
                        visit,
                        run,
                        ...m,
                    });
                    console.log(
                        `run ${run} ${site.name} ${path} ${visit}: TTFB ${m.ttfb_ms} ms, FCP ${m.fcp_ms} ms, LCP ${m.lcp_ms} ms, load ${m.load_ms} ms`,
                    );
                }
            } catch (error) {
                console.error(`run ${run} ${site.name} ${path}: ${error.message}`);
            } finally {
                await context.close();
            }
        }
    }
}
await browser.close();

const columns = Object.keys(rows[0] ?? {});
const csv = (v) => (/[",\n]/.test(String(v)) ? `"${String(v).replace(/"/g, '""')}"` : String(v));
writeFileSync(
    join(out, 'raw.csv'),
    [columns.join(','), ...rows.map((r) => columns.map((c) => csv(r[c])).join(','))].join('\n') + '\n',
);

const median = (values) => {
    const s = [...values].sort((a, b) => a - b);
    const mid = Math.floor(s.length / 2);
    return Math.round((s.length % 2 ? s[mid] : (s[mid - 1] + s[mid]) / 2) * 10) / 10;
};
const metrics = [
    'ttfb_ms',
    'server_wait_ms',
    'fcp_ms',
    'lcp_ms',
    'dom_content_loaded_ms',
    'load_ms',
    'transfer_kb',
    'requests',
];
let md = `# Page load: ${stamp}\n\nMedian of ${RUNS} runs per page, in milliseconds unless noted.\n`;
for (const path of PAGES) {
    for (const visit of ['cold', 'warm']) {
        md += `\n## ${path} (${visit === 'cold' ? 'first visit' : 'repeat visit'})\n\n| Runtime | ${metrics.join(' | ')} |\n|---|${metrics.map(() => '---:').join('|')}|\n`;
        for (const site of sites) {
            const subset = rows.filter((r) => r.site === site.origin && r.page === path && r.visit === visit);
            if (!subset.length) continue;
            md += `| ${subset[0].runtime} | ${metrics.map((m) => median(subset.map((r) => r[m]))).join(' | ')} |\n`;
        }
    }
}
writeFileSync(join(out, 'summary.md'), md);
console.log(`\n${md}\nRaw results: ${join(out, 'raw.csv')}`);
