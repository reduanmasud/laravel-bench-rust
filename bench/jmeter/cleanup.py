"""Put a site's todos back as they were after an actions.jmx run.

    python3 bench/jmeter/cleanup.py <host> <results.jtl>

A run can stop between two steps of an action: a todo was created but not yet deleted, or a
seeded todo was marked done but not yet reopened. This deletes every todo titled "bench-..."
and reopens every todo the run marked done more often than it reopened, the same way a
visitor would (session cookie plus X-XSRF-TOKEN header).
"""

import csv
import html
import http.cookiejar
import json
import re
import sys
import urllib.parse
import urllib.request
from collections import Counter


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__.strip(), file=sys.stderr)
        return 1
    host, jtl = sys.argv[1], sys.argv[2]
    base = f"https://{host}"
    jar = http.cookiejar.CookieJar()
    opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar), NoRedirect)
    opener.addheaders = [("User-Agent", "laravel-bench-cleanup"), ("Accept", "text/html")]

    def todos(search: str) -> list[dict]:
        with opener.open(f"{base}/todos?{urllib.parse.urlencode({'search': search})}", timeout=30) as response:
            page = response.read().decode()
        match = re.search(r'<script data-page="app" type="application/json">(.*?)</script>', page, re.S) \
            or re.search(r'data-page="([^"]*)"', page)
        return json.loads(html.unescape(match.group(1)))["props"]["todos"]

    def send(method: str, path: str) -> int:
        token = next(urllib.parse.unquote(c.value) for c in jar if c.name == "XSRF-TOKEN")
        request = urllib.request.Request(f"{base}{path}", method=method, headers={"X-XSRF-TOKEN": token})
        try:
            with opener.open(request, timeout=30) as response:
                return response.status
        except urllib.error.HTTPError as error:
            return error.code

    deleted = 0
    while batch := [t for t in todos("bench-") if t["title"].startswith("bench-")]:
        for todo in batch:
            if send("DELETE", f"/todos/{todo['id']}") not in (302, 303, 404):
                print(f"Could not delete todo {todo['id']}", file=sys.stderr)
                return 1
            deleted += 1

    marked, reopened = Counter(), Counter()
    with open(jtl, newline="") as f:
        for row in csv.DictReader(f):
            found = re.search(r"/todos/(\d+)/completion", row["URL"])
            if found and row["label"] == "Update: mark done":
                marked[found.group(1)] += 1
            elif found and row["label"] == "Update: reopen":
                reopened[found.group(1)] += 1
    todos("")  # a fresh token for the reopen requests
    left_done = [todo_id for todo_id in marked if marked[todo_id] > reopened[todo_id]]
    for todo_id in left_done:
        send("DELETE", f"/todos/{todo_id}/completion")

    print(f"cleanup {host}: deleted {deleted} test todos, reopened {len(left_done)} seeded todos")
    return 0


if __name__ == "__main__":
    sys.exit(main())
