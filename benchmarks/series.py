"""Run signed A/B fixtures serially with alternating order and fresh processes."""
import argparse
import subprocess
import sys
import time
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("mode", choices=["short", "startup", "resources", "lifecycle"])
parser.add_argument("pre", type=Path)
parser.add_argument("fast", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)


def run(backend, label):
    subprocess.run([sys.executable, "-B", Path(__file__).with_name("run.py"),
                    getattr(args, backend), args.mode, args.output / f"{backend}-{label}.jsonl"], check=True)


if args.mode in ("short", "startup"):
    for backend in ("pre", "fast"):
        run(backend, f"{args.mode}-warmup")
    for trial in range(1, 6):
        for backend in (("pre", "fast") if trial % 2 else ("fast", "pre")):
            if args.mode == "startup":
                time.sleep(5)
                run(backend, f"startup-idle-{trial}")
                run(backend, f"startup-relaunch-{trial}")
            else:
                run(backend, f"short-{trial}")
else:
    for backend in ("pre", "fast"):
        run(backend, args.mode)
