"""Sample only a host and WebKit services registered in its launchd domain."""

import argparse
import json
import re
import subprocess
import time
from pathlib import Path


def service_pids(host):
    domain = subprocess.run(["launchctl", "print", f"pid/{host}"], capture_output=True, text=True)
    return {int(pid): role for pid, role in re.findall(
        r"^\s*([1-9]\d*)\s+\S+\s+com\.apple\.WebKit\.(WebContent|Networking|GPU)(?:\.\S+)?$",
        domain.stdout, re.MULTILINE)}


def sample(host, known):
    known.update(service_pids(host))
    roles = {host: "host", **known}
    table = subprocess.run(["ps", "-p", ",".join(map(str, roles)), "-o", "pid=,rss=,%cpu=,comm="],
                           capture_output=True, text=True)
    rows = []
    for line in table.stdout.splitlines():
        pid, rss, cpu, command = line.split(maxsplit=3)
        role = roles[int(pid)]
        expected = "opensolo-studio" if role == "host" else f"com.apple.WebKit.{role}"
        if Path(command).name == expected:
            rows.append({"pid": int(pid), "role": role, "rss_kib": int(rss), "cpu_pct": float(cpu)})
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", type=int)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    known = {}
    start = time.monotonic()
    with args.output.open("x") as out:
        def tick():
            rows = sample(args.host, known)
            out.write(json.dumps([round(time.monotonic() - start, 3), "processes", rows],
                                 separators=(",", ":")) + "\n")
            out.flush()
            return any(row["role"] == "host" for row in rows)

        while tick():
            if time.monotonic() - start > 1950:
                raise SystemExit("soak sampler timed out")
            time.sleep(30)
        time.sleep(5)
        tick()
