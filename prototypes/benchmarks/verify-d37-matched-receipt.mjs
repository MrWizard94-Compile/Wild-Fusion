import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
import {fileURLToPath} from 'node:url';
const base=path.dirname(fileURLToPath(import.meta.url));
const repo=path.resolve(base,'../..');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const evidence=path.join(base,'d37-matched-observer-v1.0');
const ledgerPath='prototypes/authority/deny-replay-ledger.v1.0.json';
const ledger=JSON.parse(fs.readFileSync(path.join(repo,ledgerPath),'utf8'));
assert(ledger.all_passed&&ledger.journal_chain_verified&&ledger.initial_stock===ledger.accepted_take_qty+ledger.remaining_stock);
const rows=[[3,ledger.initial_stock],...ledger.journal_entries.flatMap(r=>[[0,r.post_revision],[1,+r.accepted],[2,+r.durable_committed]]),[3,ledger.remaining_stock]];
// Independent oracle: previous value derived by scanning the preceding typed rows (no replay implementation).
const positive='ok|'+rows.map(([key,value],i)=>[i,key,rows.slice(0,i).reverse().find(r=>r[0]===key)?.[1]??'-',value].join(',')).join(';');
function check(file,smoke){
 const d=JSON.parse(fs.readFileSync(path.join(evidence,file),'utf8'));
 const {report_digest_sha256,...body}=d;assert.equal(sha(JSON.stringify(body)),report_digest_sha256);
 assert.equal(d.smoke,smoke);assert.equal(d.status,'observer_slice_pass');assert.equal(d.failure,null);assert.equal(d.selection,null);assert.equal(d.production_gameplay_gate,'open');
 assert.equal(d.baseline.wild_fusion_commit,'15baba7d014937fa9feb4f853ddc64fbd8a64b07');
 assert.equal(d.baseline.cmsp_commit,'c60bb2d483738840587ca0fba80877f580516742');
 for(const [name,key] of [['run-d37-matched.mjs','runner_sha256'],['d37-cmsp-worker.mjs','worker_sha256'],['d37-native-observer.rs','native_source_sha256']])assert.equal(sha(fs.readFileSync(path.join(base,name))),d.baseline[key],name);
 assert.equal(sha(fs.readFileSync(path.join(repo,ledgerPath))),d.baseline.authority_ledger_sha256);
 assert.deepEqual(d.workload.rows,rows);
 assert.equal(d.workload.cases[0].expected,positive);
 assert.equal(d.workload.cases.length,6);
 assert(d.workload.cases.slice(1).every(c=>c.expected==='err'));
 assert.equal(d.trials.length,smoke?3:9);
 const modes=['STANDALONE','ISOLATED','FULL_HOST_OBSERVER_PROBE'];
 const order=smoke?[modes]:[modes,[modes[1],modes[2],modes[0]],[modes[2],modes[0],modes[1]]];
 assert.deepEqual(d.trials.map(t=>t.mode),order.flat());
 for(const t of d.trials){
   assert.equal(t.exit.code,0);assert.equal(t.error,null);
   assert.equal(t.warmup.length,smoke?1:18);assert.equal(t.samples.length,smoke?6:60);
   for(const s of [t.cold_first,...t.warmup,...t.samples]){
      assert(Number.isFinite(s.ms)&&s.ms>=0);
      const c=d.workload.cases.find(c=>c.id===s.case);assert(c);
      const e=s.case==='actual_journal_reverse_delivery'?positive:'err';assert.equal(s.actual,e);assert.equal(s.expected,e);assert.equal(s.pass,true);
   }
 }
 const pct=(xs,q)=>[...xs].sort((a,b)=>a-b)[Math.ceil(q*xs.length)-1];
 for(const s of d.summary){
  const trials=d.trials.filter(t=>t.mode===s.mode),samples=trials.flatMap(t=>t.samples),pos=samples.filter(x=>x.case==='actual_journal_reverse_delivery');
  assert.equal(s.measured_requests,samples.length);assert.equal(s.oracle_matches,samples.length);
  assert.equal(s.positive_samples,pos.length);assert.equal(s.positive_p50_ms,pct(pos.map(x=>x.ms),.5));assert.equal(s.positive_p95_ms,pct(pos.map(x=>x.ms),.95));assert.equal(s.positive_max_ms,Math.max(...pos.map(x=>x.ms)));assert.equal(s.all_p95_ms,pct(samples.map(x=>x.ms),.95));assert.equal(s.negative_refusals,samples.length-pos.length);
 }
 return {file,report_digest_sha256,measured_requests:d.trials.reduce((n,t)=>n+t.samples.length,0),pass:true};
}
console.log(JSON.stringify({status:'PASS',checks:[check('smoke.json',true),check('measured.json',false)],scope:'receipt integrity, source binding, independent oracle and sample aggregate parity, not fresh runtime measurement'}));
