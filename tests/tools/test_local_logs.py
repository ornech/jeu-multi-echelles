import importlib.util
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("local_logs", ROOT / "tools/local_logs.py")
local_logs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(local_logs)


def test_distinct_runs_preserve_terminal_and_exit_status(tmp_path, monkeypatch, capfd):
    monkeypatch.setattr(local_logs, "ROOT", tmp_path)
    monkeypatch.setattr(local_logs, "LOGS", tmp_path / "logs")
    command = [sys.executable, "-c",
               "import sys; print('normal'); print('warning', file=sys.stderr); sys.exit(7)"]
    assert local_logs.run_logged("test-client", command) == 7
    assert local_logs.run_logged("test-client", command) == 7
    output = capfd.readouterr().out
    assert output.count("normal") == output.count("warning") == 2
    files = list(local_logs.LOGS.glob("test-client-*.log"))
    assert len(files) == 2
    assert all(b"normal" in file.read_bytes() and b"warning" in file.read_bytes()
               for file in files)
    assert all(file.stat().st_mode & 0o077 == 0 for file in files)


def test_rotation_bounds_files_and_does_not_remove_other_files(tmp_path, monkeypatch, capfd):
    monkeypatch.setattr(local_logs, "ROOT", tmp_path)
    monkeypatch.setattr(local_logs, "LOGS", tmp_path / "logs")
    monkeypatch.setattr(local_logs, "CHUNK_SIZE", 32)
    monkeypatch.setattr(local_logs, "KEEP", 3)
    local_logs.LOGS.mkdir(mode=0o700)
    other = local_logs.LOGS / "notes.txt"
    other.write_text("keep")
    command = [sys.executable, "-c", "print('x' * 255)"]
    assert local_logs.run_logged("test-client", command) == 0
    assert capfd.readouterr().out.strip() == "x" * 255
    files = list(local_logs.LOGS.glob("test-client-*.log"))
    assert len(files) == 3
    assert all(file.stat().st_size <= 32 for file in files)
    assert other.read_text() == "keep"


def test_server_debug_is_only_on_local_command():
    assert local_logs.COMMANDS["server"][-1] == "--log"
    assert local_logs.COMMANDS["client"][1] == "--verbose"
    assert local_logs.COMMANDS["test-client"][1] == "--verbose"
    assert "--log" not in ["target/debug/server", "run"]


def test_git_excludes_logs():
    result = subprocess.run(["git", "check-ignore", "logs/example.log"],
                            cwd=ROOT, capture_output=True, text=True)
    assert result.returncode == 0
