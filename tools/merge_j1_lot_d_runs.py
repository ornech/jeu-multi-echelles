#!/usr/bin/env python3
"""Merge per-scenario native D4 calibration runs into the Lot D report set."""

import argparse
import csv
import json
from pathlib import Path


def copy_csv(runs: list[Path], filename: str, output: Path) -> int:
    target = output / filename
    count = 0
    with target.open("w", newline="", encoding="utf-8") as destination:
        writer = None
        for run in runs:
            with (run / filename).open(newline="", encoding="utf-8") as source:
                reader = csv.DictReader(source)
                if writer is None:
                    writer = csv.DictWriter(destination, fieldnames=reader.fieldnames)
                    writer.writeheader()
                elif reader.fieldnames != writer.fieldnames:
                    raise ValueError(f"CSV schema differs in {run / filename}")
                for row in reader:
                    writer.writerow(row)
                    count += 1
    return count


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--lot-d-bis", action="store_true", help="merge J1 Lot D bis outputs")
    args = parser.parse_args()
    prefix = "lot-d-bis" if args.lot_d_bis else "lot-d"
    runs_dir = args.root / "runs"
    result_name = f"{prefix}-results.json"
    runs = sorted(path for path in runs_dir.iterdir() if (path / result_name).is_file())
    if not runs:
        raise SystemExit(f"no per-scenario {prefix} runs under {runs_dir}")
    metadata = [
        json.loads((run / result_name).read_text(encoding="utf-8"))
        for run in runs
    ]
    scenario_ids = {
        item["scenario_id"]
        for result in metadata
        for item in result.get("runs", [])
    }
    if len(scenario_ids) != len(runs):
        raise SystemExit("expected exactly one distinct scenario in each run directory")
    summary_count = copy_csv(runs, f"{prefix}-summary.csv", args.root)
    sample_count = copy_csv(runs, f"{prefix}-samples.csv", args.root)
    combined = dict(metadata[0])
    combined["scenario_count"] = len(scenario_ids)
    combined["runs"] = [item for result in metadata for item in result.get("runs", [])]
    combined["run_directories"] = [str(run.relative_to(args.root)) for run in runs]
    (args.root / result_name).write_text(
        json.dumps(combined, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(
        f"merged {len(scenario_ids)} scenarios: {summary_count} summary rows, "
        f"{sample_count} samples"
    )


if __name__ == "__main__":
    main()
