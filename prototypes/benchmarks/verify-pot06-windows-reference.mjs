#!/usr/bin/env node
// Consolidate bounded Windows reference evidence without rewriting AP-501-01.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'../..');
const b='prototypes/benchmarks/';
const directory=b+'pot06-windows-reference-v1.0/';
const sha=p=>createHash('sha256').update(fs.readFileSync(path.join(root,p))).digest('hex');
const read=p=>JSON.parse(fs.readFileSync(path.join(root,p),'utf8'));
const modes=['idle','active','blocked','topology_change','save_region_spike'];
const counts=[100,500,1000];
const deadline={p95:16.67,p99:33.33};
const expectedBinary='a3d135893e39e4ed9f293eeb32ffdff5724927a311e9b2ca12bf14fb1ca7e759';
const finiteTiming=(x)=>typeof x==='number'&&Number.isFinite(x)&&x>=0;
const timing=(r)=>{assert([r.p95_ms,r.p99_ms,r.max_ms].every(finiteTiming));assert(r.p95_ms<=r.p99_ms&&r.p99_ms<=r.max_ms);};
const files={
 linuxMatrix:b+'pot06-workload-matrix.v1.0.json',
 linuxSoak:b+'pot06-server-soak-3x600s.v1.0.json',
 network:b+'pot06-network-comparator.v1.0.json',
 d37:b+'d37-matched-observer-v1.0/measured.json',
 gpu:b+'gpu-bench-workstation-v1.1/receipt.v1.1.json',
 matrix:directory+'matrix/report.json',
 matrixTelemetry:directory+'matrix/external-telemetry.json',
 soak:directory+'soak/report.json',
 soakTelemetry:directory+'soak/external-telemetry.json',
 decisions:'planning/adopted-decision-contracts.v1.0.json'
};
const d=Object.fromEntries(Object.entries(files).map(([k,p])=>[k,read(p)]));
function checkMatrix(m) {
 assert.equal(m.cells.length,15);
 const rows=[];
 for(const n of counts) for(const profile of modes){
  const cell=m.cells.filter(c=>c.machine_count===n&&c.profile===profile);
  assert.equal(cell.length,1);
  const c=cell[0];assert.equal(c.ticks_executed,300);timing(c);
  assert(c.p95_ms<=deadline.p95&&c.p99_ms<=deadline.p99);
  assert.equal(c.critical_txs_dropped,0);
  assert.equal(c.critical_txs_submitted,c.critical_txs_committed);
  assert.equal(c.critical_txs_committed,profile==='save_region_spike'?300:0);
  assert(c.within_provisional_budget);
  rows.push({machine_count:n,profile,p95_ms:c.p95_ms,p99_ms:c.p99_ms,max_ms:c.max_ms,wal_bytes:c.wal_bytes_written});
 }
 assert.equal(m.total_critical_txs_dropped,0);
 assert.equal(m.all_cells_within_budget,true);
 return rows;
}
function checkSoak(s) {
 assert.equal(s.machine_count,1000);
 assert.equal(s.tick_hz,30);
 assert.equal(s.warmup_ticks,1800);
 assert(s.warmup_elapsed_s>=59.94);
 assert.equal(s.runs.length,3);
 for(let i=0;i<3;i++){
  const r=s.runs[i];timing(r);assert.equal(r.run_index,i+1);assert.equal(r.ticks_executed,18000);
  assert(r.elapsed_s>=599.4);assert(r.p95_ms<=deadline.p95&&r.p99_ms<=deadline.p99);
  assert.equal(r.critical_txs_submitted,600);assert.equal(r.critical_txs_committed,600);
  assert.equal(r.critical_txs_dropped,0);assert.equal(r.wal_recovery_verified,true);assert.equal(r.wal_frames_verified,600);
  assert.equal(r.per_minute.length,10);assert.equal(r.per_minute.reduce((a,m)=>a+m.ticks,0),18000);
  assert.equal(r.within_provisional_budget,true);
 }
 assert.equal(s.total_critical_txs_dropped,0);assert.equal(s.all_runs_passed,true);
 return s.runs.map(r=>({elapsed_s:r.elapsed_s,p95_ms:r.p95_ms,p99_ms:r.p99_ms,max_ms:r.max_ms,overrun_ticks:r.overrun_ticks,wal_frames_verified:r.wal_frames_verified}));
}
function checkTelemetry(t,kind,fileHash){
 assert.equal(t.mode,kind);assert.equal(t.exit_code,0);assert.equal(t.timeout,false);assert.equal(t.baseline_sha,'15baba7d014937fa9feb4f853ddc64fbd8a64b07');assert.equal(t.binary_sha256,expectedBinary);
 assert.match(t.host.os,/Windows/);assert(t.host.logical_cores>0&&t.host.physical_memory_bytes>0);
 assert(t.report_sha256===fileHash);
 assert(t.samples.length>0);assert(t.samples.every(s=>s.working_set_bytes>0&&s.peak_working_set_bytes>=s.working_set_bytes));
 if(kind==='Soak'){assert(t.elapsed_seconds>=1858);assert(t.samples.length>=800);assert(t.samples.at(-1).elapsed_s>=1840);}
 const transfers=t.samples.map(s=>s.cumulative_process_write_transfer_bytes).filter(n=>n!==null);
 return {observations:t.samples.length,elapsed_seconds:t.elapsed_seconds,peak_observed_working_set_bytes:Math.max(...t.samples.map(s=>s.peak_working_set_bytes)),peak_observed_private_bytes:Math.max(...t.samples.map(s=>s.private_bytes)),maximum_observed_process_write_transfer_bytes:transfers.length?Math.max(...transfers):null,write_transfer_observations:transfers.length};
}
function verify(x){
 const lm=checkMatrix(x.linuxMatrix),wm=checkMatrix(x.matrix);
 const ls=checkSoak(x.linuxSoak),ws=checkSoak(x.soak);
 const mt=checkTelemetry(x.matrixTelemetry,'Matrix',sha(files.matrix)),st=checkTelemetry(x.soakTelemetry,'Soak',sha(files.soak));
 assert.equal(x.matrixTelemetry.binary_sha256,x.soakTelemetry.binary_sha256);
 assert.equal(x.gpu.hardware_gpu_verified,true);
 assert.match(x.gpu.adapter,/GTX 1660 Ti/);
 assert.deepEqual(x.gpu.scenes.map(s=>s.scene),['wilderness_terrace','dense_factory_100','dense_factory_500','dense_factory_1000']);assert(x.gpu.scenes.every(s=>s.synchronized_gpu_frames===true&&s.hardware_gpu_verified===true));
 assert.deepEqual(x.network.stacks.map(s=>s.stack),['LIGHTYEAR','NATIVE']);
 for(const s of x.network.stacks) assert.deepEqual(s.real_os_client_runs.map(r=>r.client_count),[2,4]);
 const net=x.network.stacks.flatMap(s=>s.real_os_client_runs.map(r=>{
  assert([2,4].includes(r.client_count));assert.equal(new Set(r.pids).size,r.client_count);assert.equal(r.distinct_os_pids,r.client_count);
  assert.equal(r.competing_race_valid,true);assert.equal(r.owner_privacy_ok,true);
  return {stack:s.stack,clients:r.client_count,p95_ms:r.p95_ms,p99_ms:r.p99_ms,profile:x.network.impairment_profile,classification:'actual_processes_historical_linux'};
 }));
 const ids=['D-01','D-17','D-33','D-37','D-41','D-15','D-25','D-20','D-21','D-32','D-39'];
 for(const id of ids){const v=x.decisions.decisions.find(d=>d.id===id);assert(v);assert.equal(v.selection.value,null);assert.equal(v.value_accepted,false);}
 return {linux_matrix:lm,windows_matrix:wm,paired_matrix:lm.map((r,i)=>({machine_count:r.machine_count,profile:r.profile,linux_p95_ms:r.p95_ms,linux_p99_ms:r.p99_ms,windows_p95_ms:wm[i].p95_ms,windows_p99_ms:wm[i].p99_ms})),linux_soak:ls,windows_soak:ws,windows_external_memory_io:{matrix:mt,soak:st},network:net,gpu:x.gpu.scenes.map(s=>({scene:s.scene,p95_ms:s.p95_ms,p99_ms:s.p99_ms})),dispositions:{real_clients_2_4:'historical bounded comparator only',synthetic_clients_16_32:'not real clients; reject production tier claim',more_than_1000_machines:'unmeasured, reject',hardware_low_mid_high:'unmeasured, reject',final_visual_budget:'not qualified; greybox proxies only',whole_world_conservation:'not demonstrated; workload fixtures intentionally independent',d37_selection:'not selected; matched observer evidence separate',production_player_cap:'not authorized'}};
}
const gpuVerified=JSON.parse(execFileSync(process.execPath,[path.join(root,b+'verify-workstation-gpu-receipt.mjs')],{encoding:'utf8'}));assert.equal(gpuVerified.status,'PASS');
const d37Verified=JSON.parse(execFileSync(process.execPath,[path.join(root,b+'verify-d37-matched-receipt.mjs')],{encoding:'utf8'}));assert.equal(d37Verified.status,'PASS');
const result=verify(d);
assert.equal(d.d37.selection,null);assert.equal(d.d37.production_gameplay_gate,'open');assert.equal(d.d37.baseline.cmsp_commit,'c60bb2d483738840587ca0fba80877f580516742');
assert.deepEqual(d.d37.summary.map(s=>s.mode),['STANDALONE','ISOLATED','FULL_HOST_OBSERVER_PROBE']);
for(const trial of d.d37.trials){assert.deepEqual(trial.samples.map(o=>o.case),Array.from({length:60},(_,i)=>d.d37.workload.cases[i%6].id));}
for(const a of d.d37.summary){assert.equal(a.measured_requests,180);assert.equal(a.oracle_matches,180);assert.equal(a.positive_samples,30);assert.equal(a.negative_refusals,150);}
result.d37_observer={scope:'matched read-only authority-journal subprocess IPC, not game tick; FULL game integration unexecuted',cmsp_commit:d.d37.baseline.cmsp_commit,trial_count:d.d37.trials.length,measured_requests:540,negative_refusals:450,summary:d.d37.summary,selection:null};
const mutations=[
 ['missing matrix cell',x=>x.matrix.cells.pop()],
 ['over-budget',x=>x.matrix.cells[0].p99_ms=34],
 ['null latency',x=>x.matrix.cells[0].p95_ms=null],
 ['improper percentile ordering',x=>{x.matrix.cells[0].p95_ms=4;x.matrix.cells[0].p99_ms=1;}],
 ['missing binary identities',x=>{delete x.matrixTelemetry.binary_sha256;delete x.soakTelemetry.binary_sha256;}],
 ['missing network run',x=>x.network.stacks[0].real_os_client_runs.pop()],
 ['duplicate GPU scene',x=>x.gpu.scenes[1].scene=x.gpu.scenes[0].scene],
 ['dropped transaction',x=>x.soak.runs[0].critical_txs_dropped=1],
 ['short soak',x=>x.soak.runs[0].elapsed_s=10],
 ['missing actual memory',x=>x.soakTelemetry.samples=[]],
 ['misidentified GPU',x=>x.gpu.hardware_gpu_verified=false],
 ['synthetic passed as real',x=>x.network.stacks[0].real_os_client_runs[0].client_count=16],
 ['premature architecture lock',x=>x.decisions.decisions.find(d=>d.id==='D-01').selection.value='BEVY']
];
for(const [name,m] of mutations){const x=structuredClone(d);m(x);assert.throws(()=>verify(x),undefined,name);}
console.log(JSON.stringify({status:'bounded_candidate_evidence_not_gate_acceptance',baseline:'15baba7d014937fa9feb4f853ddc64fbd8a64b07',inputs:Object.fromEntries(Object.entries(files).map(([k,p])=>[p,sha(p)])),negative_controls:mutations.length,...result},null,2));
