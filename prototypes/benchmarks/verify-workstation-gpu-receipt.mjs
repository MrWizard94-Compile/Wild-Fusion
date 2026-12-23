#!/usr/bin/env node
// Read-only verifier for the PA-03 v1.1 GTX 1660 Ti receipt.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const out = path.join(root,'prototypes/benchmarks/gpu-bench-workstation-v1.1');
const names = ['wilderness_terrace','dense_factory_100','dense_factory_500','dense_factory_1000'];
const sha = data=>createHash('sha256').update(data).digest('hex');
const fileSha = file=>sha(fs.readFileSync(file));
const read = file=>JSON.parse(fs.readFileSync(file,'utf8'));
const receipt=read(path.join(out,'receipt.v1.1.json'));
const files=['prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.toml','prototypes/benchmarks/wf-gpu-bench-qualified/Cargo.lock','prototypes/benchmarks/wf-gpu-bench-qualified/src/main.rs','prototypes/benchmarks/run-workstation-gpu-bench-qualified.mjs','prototypes/assets/exports/machine_smelter.glb','prototypes/assets/exports/modular_bay.glb','prototypes/assets/exports/worker_rig.glb'];
function verify(r) {
  const {receipt_sha256,...core}=r;
  assert.equal(sha(JSON.stringify(core)),receipt_sha256,'receipt digest');
  assert.equal(r.schema_version,'1.1');
  assert.equal(r.status,'measured');
  assert.equal(r.platform,'win32');
  assert.equal(r.hardware_gpu_verified,true);
  assert.match(r.adapter,/GTX 1660 Ti/);
  assert.equal(r.external_spend_usd,0);
  assert.equal(r.timing_method,'serial_frame_wall_clock_with_gpu_queue_completion');
  assert.deepEqual(Object.keys(r.source_sha256).sort(),[...files].sort());
  for(const f of files) assert.equal(fileSha(path.join(root,f)),r.source_sha256[f],f);
  assert.match(r.binary_sha256,/^[0-9a-f]{64}$/);
  assert.deepEqual(r.scenes.map(s=>s.scene),names);
  for(const s of r.scenes){
    const raw=path.join(out,s.scene+'.json'), png=path.join(out,s.scene+'.png');
    const {raw_json_sha256,...j}=s;
    assert.equal(fileSha(raw),raw_json_sha256,'raw JSON digest');
    assert.deepEqual(read(raw),j,'raw scene equality');
    assert.equal(s.hardware_gpu_verified,true);
    assert.equal(s.device_type,'DiscreteGpu');
    assert.equal(s.adapter_name,r.adapter);
    assert.equal(s.backend,r.backend);
    assert.equal(s.preflight_nonblank,true);
    assert.equal(s.synchronized_gpu_frames,true);
    assert.equal(s.timing_method,r.timing_method);
    assert.equal(s.width,1920); assert.equal(s.height,1080);
    assert.equal(s.warmup_frames,15); assert.equal(s.measured_frames,60);
    assert.equal(s.frame_times_ms.length,60);
    assert(s.frame_times_ms.every(x=>Number.isFinite(x)&&x>0));
    const sorted=[...s.frame_times_ms].sort((a,b)=>a-b);
    for(const [key,q] of [['p50_ms',.5],['p95_ms',.95],['p99_ms',.99],['max_ms',1]]) assert.equal(s[key],Math.round(sorted[Math.ceil(q*60)-1]*1000)/1000,key);
    assert.equal(s.screenshot_saved,true);
    assert(s.unique_colors_sampled>15);
    assert.equal(fileSha(png),s.screenshot_sha256);
    const bytes=fs.readFileSync(png);
    assert.equal(bytes.subarray(0,8).toString('hex'),'89504e470d0a1a0a');
    assert.equal(bytes.readUInt32BE(16),1920);assert.equal(bytes.readUInt32BE(20),1080);
  }
}
function reseal(r) {const {receipt_sha256:_,...core}=r;return {...core,receipt_sha256:sha(JSON.stringify(core))};}
verify(receipt);
const mutations=[
  ['wrong adapter',r=>{r.adapter='llvmpipe';}],
  ['software mislabeled',r=>{r.hardware_gpu_verified=false;}],
  ['missing scene',r=>{r.scenes.pop();}],
  ['missing samples',r=>{r.scenes[0].frame_times_ms.pop();}],
  ['wrong input hash',r=>{r.source_sha256[files[0]]='0'.repeat(64);}],
  ['unverified completion',r=>{r.scenes[0].synchronized_gpu_frames=false;}],
];
for(const [name,mut] of mutations) {const r=structuredClone(receipt);mut(r);assert.throws(()=>verify(reseal(r)),undefined,name);}
console.log(JSON.stringify({status:'PASS',scenes:4,frame_samples:240,negative_controls:mutations.length,receipt_sha256:receipt.receipt_sha256}));
