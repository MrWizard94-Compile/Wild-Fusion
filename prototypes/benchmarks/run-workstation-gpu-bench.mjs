#!/usr/bin/env node
/**
 * Wild Fusion — Cross-Platform `PA-03` GPU Benchmark Runner (`prototypes/benchmarks/run-workstation-gpu-bench.mjs`)
 *
 * Default mode (Director hardware GPU workstation, e.g. `MrWizard94` GTX 1660 Ti):
 *   - Fails closed if `wf-gpu-bench` detects a CPU/software rasterizer (`llvmpipe`, `lavapipe`, `swiftshader`,
 *     `Microsoft Basic Render Driver`).
 *   - Renders all 4 scenes at `1920x1080` (`wilderness_terrace`, `dense_factory_100`, `dense_factory_500`,
 *     `dense_factory_1000`) with 15 warmup + 60 measured frames each.
 *   - Writes `prototypes/benchmarks/gpu-bench-workstation-receipt.v1.0.json` and
 *     `prototypes/benchmarks/gpu-bench-workstation-preview.png`.
 *
 * `--smoke-software` mode (headless Linux cloud VM smoke test ONLY):
 *   - Uses 4 warmup + 8 measured frames per scene.
 *   - ALWAYS stamps `renderer_class: "vm_software_rasterizer"` and `hardware_gpu_verified: false`.
 *   - Writes `prototypes/benchmarks/gpu-bench-vm-smoke.v1.0.json` and `prototypes/benchmarks/gpu-bench-vm-smoke.png`.
 */
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '../..');
const BENCH_DIR = path.join(ROOT, 'prototypes/benchmarks');
const CARGO_TOML = path.join(BENCH_DIR, 'wf-gpu-bench/Cargo.toml');
const ASSETS_DIR = path.join(ROOT, 'prototypes/assets/exports');
const SCENES = ['wilderness_terrace', 'dense_factory_100', 'dense_factory_500', 'dense_factory_1000'];

const args = process.argv.slice(2);
const smokeSoftware = args.includes('--smoke-software');
const offline = args.includes('--offline');
const targetDirFlag = args.find(a => a.startsWith('--target-dir='));
const targetDir = targetDirFlag
  ? targetDirFlag.slice('--target-dir='.length)
  : process.env.WF_GPU_TARGET_DIR || path.join(os.tmpdir(), 'wf-bevy-client-cache');

const outJson = path.join(
  BENCH_DIR,
  smokeSoftware ? 'gpu-bench-vm-smoke.v1.0.json' : 'gpu-bench-workstation-receipt.v1.0.json',
);
const outPng = path.join(
  BENCH_DIR,
  smokeSoftware ? 'gpu-bench-vm-smoke.png' : 'gpu-bench-workstation-preview.png',
);

function buildEnv() {
  const env = { ...process.env, CARGO_TARGET_DIR: targetDir };
  if (offline) env.CARGO_NET_OFFLINE = 'true';
  return env;
}

function sha256File(p) {
  return createHash('sha256').update(fs.readFileSync(p)).digest('hex');
}

function main() {
  fs.mkdirSync(targetDir, { recursive: true });
  const env = buildEnv();
  const buildArgs = ['build', '--release', '--manifest-path', CARGO_TOML, '--locked'];
  if (offline) buildArgs.splice(2, 0, '--offline');

  const binExt = process.platform === 'win32' ? '.exe' : '';
  const binPath = path.join(targetDir, 'release', `wf-gpu-bench${binExt}`);

  if (!args.includes('--skip-build') || !fs.existsSync(binPath)) {
    const b = spawnSync('cargo', buildArgs, { env, stdio: 'inherit', timeout: 1200000 });
    if (b.status !== 0) {
      throw new Error(`wf_gpu_bench_build_failed:status=${b.status}`);
    }
  }

  const warmup = smokeSoftware ? 4 : 15;
  const frames = smokeSoftware ? 8 : 60;
  const results = [];

  for (let i = 0; i < SCENES.length; i++) {
    const scene = SCENES[i];
    const tmpJson = path.join(targetDir, `${scene}.json`);
    const cliArgs = [
      `--assets-dir=${ASSETS_DIR}`,
      `--scene=${scene}`,
      '--width=1920',
      '--height=1080',
      `--warmup=${warmup}`,
      `--frames=${frames}`,
      `--out=${tmpJson}`,
    ];
    if (smokeSoftware) cliArgs.push('--smoke-software');
    if (scene === 'dense_factory_100') cliArgs.push(`--screenshot=${outPng}`);

    const r = spawnSync(binPath, cliArgs, { env, encoding: 'utf8', timeout: 300000 });
    if (r.status !== 0) {
      console.error(r.stdout || '');
      console.error(r.stderr || '');
      throw new Error(`wf_gpu_bench_scene_failed:${scene}:status=${r.status}`);
    }
    const parsed = JSON.parse(fs.readFileSync(tmpJson, 'utf8'));
    results.push(parsed);
  }

  const first = results[0];
  const anySoftware = results.some(r => r.renderer_class === 'vm_software_rasterizer' || r.device_type === 'Cpu');
  if (!smokeSoftware && anySoftware) {
    throw new Error('PA03_SOFTWARE_RASTERIZER_REJECTED_IN_HARDWARE_MODE');
  }

  const core = {
    schema_version: '1.0',
    tool: 'prototypes/benchmarks/run-workstation-gpu-bench.mjs',
    timestamp_utc: new Date().toISOString(),
    host: {
      hostname: os.hostname(),
      platform: process.platform,
      arch: process.arch,
      cpus: os.cpus().length,
      ram_gib: Math.round((os.totalmem() / (1024 ** 3)) * 100) / 100,
    },
    adapter: {
      name: first.adapter_name,
      device_type: first.device_type,
      backend: first.backend,
      driver: first.driver,
      driver_info: first.driver_info,
    },
    renderer_class: smokeSoftware ? 'vm_software_rasterizer' : 'hardware_discrete_or_integrated_gpu',
    hardware_gpu_verified: !smokeSoftware && !anySoftware,
    smoke_software_mode: smokeSoftware,
    resolution: '1920x1080',
    scenes: results,
    screenshot_path: path.relative(ROOT, outPng).replace(/\\/g, '/'),
    screenshot_sha256: fs.existsSync(outPng) ? sha256File(outPng) : null,
    external_spend_usd: 0,
  };
  const digest = createHash('sha256').update(JSON.stringify(core)).digest('hex');
  const receipt = { ...core, receipt_sha256: digest };
  fs.writeFileSync(outJson, JSON.stringify(receipt, null, 2) + '\n');
  console.log(JSON.stringify({ status: 'PASS', out: outJson, renderer_class: receipt.renderer_class, hardware_gpu_verified: receipt.hardware_gpu_verified, adapter: receipt.adapter.name, receipt_sha256: digest }, null, 2));
}

main();
