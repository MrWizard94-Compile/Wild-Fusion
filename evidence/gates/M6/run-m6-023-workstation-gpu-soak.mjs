#!/usr/bin/env node
/**
 * Wild Fusion — Milestone M6 (M6-023 / PA-03) Reference Workstation Hardware GPU Soak Runner
 * MUST execute natively on Windows reference workstation `MrWizard94` (`NVIDIA GeForce GTX 1660 Ti`).
 * Runs 3 x 600s (configurable via --duration-secs=600) at 1920x1080 across `m6_workshop` and `m6_wilderness`,
 * verifying real DiscreteGpu GTX 1660 Ti adapter, synchronized GPU queue completion, non-blank PNG captures,
 * and M6-023 thresholds (`p95 <= 16.7 ms`, `p99 <= 33.3 ms`).
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const gateDir = path.join(root, 'evidence/gates/M6');
const crate = path.join(gateDir, 'wf-m6-client-bench');
const assets = path.join(root, 'assets/M6/exports');
const target = process.env.CARGO_TARGET_DIR;
if (!target || !path.isAbsolute(target)) throw Error('PA03_REQUIRES_ISOLATED_ABSOLUTE_CARGO_TARGET_DIR');
if (process.platform !== 'win32') throw Error('PA03_REQUIRES_WINDOWS_WORKSTATION');

let durationSecs = 600;
let runsPerScene = 3;
for (const arg of process.argv.slice(2)) {
  if (arg.startsWith('--duration-secs=')) durationSecs = Number(arg.split('=')[1]);
  if (arg.startsWith('--runs=')) runsPerScene = Number(arg.split('=')[1]);
}
if (!Number.isInteger(durationSecs) || durationSecs < 10 || !Number.isInteger(runsPerScene) || runsPerScene < 1) {
  throw Error('INVALID_SOAK_PARAMS');
}

const outDir = path.join(gateDir, 'm6-023-workstation-runs');
fs.mkdirSync(outDir, { recursive: true });
const hash = (p) => createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const run = (cmd, argv, timeout) => {
  const res = spawnSync(cmd, argv, { cwd: root, encoding: 'utf8', timeout, maxBuffer: 32 * 1024 * 1024, env: process.env });
  if (res.error || res.status !== 0) {
    throw Error(JSON.stringify({ cmd, argv, status: res.status, error: res.error?.message, stderr: res.stderr, stdout: res.stdout }));
  }
  return res;
};

console.log(`[M6-023] Building locked Bevy 0.20.1 wf-m6-client-bench (release)...`);
const build = run('cargo', ['build', '--release', '--locked', '--manifest-path', path.join(crate, 'Cargo.toml'), '-j', '4'], 3_600_000);
fs.writeFileSync(path.join(outDir, 'build.log'), build.stdout + build.stderr);
const bin = path.join(target, 'release', 'wf-m6-client-bench.exe');
const buildHash = hash(bin);

const scenes = ['m6_workshop', 'm6_wilderness'];
const runs = [];
for (const scene of scenes) {
  for (let r = 1; r <= runsPerScene; r++) {
    console.log(`[M6-023] Running ${scene} run ${r}/${runsPerScene} (${durationSecs}s @ 1920x1080 on GTX 1660 Ti)...`);
    const jsonPath = path.join(outDir, `${scene}_run${r}.json`);
    const pngPath = path.join(outDir, `${scene}_run${r}.png`);
    const argv = [
      `--assets-dir=${assets}`,
      `--scene=${scene}`,
      '--width=1920',
      '--height=1080',
      '--warmup=30',
      `--duration-secs=${durationSecs}`,
      `--run-index=${r}`,
      `--out=${jsonPath}`,
      `--screenshot=${pngPath}`,
    ];
    const execRes = run(bin, argv, (durationSecs + 180) * 1000);
    fs.writeFileSync(path.join(outDir, `${scene}_run${r}.log`), execRes.stdout + execRes.stderr);
    const j = JSON.parse(fs.readFileSync(jsonPath, 'utf8'));
    if (
      j.status !== 'ok' ||
      !j.hardware_gpu_verified ||
      j.device_type !== 'DiscreteGpu' ||
      !j.adapter_name.includes('GTX 1660 Ti') ||
      !j.synchronized_gpu_frames ||
      !j.preflight_nonblank ||
      !j.screenshot_saved ||
      j.unique_colors_sampled <= 15 ||
      j.screenshot_sha256 !== hash(pngPath) ||
      j.width !== 1920 ||
      j.height !== 1080
    ) {
      throw Error(`M6_023_INVALID_RUN:${scene}:run${r}`);
    }
    runs.push({ ...j, raw_json_sha256: hash(jsonPath) });
  }
}

const worstP95 = Math.max(...runs.map((r) => r.p95_ms));
const worstP99 = Math.max(...runs.map((r) => r.p99_ms));
const core = {
  schema_version: '1.0',
  milestone: 'M6',
  case_id: 'M6-023',
  status: 'measured_hardware_gpu',
  baseline_sha: run('git', ['rev-parse', 'HEAD'], 10_000).stdout.trim(),
  timestamp_utc: new Date().toISOString(),
  hostname: os.hostname(),
  platform: process.platform,
  arch: process.arch,
  cpu_count: os.cpus().length,
  ram_gib: Math.round(os.totalmem() / 2 ** 30),
  rustc: run('rustc', ['--version'], 10_000).stdout.trim(),
  node: process.version,
  binary_sha256: buildHash,
  adapter: runs[0].adapter_name,
  backend: runs[0].backend,
  driver: runs[0].driver,
  hardware_gpu_verified: true,
  duration_secs_per_run: durationSecs,
  runs_per_scene: runsPerScene,
  worst_p95_ms: worstP95,
  worst_p99_ms: worstP99,
  thresholds_passed: worstP95 <= 16.7 && worstP99 <= 33.3,
  external_spend_usd: 0,
  runs,
};
const receipt = {
  ...core,
  receipt_sha256: createHash('sha256').update(JSON.stringify(core)).digest('hex'),
};
const receiptPath = path.join(gateDir, 'm6-023-workstation-gpu-receipt.v1.0.json');
fs.writeFileSync(receiptPath, `${JSON.stringify(receipt, null, 2)}\n`);
console.log(JSON.stringify({
  status: 'M6_023_MEASURED',
  adapter: receipt.adapter,
  worst_p95_ms: receipt.worst_p95_ms,
  worst_p99_ms: receipt.worst_p99_ms,
  thresholds_passed: receipt.thresholds_passed,
  receipt_path: 'evidence/gates/M6/m6-023-workstation-gpu-receipt.v1.0.json',
  receipt_sha256: receipt.receipt_sha256,
}, null, 2));
