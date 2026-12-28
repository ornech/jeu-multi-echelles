"""Create an isolated, verifiable prefix of a saved run for diagnosis.

Usage: python3 tools/rewind_run_copy.py SOURCE.json TARGET_DIR TICK
The source is never changed. TARGET_DIR must exist and contain no current.json.
"""

import json
import sys
from pathlib import Path


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit("usage: rewind_run_copy.py SOURCE.json TARGET_DIR TICK")
    source = Path(sys.argv[1]).resolve(strict=True)
    target_dir = Path(sys.argv[2]).resolve(strict=True)
    tick = int(sys.argv[3])
    target = target_dir / "current.json"
    if not target_dir.is_dir() or target.exists() or source == target:
        raise SystemExit("target must be an existing directory without current.json")
    saved = json.loads(source.read_text())
    facts = saved["facts"]
    cut = next((i for i, raw in enumerate(facts) if json.loads(raw)["tick"] > tick), len(facts))
    if cut == len(facts) or cut == 0:
        raise SystemExit("target tick must leave a nonempty proper fact prefix")
    first_removed = json.loads(facts[cut])
    last_kept = json.loads(facts[cut - 1])
    if last_kept["tick"] > tick or first_removed["tick"] <= tick:
        raise SystemExit("facts are not ordered by tick")
    saved["head"] = first_removed["prev_hash"]
    saved["facts"] = facts[:cut]
    saved["clean_tick"] = tick
    # Exclusive creation prevents accidental replacement of any existing save.
    with target.open("x") as output:
        json.dump(saved, output, separators=(",", ":"))
    print(f"copy={target} kept={cut} removed={len(facts)-cut} tick={tick}")


if __name__ == "__main__":
    main()
