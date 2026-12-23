#!/usr/bin/env python3
"""Forward-only runtime regression on Windows/Linux, not an M5 gate acceptance."""
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[2]
RUST = "1.97.1"
MANIFESTS = [
    "prototypes/content/wf-content-core",
    "prototypes/authority/wf-authority-core",
    "prototypes/industry/wf-industry-core",
    "prototypes/power/wf-power-core",
    "prototypes/world/wf-world-core",
    "prototypes/persistence/wf-persistence-core",
    "prototypes/handoff/wf-handoff-core",
    "evidence/gates/M3/wf-m3-integration",
    "evidence/gates/M4/wf-m4-integration",
    "production/hardening/wf-domain-hardened",
    "prototypes/benchmarks/wf-perf-bench",
]
BASELINE = ROOT / "production/hardening/gap-closure-report.v1.0.json"
CATALOG = ROOT / "prototypes/content/fp-catalog.v1.0.json"
HARDENED = ROOT / MANIFESTS[-2] / "Cargo.toml"


def require(condition, label):
    if not condition:
        raise RuntimeError(label)


def run(*args, env=None, capture=False, timeout=300):
    print("RUN:", " ".join(map(str, args)), flush=True)
    result = subprocess.run(
        list(map(str, args)), cwd=ROOT, env=env, check=True,
        timeout=timeout, text=True, stdout=subprocess.PIPE if capture else None,
    )
    if capture:
        print(result.stdout, flush=True)
    return result.stdout


def crash_recover(binary, root, expected):
    point = expected["crash_point"]
    state = root / point
    state.mkdir()
    cmd = [str(binary), "crash-escrow", str(state), point, "--block"]
    marker = queue.Queue()
    with subprocess.Popen(cmd, cwd=ROOT, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          text=True) as child:
        def consume():
            for line in child.stdout:
                print("CHILD:", line.rstrip(), flush=True)
                if line.strip() == "KILL_NOW":
                    marker.put(True)
            marker.put(False)

        reader = threading.Thread(target=consume, daemon=True)
        reader.start()
        try:
            require(marker.get(timeout=30) is True, point + ": no crash marker")
            require(child.poll() is None, point + ": child exited before kill")
            child.kill()
            code = child.wait(timeout=15)
            require(code != 0, point + ": child not terminated")
            print("FORCED_PROCESS_TERMINATION:", point, code, flush=True)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait(timeout=15)
            reader.join(timeout=5)
    results = [json.loads(run(binary, "recover-escrow", state, "20", capture=True))
               for _ in range(2)]
    first, second = results
    for row in results:
        for key in ("final_state", "source_qty", "dest_qty", "escrow_qty",
                    "total_items", "conserved", "orphaned_escrow",
                    "double_settlement", "state_sha256"):
            require(row[key] == expected[key], f"{point}: {key} differs")
    # The first recovery appends exactly one terminal settlement/abort frame.
    require(first["wal_frames_verified"] == expected["wal_frames_verified"],
            point + ": first WAL frame count")
    require(second["wal_frames_verified"] == expected["wal_frames_verified"] + 1,
            point + ": terminal WAL frame count")
    require(first["wal_frames_replayed"] == expected["first_recover_replayed"],
            point + ": first replay count")
    require(second["wal_frames_replayed"] == 0, point + ": non-idempotent recovery")


def main():
    historical = json.loads(BASELINE.read_text(encoding="utf-8"))
    require(historical["phase"] == "GAP-CLOSURE-M4", "wrong reference")
    with tempfile.TemporaryDirectory(prefix="wild-fusion-runtime-") as tmp:
        work = Path(tmp)
        # Override inherited target and flags to avoid stale/shared build artifacts.
        env = dict(os.environ, CARGO_TARGET_DIR=str(work / "target"),
                   RUSTFLAGS="-D warnings")
        run("rustc", "+" + RUST, "-Vv", env=env)
        for crate in MANIFESTS:
            manifest = ROOT / crate / "Cargo.toml"
            require(manifest.with_name("Cargo.lock").is_file(), f"missing lock: {crate}")
            run("cargo", "+" + RUST, "test", "--locked", "--manifest-path", manifest,
                env=env, timeout=600)
        run("cargo", "+" + RUST, "build", "--locked", "--manifest-path", HARDENED,
            "--bin", "hardened_cli", env=env, timeout=600)
        binary = work / "target" / "debug" / ("hardened_cli.exe" if os.name == "nt" else "hardened_cli")
        require(binary.is_file(), "fresh binary missing")
        coupled = json.loads(run(binary, "coupled", CATALOG, work / "coupled", capture=True))
        require(coupled == historical["coupled_seven_crate_chain"], "coupled runtime report mismatch")
        for item in historical["sigkill_escrow_probes"]:
            crash_recover(binary, work, item)
        require(len(historical["sigkill_escrow_probes"]) == 3, "crash oracle inventory changed")
        for command, key, arguments in [
            ("authority-probe", "authority_probe", [work / "authority"]),
            ("dormant-compare", "dormant_comparison", []),
            ("terrain-cap-probe", "terrain_cap_probe", []),
        ]:
            observed = json.loads(run(binary, command, *arguments, capture=True))
            require(observed == historical[key], f"{command}: reference mismatch")
    print(json.dumps({"status": "PASS", "platform": sys.platform,
                      "locked_manifests": len(MANIFESTS), "crash_recovery_probes": 3,
                      "scope": "domain regression, not playable or architecture acceptance"}))


if __name__ == "__main__":
    main()
