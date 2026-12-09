#!/usr/bin/env python3
"""Self-test for the desktop apps built from desktop-app/.

Starts the app twice with FPIS_SELFTEST set. Each run clicks five times,
saves, exports a save file through the app's download handler, writes a JSON
report and quits. The second run must find the first run's clicks in storage,
which shows that progress survives a restart.

    python3 tools/desktop_selftest.py PATH_TO_APP_BINARY full|demo

PATH_TO_APP_BINARY is the program itself: on macOS the file inside
"<name>.app/Contents/MacOS/", on Windows the .exe.
"""
import json
import os
import subprocess
import sys
import tempfile
import time

TIMEOUT = 120
EXPECTED_FLASH = "save.json is in your Downloads folder"


def run_once(binary, workdir, n):
    report_path = os.path.join(workdir, "report-%d.json" % n)
    download = os.path.join(workdir, "selftest-download.json")
    for path in (report_path, download):
        if os.path.exists(path):
            os.remove(path)
    env = dict(os.environ, FPIS_SELFTEST=report_path)
    start = time.time()
    proc = subprocess.Popen([binary], env=env)
    try:
        code = proc.wait(TIMEOUT)
    except subprocess.TimeoutExpired:
        proc.kill()
        raise SystemExit("run %d: app did not quit within %d s" % (n, TIMEOUT))
    if not os.path.exists(report_path):
        raise SystemExit("run %d: exit code %d and no report" % (n, code))
    with open(report_path, encoding="utf-8") as f:
        report = json.load(f)
    print("run %d: exit %d after %.1f s" % (n, code, time.time() - start))
    if code != 0 or "error" in report:
        raise SystemExit("run %d failed: %s" % (n, json.dumps(report, indent=2)))
    return report


def clicks(save_text):
    return json.loads(save_text)["total_clicks"] if save_text else 0


def check(report, n, edition):
    page = report["page"]
    problems = list(page.get("errors", []))
    if ("/%s/save.json" % edition) not in (page.get("key") or ""):
        problems.append("storage key %r is not for the %s edition" % (page.get("key"), edition))
    if not page.get("saved") or not page.get("storedAfter"):
        problems.append("the game was not saved to storage")
    elif clicks(page["storedAfter"]) != clicks(page.get("storedBefore")) + 5:
        problems.append("five clicks were not counted in the save")
    if not (report["download_finished"] and report["download_success"]):
        problems.append("the export download did not finish")
    elif report["download_text"] != page.get("exportText"):
        problems.append("the downloaded file differs from the export text")
    if page.get("flashed") != EXPECTED_FLASH:
        problems.append("no download message was shown (got %r)" % page.get("flashed"))
    print("run %d: %s, lang %s, clicks %d -> %d, %s" % (
        n, page.get("title"), page.get("lang"), clicks(page.get("storedBefore")),
        clicks(page.get("storedAfter")), page.get("userAgent")))
    if problems:
        raise SystemExit("run %d problems:\n  %s" % (n, "\n  ".join(problems)))


def main():
    if len(sys.argv) != 3 or sys.argv[2] not in ("full", "demo"):
        raise SystemExit(__doc__)
    binary, edition = os.path.abspath(sys.argv[1]), sys.argv[2]
    with tempfile.TemporaryDirectory() as workdir:
        first = run_once(binary, workdir, 1)
        check(first, 1, edition)
        second = run_once(binary, workdir, 2)
        check(second, 2, edition)
    if clicks(second["page"]["storedBefore"]) < clicks(first["page"]["storedAfter"]):
        raise SystemExit("the second run did not load the first run's save")
    print("desktop self-test passed (%s): progress was kept across a restart" % edition)


if __name__ == "__main__":
    main()
