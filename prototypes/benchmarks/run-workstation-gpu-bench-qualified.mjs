#!/usr/bin/env node
// PA-03 v1.1: preserve the historical AP-501-01 benchmark; qualify the actual
// GTX 1660 Ti with asset preflight, serial GPU completion and all four captures.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const bench = path.join(root, 'prototypes/benchmarks');
const crate = path.join(bench, 'wf-gpu-bench-qualified');
const assets = path.join(root, 'prototypes/assets/exports');
const target = process.env.CARGO_TARGET_DIR;
if (!target || !path.isAbsolute(target)) throw Error('PA03_REQUIRES_ISOLATED_ABSOLUTE_CARGO_TARGET_DIR');
if (process.platform !== 'win32') throw Error('PA03_REQUIRES_WINDOWS_WORKSTATION');
const out = path.join(bench, 'gpu-bench-workstation-v1.1');
fs.mkdirSync(out, { recursive: false });
const hash = p => createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const run = (cmd, argv, timeout) => {
  const result = spawnSync(cmd, argv, { cwd: root, encoding: 'utf8', timeout, maxBuffer: 16 * 1024 * 1024, env: process.env });
  if (result.error || result.status !== 0) throw Error(JSON.stringify({cmd, argv, status:result.status, error:result.error?.message, stderr:result.stderr, stdout:result.stdout}));
  return result;
};
const build = run('cargo', ['build','--release','--offline','--locked','--manifest-path',path.join(crate,'Cargo.toml'),'-j','4'], 3600000);
fs.writeFileSync(path.join(out,'build.log'),build.stdout+build.stderr);
const bin = path.join(target, 'release', 'wf-gpu-bench-qualified.exe');
const buildHash = hash(bin);
const scenarios = ['wilderness_terrace','dense_factory_100','dense_factory_500','dense_factory_1000'];
const results = [];
for (const scene of scenarios) {
  const json = path.join(out, scene+'.json'), png = path.join(out, scene+'.png');
  const args = ['--assets-dir='+assets,'--scene='+scene,'--width=1920','--height=1080','--warmup=15','--frames=60','--out='+json,'--screenshot='+png];
  const r = run(bin,args,300000);
  fs.writeFileSync(path.join(out,scene+'.log'),r.stdout+r.stderr);
  const j = JSON.parse(fs.readFileSync(json,'utf8'));
  if (j.schema_version !== '1.1' || j.scene !== scene || j.status !== 'ok' ||
      !j.hardware_gpu_verified || j.device_type !== 'DiscreteGpu' || !j.adapter_name.includes('GTX 1660 Ti') ||
      j.timing_method !== 'serial_frame_wall_clock_with_gpu_queue_completion' || !j.synchronized_gpu_frames ||
      !j.preflight_nonblank || !j.screenshot_saved || j.unique_colors_sampled <= 15 || j.screenshot_sha256 !== hash(png) ||
      j.width !== 1920 || j.height !== 1080 || j.warmup_frames !== 15 || j.measured_frames !== 60 ||
      !Array.isArray(j.frame_times_ms) || j.frame_times_ms.length !== 60 || j.frame_times_ms.some(v=>!Number.isFinite(v)||v<=0)) throw Error('PA03_INVALID_SCENE:'+scene);
  const sorted = [...j.frame_times_ms].sort((a,b)=>a-b);
  const pct = p=>Math.round(sorted[Math.ceil(p*sorted.length)-1]*1000)/1000;
  if (pct(.5)!==j.p50_ms || pct(.95)!==j.p95_ms || pct(.99)!==j.p99_ms || pct(1)!==j.max_ms) throw Error('PA03_PERCENTILES_MISMATCH:'+scene);
  results.push({...j, raw_json_sha256:hash(json)});
}
if (results.some(x=>x.adapter_name!==results[0].adapter_name || x.backend!==results[0].backend || x.driver!==results[0].driver)) throw Error('PA03_ADAPTER_CHANGED');
const sourcePaths = ['prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.toml','prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.lock','prototypes/benchmarks/wf-gpu-bench-qualified/src/main.rs','prototypes/benchmarks/run-workstation-gpu-bench-qualified.mjs', ...['machine_smelter.glb','modular_bay.glb','worker_rig.glb'].map(x=>'prototypes/assets/exports/'+x)];
const core = {schema_version:'1.1',status:'measured',baseline_sha:run('git',['rev-parse','HEAD'],10000).stdout.trim(),constitution_sha:'6c4995cc6e5c786c3df5f0835832c4bac46f7868',
  timestamp_utc:new Date().toISOString(),platform:process.platform,arch:process.arch,cpu_count:os.cpus().length,ram_gib:Math.round(os.totalmem()/2**30),rustc:run('rustc',['--version'],10000).stdout.trim(),node:process.version,
  source_sha256:Object.fromEntries(sourcePaths.map(x=>[x,hash(path.join(root,x))])),binary_sha256:buildHash,adapter:results[0].adapter_name,backend:results[0].backend,hardware_gpu_verified:true,
  timing_method:'serial_frame_wall_clock_with_gpu_queue_completion',scope:'Headless offscreen rendering with disabled shadows and AA, proxy machines; not final gameplay or GPU-only timestamp',external_spend_usd:0,scenes:results};
const receipt = {...core,receipt_sha256:createHash('sha256').update(JSON.stringify(core)).digest('hex')};
fs.writeFileSync(path.join(out,'receipt.v1.1.json'),JSON.stringify(receipt,null,2)+'\n');
console.log(JSON.stringify({status:'MEASURED',adapter:receipt.adapter,scenes:results.map(({scene,p50_ms,p95_ms,p99_ms,max_ms})=>({scene,p50_ms,p95_ms,p99_ms,max_ms})),receipt_sha256:receipt.receipt_sha256},null,2));
