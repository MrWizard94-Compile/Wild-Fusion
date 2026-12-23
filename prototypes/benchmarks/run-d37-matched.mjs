// D-37 matched observer subprocess experiment, no game integration claim.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import crypto from 'node:crypto';
import {spawn,spawnSync} from 'node:child_process';
import readline from 'node:readline';
import {performance} from 'node:perf_hooks';
import {fileURLToPath} from 'node:url';
const base=path.dirname(fileURLToPath(import.meta.url)), repo=path.resolve(base,'../..');
const [cmspArg,outArg,targetArg,...flags]=process.argv.slice(2);
if(!cmspArg||!outArg||!targetArg||flags.some(x=>x!=='--smoke'))throw Error('usage: node run-d37-matched.mjs <CMSP exact clean checkout> <new path receipt.json> <new path native executable> [--smoke]');
const cmsp=path.resolve(cmspArg),out=path.resolve(outArg),exe=path.resolve(targetArg),smoke=flags.includes('--smoke');
if(fs.existsSync(out)||fs.existsSync(exe))throw Error('no output overwrite');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex'), fileHash=p=>sha(fs.readFileSync(p));
const command=(cmd,args,cwd)=>{const r=spawnSync(cmd,args,{cwd,encoding:'utf8',timeout:120000});if(r.error||r.status!==0)throw Error(JSON.stringify({cmd,status:r.status,error:r.error?.code,stderr:r.stderr}));return r.stdout.trim();};
const source='prototypes/authority/deny-replay-ledger.v1.0.json';
const pin='c60bb2d483738840587ca0fba80877f580516742';
const wfPin='15baba7d014937fa9feb4f853ddc64fbd8a64b07';
const d={schema_version:'1.0',decision:'D-37',slice:'AP-501-02-A',authority:'candidate_only_no_selection',status:'started',smoke,started_utc:new Date().toISOString(),external_spend_usd:0,scope:'matched read-only authority-journal observer, not mandatory gameplay/tick, not complete full CMSP game integration',trials:[],failure:null};
try{
  if(command('git',['rev-parse','HEAD'],cmsp)!==pin||command('git',['status','--porcelain'],cmsp)!=='')throw Error('CMSP pin/cleanliness mismatch');
  const wfHead=command('git',['rev-parse','HEAD'],repo);
  if(wfHead!==wfPin)throw Error('Wild Fusion pin mismatch');
  const ledger=JSON.parse(fs.readFileSync(path.join(repo,source),'utf8'));
  if(!ledger.all_passed||!ledger.journal_chain_verified||ledger.initial_stock!==ledger.accepted_take_qty+ledger.remaining_stock||ledger.journal_entries.length!==8)throw Error('fixture source invariant');
  const rows=[[3,ledger.initial_stock]];
  for(const [i,row] of ledger.journal_entries.entries()){
    if(row.seq!==i+1||!Number.isInteger(row.post_revision)||row.post_revision<0||row.post_revision>65534)throw Error('unsafe journal projection');
    rows.push([0,row.post_revision],[1,+row.accepted],[2,+row.durable_committed]);
  }
  rows.push([3,ledger.remaining_stock]);
  const words=rows.flatMap(([k,v])=>[k,v&255,v>>8]);
  const history=Buffer.from([3,...words]);
  const delivery=Buffer.from([rows.length,...rows.flatMap((_,i)=>{const n=rows.length-1-i;return [n,...words.slice(n*3,n*3+3)];})]);
  // Last-write order for this exact journal: final revision, accepted, durable, stock.
  const last=ledger.journal_entries.at(-1);
  const terminal=Buffer.from([2,0,last.post_revision&255,last.post_revision>>8,1,+last.accepted,0,2,+last.durable_committed,0,3,ledger.remaining_stock&255,ledger.remaining_stock>>8]);
  // Independent expected previous field built directly from typed actual journal rows.
  const previous=[null,null,null,null];
  const expected='ok|'+rows.map(([k,v],i)=>{const p=previous[k];previous[k]=v;return [i,k,p??'-',v].join(',');}).join(';');
  const wire=(p,h,t)=>[p,h,t].map(b=>b.toString('hex')).join('|');
  const dup=Buffer.from(delivery);dup[5]=dup[1];const changed=Buffer.from(delivery);changed[3]^=1;
  const wrong=Buffer.from(terminal);wrong[2]^=1;
  const cases=[
    {id:'actual_journal_reverse_delivery',line:wire(delivery,history,terminal),expected},
    {id:'duplicate_ordinal',line:wire(dup,history,terminal),expected:'err'},
    {id:'changed_frame_same_terminal',line:wire(changed,history,terminal),expected:'err'},
    {id:'truncated_delivery',line:wire(delivery.subarray(0,-1),history,terminal),expected:'err'},
    {id:'wrong_terminal',line:wire(delivery,history,wrong),expected:'err'},
    {id:'wrong_wire',line:'invalid',expected:'err'},
  ];
  d.baseline={wild_fusion_commit:wfPin,cmsp_commit:pin,authority_ledger:source,authority_ledger_sha256:fileHash(path.join(repo,source)),ledger_chain_head:ledger.chain_head_digest,cmsp_event_replay_sha256:fileHash(path.join(cmsp,'src/foundations/event-replay.ts')),cmsp_host_sha256:fileHash(path.join(cmsp,'src/foundations/host.ts')),cmsp_dispatch_sha256:fileHash(path.join(cmsp,'src/foundations/dispatch.ts')),cmsp_license_sha256:fileHash(path.join(cmsp,'LICENSE')),runner_sha256:fileHash(fileURLToPath(import.meta.url)),worker_sha256:fileHash(path.join(base,'d37-cmsp-worker.mjs')),native_source_sha256:fileHash(path.join(base,'d37-native-observer.rs'))};
  d.workload={source_journal_entries:8,actual_projection_frames:rows.length,rows,cases,notes:'stock initial/final from ledger, not inferred per-row stock; accepted/durable and revision are actual authority-report fields; reversed order is induced transport fixture; negative mutation same terminal is constructed'};
  d.host={platform:process.platform,arch:process.arch,node:process.version,rustc:command('rustc',['--version'],repo),cpu:os.cpus()[0].model,logical_cpus:os.cpus().length,ram_bytes:os.totalmem()};
  d.license={cmsp:'MIT, Copyright (c) 2026 MrWizard94-Compile; retain notice if copied or distributed; no CMSP source vendored by this experiment',production_rights_review:'open'};
  command('rustc',['--edition=2021','-D','warnings','-O',path.join(base,'d37-native-observer.rs'),'-o',exe],repo);
  d.baseline.native_executable_sha256=fileHash(exe);
  const modes={
    STANDALONE:{cmd:exe,args:[],scope:'native independent observer subprocess'},
    ISOLATED:{cmd:process.execPath,args:[path.join(base,'d37-cmsp-worker.mjs'),'direct',cmsp],scope:'actual CMSP replayOrdered isolated observer subprocess'},
    FULL_HOST_OBSERVER_PROBE:{cmd:process.execPath,args:[path.join(base,'d37-cmsp-worker.mjs'),'host',cmsp],scope:'actual CMSP compose/callService registered provider in standalone Node process; not full Wild Fusion integration'},
  };
  d.candidate_status={STANDALONE:'bounded observer only',ISOLATED:'bounded observer only',FULL:'not executed; no production game composition, renderer or UDP host path at the pin',FULL_HOST_OBSERVER_PROBE:'supporting bounded observer evidence, not FULL substitute'};
  const orders=[['STANDALONE','ISOLATED','FULL_HOST_OBSERVER_PROBE'],['ISOLATED','FULL_HOST_OBSERVER_PROBE','STANDALONE'],['FULL_HOST_OBSERVER_PROBE','STANDALONE','ISOLATED']];
  const warmup=smoke?1:18, count=smoke?6:60;
  d.protocol={clock:'performance.now parent request/response wall clock, includes equivalent pipe IPC and line encoding, no simulation tick',warmup_per_trial:warmup,measured_per_trial:count,order:smoke?[orders[0]]:orders,timeout_per_request_ms:10000};
  async function trial(mode,index){
    const spec=modes[mode],rec={mode,index,scope:spec.scope,warmup:[],samples:[],exit:null,stderr:'',error:null};
    d.trials.push(rec);
    const t0=performance.now();
    const p=spawn(spec.cmd,spec.args,{cwd:repo,stdio:['pipe','pipe','pipe'],windowsHide:true});
    p.stderr.setEncoding('utf8');p.stderr.on('data',s=>{rec.stderr+=s.replaceAll(cmsp,'<CMSP_ROOT>').replaceAll(repo,'<WF_ROOT>');});
    let next,exited=false,spawnError;
    const rl=readline.createInterface({input:p.stdout,crlfDelay:Infinity});
    rl.on('line',s=>{if(next){const f=next;next=null;f.resolve(s);}else rec.error='unsolicited response';});
    const stop=new Promise(resolve=>{p.once('exit',(code,signal)=>{exited=true;rec.exit={code,signal};if(next){const f=next;next=null;f.reject(Error('worker exited'));}resolve();});p.once('error',e=>{spawnError=e;exited=true;if(next){const f=next;next=null;f.reject(e);}resolve();});});
    const ask=async c=>{if(exited)throw spawnError??Error('worker exited'); const t=performance.now();let timer;try{
      const actual=await new Promise((resolve,reject)=>{next={resolve,reject};timer=setTimeout(()=>{next=null;reject(Error('request timeout'));},10000);p.stdin.write(c.line+'\n',e=>{if(e){next=null;reject(e);}});});
      const dt=performance.now()-t;return {case:c.id,ms:dt,actual,expected:c.expected,pass:actual===c.expected};
    }finally{clearTimeout(timer);}};
    try{
      const first=await ask(cases[0]);rec.cold_first_ms=performance.now()-t0;rec.cold_first=first;if(!first.pass)throw Error('cold oracle mismatch');
      for(let i=0;i<warmup+count;i++){const obs=await ask(cases[i%cases.length]);(i<warmup?rec.warmup:rec.samples).push(obs);if(!obs.pass)throw Error('oracle mismatch '+obs.case);}
    }catch(e){rec.error=e.message;throw e;}finally{
      p.stdin.end();let timer;await Promise.race([stop,new Promise(resolve=>{timer=setTimeout(()=>{p.kill();resolve();},3000);})]);clearTimeout(timer);rl.close();
    }
    if(rec.exit?.code!==0||rec.error)throw Error('worker failure '+mode+' '+JSON.stringify(rec.exit));
  }
  for(const [i,order] of d.protocol.order.entries())for(const mode of order)await trial(mode,i+1);
  const pct=(xs,q)=>[...xs].sort((a,b)=>a-b)[Math.ceil(q*xs.length)-1];
  d.summary=Object.keys(modes).map(mode=>{const t=d.trials.filter(x=>x.mode===mode);const all=t.flatMap(x=>x.samples);const valid=all.filter(x=>x.case==='actual_journal_reverse_delivery').map(x=>x.ms);return {mode,trial_count:t.length,measured_requests:all.length,oracle_matches:all.filter(x=>x.pass).length,positive_samples:valid.length,positive_p50_ms:pct(valid,.5),positive_p95_ms:pct(valid,.95),positive_max_ms:Math.max(...valid),all_p95_ms:pct(all.map(x=>x.ms),.95),cold_first_ms:t.map(x=>x.cold_first_ms),negative_refusals:all.filter(x=>x.expected==='err'&&x.pass).length};});
  d.status='observer_slice_pass';
}catch(e){d.failure=String(e?.message??e).replaceAll(cmsp,'<CMSP_ROOT>').replaceAll(repo,'<WF_ROOT>').replaceAll(exe,'<NATIVE_EXE>');d.status='failed';process.exitCode=1;}
finally{d.finished_utc=new Date().toISOString();d.selection=null;d.production_gameplay_gate='open';d.cost_and_rework='not measured as production integration; no score';d.report_digest_sha256=sha(JSON.stringify(d));fs.writeFileSync(out,JSON.stringify(d,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({status:d.status,failure:d.failure,summary:d.summary,digest:d.report_digest_sha256}));}
