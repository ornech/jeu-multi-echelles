#!/usr/bin/env python3
"""Run every client test that is a scene script of its own, on the port exported by the server.

Usage: python3 tools/client_standalone_tests.py [name ...]
"""

from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent
TESTS = ROOT / "client/tests"
# Scripts of the folder that have their own runner, are loaded by it, or are not tests.
OTHERS = {"run_tests", "canteen_suite", "flight_suite", "needs_suite", "game_controls",
          "interior_roundtrip", "make_interior", "added_panel"}
TIMEOUT_S = 90
FAILURE = re.compile(r"SCRIPT ERROR|Parse Error|FAIL")


def names():
    return sorted(path.stem for path in TESTS.glob("*.gd") if path.stem not in OTHERS)


def run(name, fixture):
    """Return None when the test passes, its output otherwise."""
    command = ["godot", "--headless", "--path", str(ROOT / "client"),
               "--script", f"res://tests/{name}.gd", "--", str(fixture)]
    try:
        done = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              text=True, timeout=TIMEOUT_S, check=False)
    except subprocess.TimeoutExpired:
        return f"no end after {TIMEOUT_S} s"
    return done.stdout if done.returncode or FAILURE.search(done.stdout) else None


def main():
    asked = sys.argv[1:] or names()
    with tempfile.TemporaryDirectory() as folder:
        fixture = Path(folder) / "port_scene.json"
        subprocess.run(["cargo", "test", "-q", "-p", "server", "--test", "starting",
                        "a_moored_player_receives_the_recorded_port_plan"], cwd=ROOT,
                       env={**os.environ, "PORT_SCENE_FIXTURE": str(fixture)},
                       stdout=subprocess.DEVNULL, check=True)
        with ThreadPoolExecutor(min(6, os.cpu_count() or 1)) as pool:
            results = dict(zip(asked, pool.map(lambda name: run(name, fixture), asked)))
    failed = {name: output for name, output in results.items() if output is not None}
    for name, output in failed.items():
        print(f"== {name}\n{output}")
    print(f"client standalone tests: {len(results)} run, {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
