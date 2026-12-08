// Synthetic evidence evaluator screen; no benchmark or runtime claim.
import fs from 'node:fs';
function run(){
 const A=(v,m)=>{if(!v)throw Error(m)};
 const threshold={p95_us:16670,p99_us:33330,frequency_hz:30,run_seconds:600,warmup_seconds:60,runs:3,minimum_actual_clients:2,maximum_fixture_actual_clients:4,soak_minutes:1440,memory_growth_percent:10};
 const q=(xs,p)=>xs.slice().sort((a,b)=>a-b)[Math.ceil(p*xs.length)-1];
 const identity={build:"fixture-build-a",content:"fixture-content-a",hardware:"fixture-host-a",preset:"fixture-30hz",instrument:"fixture-instrument-a",workload:"fixture-500-machines",seed:"fixture-seed-a"};
 const base=()=>({kind:"synthetic",identity:{...identity},runs:Array.from({length:3},(_,i)=>({id:`run-${i+1}`,identity:{...identity},actual_clients:2,synthetic_clients:16,warmup:60,seconds:600,complete:true,samples:Array(18000).fill(10000),crashes:0,integrity_defects:0,dropped_authoritative_transactions:0}))});
 function evaluate(f,mode="correct"){
  const fails=[],missing=[],metrics=[];
  if(f.runs.length!==threshold.runs||new Set(f.runs.map(r=>r.id)).size!==threshold.runs)missing.push("three_distinct_runs_required");
  for(const r of f.runs){
   if(mode!=="ignore_identity"&&Object.keys(identity).some(k=>r.identity[k]!==f.identity[k]))missing.push(`${r.id}:identity_mismatch`);
   if(mode!=="synthetic_as_real"&&(!Number.isInteger(r.actual_clients)||r.actual_clients<2||r.actual_clients>4))missing.push(`${r.id}:actual_client_evidence_missing`);
   for(const k of ["crashes","integrity_defects","dropped_authoritative_transactions"]){if(!Number.isInteger(r[k])||r[k]<0)missing.push(`${r.id}:${k}_missing`);else if(r[k]!==0&&mode!=="ignore_integrity")fails.push(`${r.id}:${k}`)}
   if(!r.complete||r.warmup!==60||r.seconds!==600||r.samples.length!==18000||r.samples.some(x=>!Number.isInteger(x)||x<0)) {missing.push(`${r.id}:incomplete_trace`);continue}
   const p95=q(r.samples,.95),p99=q(r.samples,.99);metrics.push({id:r.id,p95_us:p95,p99_us:p99});
   if(mode!=="pool_runs"&&(p95>threshold.p95_us||p99>threshold.p99_us))fails.push(`${r.id}:timing_threshold`);
  }
  if(mode==="pool_runs"&&metrics.length===3){const pooled=f.runs.flatMap(r=>r.samples);if(q(pooled,.95)>threshold.p95_us||q(pooled,.99)>threshold.p99_us)fails.push("pooled_timing_threshold")}
  return {verdict:fails.length?"fail":missing.length&&mode!=="ignore_missing"?"inconclusive":"pass",fails,missing,metrics}
 }
 const scenarios=[
 ["all_valid",x=>{},"pass"],["exact_thresholds",x=>{for(const r of x.runs){r.samples.fill(16670);r.samples.fill(33330,17100)}},"pass"],
 ["one_bad_p99_hidden_by_pooling",x=>{x.runs[1].samples.fill(34000,17819)},"fail"],
 ["one_bad_p95",x=>{x.runs[1].samples.fill(18000,17099)},"fail"],
 ["missing_run",x=>{x.runs.pop()},"inconclusive"],["duplicated_run_id",x=>{x.runs[2].id=x.runs[1].id},"inconclusive"],
 ["missing_sample",x=>{x.runs[2].samples.pop()},"inconclusive"],["negative_sample",x=>{x.runs[2].samples[0]=-1},"inconclusive"],
 ["stale_build",x=>{x.runs[1].identity.build="older-build"},"inconclusive"],
 ["synthetic_only",x=>{x.runs[0].actual_clients=0},"inconclusive"],
 ["one_crash",x=>{x.runs[0].crashes=1},"fail"],["dropped_transaction",x=>{x.runs[0].dropped_authoritative_transactions=1},"fail"],
 ["missing_integrity_counter",x=>{delete x.runs[0].integrity_defects},"inconclusive"],["short_warmup",x=>{x.runs[0].warmup=59},"inconclusive"],["incomplete_trace_with_crash",x=>{x.runs[0].samples.pop();x.runs[0].crashes=1},"fail"]];
 const results=scenarios.map(([id,mutate,expected])=>{const f=base();mutate(f);const actual=evaluate(f);A(actual.verdict===expected,id);return{id,expected,...actual}});
 const mutants=["pool_runs","ignore_identity","synthetic_as_real","ignore_integrity","ignore_missing"].map(mode=>{const escaped=[];for(const [id,mutate,expected] of scenarios){const f=base();mutate(f);const actual=evaluate(f,mode).verdict;if(expected!=="pass"&&actual==="pass")escaped.push(id)}A(escaped.length,mode);return{mode,false_passes:escaped}});
 // Simplified soak sample policy: complete minute-index sequence, explicit process epoch, compare settled endpoints inside each epoch, no cross-restart aggregation.
 const soak=()=>({minutes:Array.from({length:1440},(_,i)=>({minute:i,epoch:i<720?1:2,settled:i%720>=60,memory_bytes:1000000+Math.floor((i%720)*100),queue:10,crashes:0,integrity_defects:0})),restart_minutes:[720],queue_unbounded:false});
 function checkSoak(f){
  const fails=[],missing=[],metrics=[];if(f.minutes.length!==1440||f.minutes.some((m,i)=>m.minute!==i))missing.push("missing_or_disordered_minute");
  if(typeof f.queue_unbounded!=="boolean")missing.push("queue_analysis_missing");else if(f.queue_unbounded)fails.push("unbounded_queue");
  let prev=null;const epochs=new Map(),observed=[];for(const m of f.minutes){if(!Number.isInteger(m.memory_bytes)||m.memory_bytes<=0||!Number.isInteger(m.queue)||m.queue<0||typeof m.settled!=="boolean")missing.push(`minute_${m.minute}:invalid_metric`);if(!Number.isInteger(m.epoch)||m.epoch<1)missing.push(`minute_${m.minute}:invalid_epoch`);if(prev!==null&&m.epoch!==prev)observed.push(m.minute);prev=m.epoch;if(!epochs.has(m.epoch))epochs.set(m.epoch,[]);if(m.settled)epochs.get(m.epoch).push(m);for(const k of ["crashes","integrity_defects"]){if(!Number.isInteger(m[k])||m[k]<0)missing.push(`minute_${m.minute}:${k}_missing`);else if(m[k]>0)fails.push(`minute_${m.minute}:${k}`)}}
  if(JSON.stringify(observed)!==JSON.stringify(f.restart_minutes))missing.push("unexplained_epoch_change");
  for(const [epoch,ms] of epochs){if(ms.length<2){missing.push(`epoch_${epoch}:no_settled_comparison`);continue}const first=ms[0].memory_bytes,last=ms.at(-1).memory_bytes;if(last*100>first*110)fails.push(`epoch_${epoch}:growth_over_10_percent`);metrics.push({epoch,settled_minutes:ms.length,first,last,growth_percent:(last-first)*100/first})}
  return{verdict:fails.length?"fail":missing.length?"inconclusive":"pass",fails,missing,metrics}
 }
 const ss=[["complete_soak",x=>{},"pass"],["growth_masked_by_restart",x=>{x.minutes[719].memory_bytes=1250000},"fail"],["unexplained_restart",x=>{x.restart_minutes=[]},"inconclusive"],["missing_minute",x=>{x.minutes.splice(500,1)},"inconclusive"],["unbounded_queue",x=>{x.queue_unbounded=true},"fail"],["no_queue_analysis",x=>{delete x.queue_unbounded},"inconclusive"],["data_loss",x=>{x.minutes[20].integrity_defects=1},"fail"],["no_settled_epoch",x=>{x.minutes.forEach(m=>{if(m.epoch===2)m.settled=false})},"inconclusive"]];
 const soakResults=ss.map(([id,mutate,expected])=>{const f=soak();mutate(f);const actual=checkSoak(f);A(actual.verdict===expected,id);return{id,expected,...actual}});
 return{threshold,results,mutants,soakResults,summary:{performance_scenarios:results.length,soak_scenarios:soakResults.length,expected_verdicts_matched:results.length+soakResults.length,mutants_detected:mutants.length,false_passes_by_mutant:mutants.map(x=>({mode:x.mode,count:x.false_passes.length})),synthetic_only:true}}
}
const expected=JSON.parse(fs.readFileSync(new URL('../m10-evidence-evaluator-screen.v0.1.json',import.meta.url),'utf8'));const r=run();if(JSON.stringify(r)!==JSON.stringify(run()))throw Error('nondeterministic');for(const k of Object.keys(r))if(JSON.stringify(r[k])!==JSON.stringify(expected[k]))throw Error('mismatch '+k);console.log(JSON.stringify(r.summary,null,2));
