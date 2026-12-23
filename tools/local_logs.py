#!/usr/bin/env python3
"""Local launch with bounded diagnostic files; never use for protocol output."""

import argparse
import os
from pathlib import Path
import signal
import subprocess
import sys
from datetime import datetime

ROOT = Path(__file__).resolve().parent.parent
LOGS = ROOT / "logs"
CHUNK_SIZE = 10 * 1024 * 1024
KEEP = 20
COMMANDS = {
    "server": ["target/debug/server", "run", "--local", "--log"],
    "client": ["godot", "--verbose", "--path", "client"],
    "test-client": ["godot", "--verbose", "--headless", "--path", "client",
                    "--script", "res://tests/run_tests.gd"],
    "test-controls": ["godot", "--verbose", "--headless", "--path", "client",
                      "--script", "res://tests/game_controls.gd"],
    "test-map": ["godot", "--verbose", "--headless", "--path", "tools/system_map",
                 "--script", "res://tests/run_tests.gd"],
}


def _prune(component):
    files = sorted(LOGS.glob(f"{component}-*.log"), key=lambda path: path.name)
    for path in files[:-KEEP]:
        path.unlink()


def run_logged(component, command, *, env=None):
    """Return the program status, preserving its merged output and terminal output."""
    LOGS.mkdir(mode=0o700, exist_ok=True)
    # Do not let a previous permissive directory expose new diagnostic files.
    if LOGS.stat().st_mode & 0o077:
        raise PermissionError(f"{LOGS} must be accessible only to its owner (chmod 700)")
    stamp = datetime.now().strftime("%Y%m%d-%H%M%S-%f")
    prefix = f"{component}-{stamp}-{os.getpid()}"
    print(f"Diagnostics: logs/{prefix}-*.log", file=sys.stderr, flush=True)
    _prune(component)
    child_env = os.environ.copy()
    if env:
        child_env.update(env)
    process = subprocess.Popen(command, cwd=ROOT, env=child_env,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               start_new_session=True)
    previous = {}
    def forward(signum, _frame):
        os.killpg(process.pid, signum)
    for sig in (signal.SIGINT, signal.SIGTERM):
        previous[sig] = signal.signal(sig, forward)
    part = 0
    written = 0
    log = None
    try:
        while True:
            data = os.read(process.stdout.fileno(), 4096)
            if not data:
                break
            sys.stdout.buffer.write(data)
            sys.stdout.buffer.flush()
            at = 0
            while at < len(data):
                if log is None or written == CHUNK_SIZE:
                    if log is not None:
                        log.close()
                    part += 1
                    path = LOGS / f"{prefix}-{part:04d}.log"
                    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
                    log = os.fdopen(fd, "wb")
                    written = 0
                    _prune(component)
                chunk = data[at:at + CHUNK_SIZE - written]
                log.write(chunk)
                log.flush()
                written += len(chunk)
                at += len(chunk)
        return process.wait()
    finally:
        if log is not None:
            log.close()
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGTERM)
            process.wait()
        for sig, handler in previous.items():
            signal.signal(sig, handler)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("component", choices=COMMANDS)
    args = parser.parse_args()
    env = {"POLO_TRACE": "1"} if args.component in ("client", "test-client") else {}
    try:
        return run_logged(args.component, COMMANDS[args.component], env=env)
    except (OSError, PermissionError) as error:
        print(f"Local diagnostic launch failed: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
