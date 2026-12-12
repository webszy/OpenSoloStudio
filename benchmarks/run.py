"""Run a signed measurement bundle and write timestamped JSON Lines."""

import argparse
import json
import os
from pathlib import Path
import queue
import socket
import subprocess
import tempfile
import threading
import time
from resources import sample


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("bundle", type=Path)
parser.add_argument("mode", choices=["soak", "startup", "short", "lifecycle", "resources", "policy", "offline", "gpu", "snapshot"])
parser.add_argument("output", type=Path)
args = parser.parse_args()
binary = args.bundle.resolve() / "Contents/MacOS/opensolo-studio"
subprocess.run(["codesign", "--verify", "--strict", args.bundle], check=True)
start = time.monotonic()


def write(kind, value):
    elapsed = round(time.monotonic() - start, 4)
    output.write(json.dumps([elapsed, kind, value], separators=(",", ":")) + "\n")
    output.flush()


def read_events(process, events):
    for line in process.stderr:
        if line.startswith("OSSBENCH "):
            event = json.loads(line[len("OSSBENCH "):])
            events.put((event["kind"], event["value"]))
        elif line.strip() in ("webview: created", "webview: released"):
            events.put(("webview", line.strip().split()[-1]))
        elif line.strip() in ("hybrid: Connected", "hybrid: Connecting", "hybrid: Loading"):
            events.put(("connection", line.strip().split()[-1]))
        elif "panicked at" in line:
            events.put(("panic", True))
    events.put(("eof", None))


def host_sample(pid):
    sample = subprocess.run(["ps", "-p", str(pid), "-o", "rss=,%cpu="],
                            capture_output=True, text=True, check=False)
    if sample.returncode == 0 and sample.stdout.strip():
        rss, cpu = sample.stdout.split()
        write("host", {"rss_kib": int(rss), "cpu_pct": float(cpu)})


with args.output.open("x") as output, tempfile.TemporaryDirectory() as temp:
    canary = Path(temp) / "benchmark-canary"
    canary.write_bytes(b"OpenSoloStudio external read control\n")
    env = dict(os.environ, OSS_BENCH_CANARY=str(canary))
    if args.mode == "offline":
        proxy = socket.socket()
        proxy.bind(("127.0.0.1", 0))
        proxy.listen()
        env["OSS_BENCH_OFFLINE_PORT"] = str(proxy.getsockname()[1])
        refusals = []

        def refuse_connections():
            while True:
                conn, _ = proxy.accept()
                conn.close()
                refusals.append(1)

        threading.Thread(target=refuse_connections, daemon=True).start()
    events = queue.Queue()
    start = time.monotonic()
    image = args.output.with_suffix(".png").open("xb") if args.mode == "snapshot" else None
    with subprocess.Popen([binary, args.mode], env=env, stderr=subprocess.PIPE,
                          text=True, stdout=image or subprocess.DEVNULL) as process:
        threading.Thread(target=read_events, args=(process, events), daemon=True).start()
        timeout = {"soak": 1900, "short": 120, "lifecycle": 300, "resources": 180}.get(args.mode, 90)
        interval = 30 if args.mode == "soak" else 1
        next_sample = start
        finish = None
        known = {}
        try:
            while time.monotonic() - start < timeout:
                now = time.monotonic()
                if args.mode != "startup" and now >= next_sample:
                    if args.mode in ("resources", "soak", "lifecycle"):
                        write("processes", sample(process.pid, known))
                    else:
                        host_sample(process.pid)
                    next_sample = now + interval
                try:
                    kind, value = events.get(timeout=0.2)
                except queue.Empty:
                    continue
                if kind == "eof":
                    break
                write(kind, value)
                if kind == "finish":
                    finish = value
            else:
                write("timeout", timeout)
        finally:
            if process.poll() is None:
                try:
                    process.wait(timeout=2)
                except subprocess.TimeoutExpired:
                    process.terminate()
                    try:
                        process.wait(timeout=3)
                    except subprocess.TimeoutExpired:
                        process.kill()
        write("exit", process.wait())
        if image:
            image.close()
        if args.mode == "offline":
            write("refused_proxy_connections", len(refusals))
        if known:
            for delay in (1, 4):
                time.sleep(delay)
                write("after_exit", sample(process.pid, known))
        if process.returncode or finish is None or finish["error"] is not None:
            raise SystemExit(f"Benchmark failed; see {args.output}")
