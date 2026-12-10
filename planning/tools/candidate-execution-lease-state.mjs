// Candidate-only lease transition model; no actual production permission or filesystem enforcement.
// Inputs named host are trusted fixture data, not authentication. Never expose this model as a dispatch API.
// Atomic durable compare-and-swap, authenticated readiness/stop receipts, monotonic clock, process isolation,
// real path resolution (symlinks/hardlinks/reparse points), remote integration fencing and measured resource
// enforcement remain required. Reserved resource ceilings are conservative, non-refundable per attempt.
// State retains expired leases in quarantine until an independently authenticated stop receipt is resolved.
// No external spending. No release or renewal can imply acceptance of a candidate artifact.
import {pathToFileURL} from 'node:url';
export const sourcePins=[
  {
    "path": "planning/evidence-state-contract.v0.1.json",
    "blob": "1619d383195b4ef37d335175c6d9e278c33acfde"
  },
  {
    "path": "planning/obligation-packet-index.v0.1.json",
    "blob": "ce6c13487f1e0e73c48c282bef7f4ea19adad4ba"
  },
  {
    "path": "planning/work-packages.v0.1.json",
    "blob": "cd95fcb2222ad1d10bd67e70315326bc439af3b2"
  },
  {
    "path": "planning/capabilities.v0.1.json",
    "blob": "062ee2484d28588abd566bf2b3e0fd19317045de"
  },
  {
    "path": "docs/42_AI_PRODUCTION_CAPABILITY_AND_RESOURCE_CONTRACT_v0.1.md",
    "blob": "89451bc5dca186fce9db8a53257a61cc895e9c63"
  },
  {
    "path": "docs/47_AGENT_TASK_PACKETS_AND_EVIDENCE_CONTRACT_v0.1.md",
    "blob": "727347a985d4b0cba4a69f4c7ff4e5b056733de5"
  },
  {
    "path": "planning/tools/authenticate-decision-snapshot.mjs",
    "blob": "b9159a07707370d2945298282d2214d9b21ca98a"
  },
  {
    "path": "planning/tools/simulate-readiness.mjs",
    "blob": "1837a17ba04794aacb4ad83e3fbaf321bef2f9af"
  }
];
function leaseTransition(state,request,host){
 const reject=reason=>({ok:false,reason,state:null,lease:null,dispatch_allowed:false,production_authorized:false});
 try{
 const fail=m=>{throw Error(m)},str=x=>typeof x==="string"&&x.length>0&&x.length<=256,hex=(x,n)=>typeof x==="string"&&new RegExp("^[a-f0-9]{"+n+"}$").test(x),nat=x=>Number.isSafeInteger(x)&&x>=0,pos=x=>nat(x)&&x>0,exact=(x,fields)=>x&&typeof x==="object"&&!Array.isArray(x)&&Object.keys(x).sort().join(" ")===fields.split(" ").sort().join(" "),copy=x=>JSON.parse(JSON.stringify(x));
 const fields=["wall_seconds","compute_units","storage_bytes"],budget=x=>exact(x,"wall_seconds compute_units storage_bytes external_spend_cents")&&fields.every(k=>pos(x[k]))&&x.external_spend_cents===0,ledger=x=>exact(x,"wall_seconds compute_units storage_bytes external_spend_cents")&&fields.every(k=>nat(x[k]))&&x.external_spend_cents===0;
 // Conservative portable path subset; canonical lower-case ASCII, no Windows device aliases,
 // no trailing spaces/dots, drive letters, alternate streams, dot segments or hidden .git paths.
 const path=x=>typeof x==="string"&&x.length<=240&&x.split("/").every(y=>/^[a-z0-9_-][a-z0-9_.-]*$/.test(y)&&!y.endsWith(".")&&!/^(con|prn|aux|nul|com[0-9]|lpt[0-9])(?:\.|$)/.test(y));
 const contains=(a,b)=>b===a||b.startsWith(a+"/"),overlap=(a,b)=>contains(a,b)||contains(b,a);
 const pathSet=x=>Array.isArray(x)&&x.length>0&&x.length<=1024&&x.every(path)&&new Set(x).size===x.length&&x.every((a,i)=>x.every((b,j)=>i===j||!overlap(a,b)));
 const namespaces=(mode,workspace,paths)=>mode==="final"?paths.every(p=>contains("production",p)&&p!=="production"):mode==="provisional"&&/^[a-z0-9][a-z0-9_-]{0,63}$/.test(workspace)&&paths.every(p=>contains("provisional/"+workspace,p)&&p!=="provisional/"+workspace);
 const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 if(!exact(host,"kind now principal baseline environment registry freeze_receipt authority_epoch binding stop_receipt")||host.kind!=="synthetic_trusted_host_fixture"||!nat(host.now)||!str(host.principal)||!hex(host.baseline,40)||!hex(host.environment,64)||!hex(host.registry,64)||!hex(host.freeze_receipt,64)||!pos(host.authority_epoch))fail("untrusted_host_or_missing_freeze");
 if(!exact(state,"kind revision highwater_time baseline environment registry freeze_receipt authority_epoch limits reserved max_active max_lease_seconds next_fence leases used_request_ids")||state.kind!=="candidate_lease_state_v1"||!nat(state.revision)||!nat(state.highwater_time)||host.now<state.highwater_time||state.baseline!==host.baseline||state.environment!==host.environment||state.registry!==host.registry||state.freeze_receipt!==host.freeze_receipt||state.authority_epoch!==host.authority_epoch||!budget(state.limits)||!ledger(state.reserved)||!pos(state.max_active)||!pos(state.max_lease_seconds)||!pos(state.next_fence)||!Array.isArray(state.leases)||!Array.isArray(state.used_request_ids)||state.used_request_ids.some(x=>!str(x))||new Set(state.used_request_ids).size!==state.used_request_ids.length||state.used_request_ids.length!==state.revision)fail("invalid_state_or_stale_host");
 const ids=new Set(),fences=new Set(),outstanding=[],sum={wall_seconds:0,compute_units:0,storage_bytes:0,external_spend_cents:0};
 for(const l of state.leases){
  if(!exact(l,"id packet owner mode workspace paths allocation issued_at expires_at status fence binding_hash attempt approach")||!str(l.id)||ids.has(l.id)||!str(l.packet)||!str(l.owner)||!str(l.workspace)||!pathSet(l.paths)||!namespaces(l.mode,l.workspace,l.paths)||!budget(l.allocation)||!nat(l.issued_at)||!nat(l.expires_at)||l.expires_at<=l.issued_at||l.expires_at-l.issued_at>l.allocation.wall_seconds||!["active","quarantined","released"].includes(l.status)||!pos(l.fence)||l.fence>=state.next_fence||fences.has(l.fence)||!hex(l.binding_hash,64)||!pos(l.attempt)||l.attempt>3||!pos(l.approach)||l.approach>2)fail("invalid_lease_state");
  ids.add(l.id);fences.add(l.fence);
  for(const k of fields){sum[k]+=l.allocation[k];if(!nat(sum[k]))fail("resource_overflow");}
  if(l.status!=="released")outstanding.push(l);
 }
 if(!fields.every(k=>sum[k]===state.reserved[k]&&sum[k]<=state.limits[k])||outstanding.length>state.max_active||outstanding.some((a,i)=>outstanding.some((b,j)=>i!==j&&(a.packet===b.packet||a.paths.some(p=>b.paths.some(q=>overlap(p,q)))))))fail("state_invariant");
 if(!request||!str(request.request_id)||state.used_request_ids.includes(request.request_id)||!nat(request.expected_revision)||request.expected_revision!==state.revision)fail("stale_or_replayed_request");
 const action=request.action,s=copy(state);s.highwater_time=host.now;
 // Expiry does not release paths, worker slots or reserved budget.
 for(const l of s.leases)if(l.status==="active"&&host.now>=l.expires_at)l.status="quarantined";
 let result=null;
 if(action==="acquire"){
  if(!exact(request,"action request_id expected_revision lease_id packet duration_seconds binding_hash")||!str(request.lease_id)||ids.has(request.lease_id)||!str(request.packet)||!pos(request.duration_seconds)||request.duration_seconds>state.max_lease_seconds||!hex(request.binding_hash,64))fail("invalid_acquire");
  const b=host.binding;
  if(!exact(b,"packet binding_hash principal baseline environment registry freeze_receipt authority_epoch mode workspace paths allowed_paths allocation attempt approach ready_until readiness_receipt command_receipt isolation_receipt capability_receipt")||b.packet!==request.packet||b.binding_hash!==request.binding_hash||b.principal!==host.principal||b.baseline!==state.baseline||b.environment!==state.environment||b.registry!==state.registry||b.freeze_receipt!==state.freeze_receipt||b.authority_epoch!==state.authority_epoch||!str(b.workspace)||!pathSet(b.paths)||!pathSet(b.allowed_paths)||!namespaces(b.mode,b.workspace,b.paths)||!b.paths.every(p=>b.allowed_paths.some(q=>contains(q,p)))||!budget(b.allocation)||!pos(b.attempt)||b.attempt>3||!pos(b.approach)||b.approach>2||!nat(b.ready_until)||host.now>=b.ready_until||!["readiness_receipt","command_receipt","isolation_receipt","capability_receipt"].every(k=>hex(b[k],64))||request.duration_seconds>b.allocation.wall_seconds||host.now+request.duration_seconds>b.ready_until||!nat(host.now+request.duration_seconds))fail("unbound_or_expired_readiness");
  if(outstanding.length>=state.max_active)fail("concurrency_limit");
  if(outstanding.some(l=>l.packet===b.packet||l.paths.some(p=>b.paths.some(q=>overlap(p,q)))))fail("write_or_packet_conflict");
  const history=s.leases.filter(l=>l.packet===b.packet);
  const last=history[history.length-1];
  if(last?(b.approach===last.approach?b.attempt!==last.attempt+1:b.approach!==last.approach+1||b.attempt!==1):b.approach!==1||b.attempt!==1)fail("retry_sequence");
  for(const k of fields){const total=s.reserved[k]+b.allocation[k];if(!nat(total)||total>s.limits[k])fail("resource_exhausted:"+k);s.reserved[k]=total;}
  if(!pos(s.next_fence+1))fail("fence_exhausted");
  result={id:request.lease_id,packet:b.packet,owner:host.principal,mode:b.mode,workspace:b.workspace,paths:copy(b.paths),allocation:copy(b.allocation),issued_at:host.now,expires_at:host.now+request.duration_seconds,status:"active",fence:s.next_fence++,binding_hash:b.binding_hash,attempt:b.attempt,approach:b.approach};s.leases.push(result);
 }else if(action==="renew"){
  if(!exact(request,"action request_id expected_revision lease_id fence duration_seconds")||!str(request.lease_id)||!pos(request.fence)||!pos(request.duration_seconds)||request.duration_seconds>state.max_lease_seconds)fail("invalid_renew");
  const l=s.leases.find(x=>x.id===request.lease_id),b=host.binding,expiry=host.now+request.duration_seconds;
  if(!l||l.status!=="active"||l.owner!==host.principal||l.fence!==request.fence)fail("inactive_or_stale_fence");
  if(!b||b.binding_hash!==l.binding_hash||b.principal!==l.owner||b.packet!==l.packet||b.baseline!==state.baseline||b.environment!==state.environment||b.registry!==state.registry||b.freeze_receipt!==state.freeze_receipt||b.authority_epoch!==state.authority_epoch||!nat(b.ready_until)||!nat(expiry)||expiry<=l.expires_at||expiry>b.ready_until||expiry>l.issued_at+l.allocation.wall_seconds||!["readiness_receipt","command_receipt","isolation_receipt","capability_receipt"].every(k=>hex(b[k],64)))fail("renewal_outside_binding_or_budget");
  l.expires_at=expiry;result=l;
 }else if(action==="release"||action==="quarantine"){
  if(!exact(request,"action request_id expected_revision lease_id fence")||!str(request.lease_id)||!pos(request.fence))fail("invalid_close");
  const l=s.leases.find(x=>x.id===request.lease_id);
  if(!l||l.status==="released"||l.fence!==request.fence)fail("inactive_or_stale_fence");
  if(action==="quarantine"){if(l.owner!==host.principal)fail("wrong_owner");l.status="quarantined";}
  else{
   const t=host.stop_receipt;
   if(!exact(t,"lease_id fence worker owner baseline environment authority_epoch supervisor stopped_at artifact_disposition receipt_hash")||t.lease_id!==l.id||t.fence!==l.fence||t.worker!==l.packet||t.owner!==l.owner||t.baseline!==state.baseline||t.environment!==state.environment||t.authority_epoch!==state.authority_epoch||t.supervisor!==host.principal||t.supervisor===l.owner||!nat(t.stopped_at)||t.stopped_at<l.issued_at||t.stopped_at>host.now||t.artifact_disposition!=="quarantined_or_sealed_not_accepted"||!hex(t.receipt_hash,64))fail("missing_trusted_stop_receipt");
   l.status="released"; // never refund reservations; no artifact acceptance inferred
  }
  result=l;
 }else if(action==="sweep"){
  if(!exact(request,"action request_id expected_revision"))fail("invalid_sweep");
 }else fail("unknown_action");
 if(!nat(s.revision+1))fail("revision_exhausted");
 s.revision++;s.used_request_ids.push(request.request_id);
 return {ok:true,status:"candidate_transition_requires_atomic_host_commit",state:s,lease:result?copy(result):null,dispatch_allowed:false,production_authorized:false};
 }catch(e){return reject(e.message);}
}
function checkCandidateWrite(state,host,lease_id,fence,paths){
 // Advisory candidate check only. Host must enforce real filesystem/process/remote fencing.
 const deny=reason=>({ok:false,reason,dispatch_allowed:false});
 try{
 const l=state.leases.find(x=>x.id===lease_id);
 if(host.kind!=="synthetic_trusted_host_fixture"||!l||l.status!=="active"||host.principal!==l.owner||fence!==l.fence||host.now<state.highwater_time||host.now>=l.expires_at||host.baseline!==state.baseline||host.environment!==state.environment||host.registry!==state.registry||host.freeze_receipt!==state.freeze_receipt||host.authority_epoch!==state.authority_epoch||host.binding?.binding_hash!==l.binding_hash||host.now>=host.binding.ready_until)return deny("stale_or_unbound_lease");
 if(!Array.isArray(paths)||!paths.length||paths.some(p=>typeof p!=="string"||p.length>240||!p.split("/").every(y=>/^[a-z0-9_-][a-z0-9_.-]*$/.test(y)&&!y.endsWith(".")&&!/^(con|prn|aux|nul|com[0-9]|lpt[0-9])(?:\.|$)/.test(y))||!l.paths.some(q=>p===q||p.startsWith(q+"/"))))return deny("write_scope");
 return {ok:true,status:"candidate_write_scope_only",dispatch_allowed:false};
 }catch(e){return deny(e.message);}
}
function selfTest(){
 const clone=x=>JSON.parse(JSON.stringify(x)),h="a".repeat(64),git="b".repeat(40),budget=(wall_seconds=100,compute_units=10,storage_bytes=100)=>({wall_seconds,compute_units,storage_bytes,external_spend_cents:0});
 function fixture(){
  const state={kind:"candidate_lease_state_v1",revision:0,highwater_time:100,baseline:git,environment:h,registry:h,freeze_receipt:h,authority_epoch:1,limits:budget(500,50,500),reserved:budget(0,0,0),max_active:2,max_lease_seconds:60,next_fence:1,leases:[],used_request_ids:[]};
  const host={kind:"synthetic_trusted_host_fixture",now:100,principal:"producer",baseline:git,environment:h,registry:h,freeze_receipt:h,authority_epoch:1,binding:{packet:"P1",binding_hash:h,principal:"producer",baseline:git,environment:h,registry:h,freeze_receipt:h,authority_epoch:1,mode:"final",workspace:"final",paths:["production/features/f1"],allowed_paths:["production/features"],allocation:budget(),attempt:1,approach:1,ready_until:200,readiness_receipt:h,command_receipt:h,isolation_receipt:h,capability_receipt:h},stop_receipt:null};
  const request={action:"acquire",request_id:"r1",expected_revision:0,lease_id:"l1",packet:"P1",duration_seconds:30,binding_hash:h};
  return {state,host,request};
 }
 const first=fixture(),a=leaseTransition(first.state,first.request,first.host);
 const positives=[{id:"acquire",pass:a.ok&&a.lease.fence===1&&a.state.reserved.wall_seconds===100&&!a.dispatch_allowed}];
 const second=fixture();second.state=a.state;second.request={...second.request,expected_revision:1,request_id:"r2",lease_id:"l2",packet:"P2"};second.host.binding.packet="P2";second.host.binding.paths=["production/features/f2"];
 const b=leaseTransition(second.state,second.request,second.host);positives.push({id:"disjoint_acquire",pass:b.ok&&b.lease.fence===2});
 const renewal={action:"renew",request_id:"r3",expected_revision:1,lease_id:"l1",fence:1,duration_seconds:40};
 const renewHost=clone(first.host);renewHost.now=110;
 const renewed=leaseTransition(a.state,renewal,renewHost);positives.push({id:"renew",pass:renewed.ok&&renewed.lease.expires_at===150&&renewed.state.reserved.wall_seconds===100});
 const sweepHost=clone(first.host);sweepHost.now=130;
 const swept=leaseTransition(a.state,{action:"sweep",request_id:"r4",expected_revision:1},sweepHost);positives.push({id:"expiry_quarantine",pass:swept.ok&&swept.state.leases[0].status==="quarantined"});
 const stopHost=clone(sweepHost);stopHost.principal="supervisor";stopHost.stop_receipt={lease_id:"l1",fence:1,worker:"P1",owner:"producer",baseline:git,environment:h,authority_epoch:1,supervisor:"supervisor",stopped_at:130,artifact_disposition:"quarantined_or_sealed_not_accepted",receipt_hash:h};
 const releaseReq={action:"release",request_id:"r5",expected_revision:2,lease_id:"l1",fence:1};
 const released=leaseTransition(swept.state,releaseReq,stopHost);positives.push({id:"release_no_refund",pass:released.ok&&released.lease.status==="released"&&released.state.reserved.wall_seconds===100});
 const retry=fixture();retry.state=released.state;retry.host.now=130;retry.host.binding.attempt=2;retry.request={...retry.request,request_id:"r6",expected_revision:3,lease_id:"l3"};
 const retried=leaseTransition(retry.state,retry.request,retry.host);positives.push({id:"retry_new_fence",pass:retried.ok&&retried.lease.fence===2&&retried.state.reserved.wall_seconds===200});
 const prov=fixture();prov.host.binding.mode="provisional";prov.host.binding.workspace="ws1";prov.host.binding.paths=["provisional/ws1/output"];prov.host.binding.allowed_paths=["provisional/ws1"];const pr=leaseTransition(prov.state,prov.request,prov.host);positives.push({id:"isolated_candidate",pass:pr.ok&&pr.lease.mode==="provisional"});
 positives.push({id:"leased_write",pass:checkCandidateWrite(a.state,first.host,"l1",1,["production/features/f1/file.rs"]).ok});
 const badAcquire=[
 ["no_host",x=>x.host.kind="agent_claim"],["missing_freeze",x=>x.host.freeze_receipt=null],["stale_baseline",x=>x.host.baseline="c".repeat(40)],["stale_environment",x=>x.host.environment="c".repeat(64)],["stale_epoch",x=>x.host.authority_epoch=2],["clock_rollback",x=>x.host.now=99],["stale_revision",x=>x.request.expected_revision=1],["missing_binding",x=>x.host.binding=null],["wrong_principal",x=>x.host.principal="other"],["expired_readiness",x=>x.host.binding.ready_until=100],["missing_command",x=>x.host.binding.command_receipt=null],["missing_isolation",x=>x.host.binding.isolation_receipt=null],["missing_capability",x=>x.host.binding.capability_receipt=null],["external_spend",x=>x.host.binding.allocation.external_spend_cents=1],["unknown_budget",x=>x.host.binding.allocation.compute_units=null],["resource_overcommit",x=>x.host.binding.allocation.compute_units=51],["path_escape",x=>x.host.binding.paths=["production/features/../other"]],["case_alias",x=>x.host.binding.paths=["production/features/F1"]],["windows_device",x=>x.host.binding.paths=["production/features/con.txt"]],["trailing_dot",x=>x.host.binding.paths=["production/features/f1."]],["outside_allowed",x=>x.host.binding.paths=["production/other"]],["provisional_leak",x=>{x.host.binding.mode="provisional";x.host.binding.workspace="ws1";}],["retry_skip",x=>x.host.binding.attempt=2],["retry_cap",x=>x.host.binding.attempt=4],["approach_cap",x=>x.host.binding.approach=3],["lease_exceeds_wall",x=>x.host.binding.allocation.wall_seconds=20],["lease_exceeds_readiness",x=>x.host.binding.ready_until=120],["forged_reserved",x=>x.state.reserved.compute_units=5]];
 const negatives=badAcquire.map(([id,mut])=>{const x=fixture();mut(x);const r=leaseTransition(x.state,x.request,x.host);return{id,detected:!r.ok&&r.state===null&&!r.dispatch_allowed,reason:r.reason};});
 const test=(id,s,q,h)=>{const r=leaseTransition(s,q,h);negatives.push({id,detected:!r.ok&&r.state===null&&!r.dispatch_allowed,reason:r.reason});};
 const conflict=clone(second);conflict.host.binding.paths=["production/features/f1/sub"];test("nested_overlap",conflict.state,conflict.request,conflict.host);
 const same=clone(second);same.request.packet="P1";same.host.binding.packet="P1";test("same_packet",same.state,same.request,same.host);
 const replay=clone(first);replay.request.expected_revision=1;test("replayed_request",a.state,replay.request,replay.host);
 test("stale_cas",a.state,first.request,first.host);
 const expired=clone(conflict);expired.state=swept.state;expired.host.now=130;expired.request.expected_revision=2;test("expired_worker_still_holds_scope",expired.state,expired.request,expired.host);
 const full=clone(second);full.state=b.state;full.request.expected_revision=2;full.request.request_id="r7";full.request.lease_id="l7";full.request.packet="P7";full.host.binding.packet="P7";full.host.binding.paths=["production/features/f7"];test("concurrency_cap",full.state,full.request,full.host);
 test("renew_expired",a.state,renewal,sweepHost);
 test("renew_wrong_fence",a.state,{...renewal,fence:2},renewHost);
 test("renew_over_budget",a.state,{...renewal,duration_seconds:60},{...renewHost,now:125,binding:{...renewHost.binding,ready_until:180}});
 test("release_without_stop",swept.state,releaseReq,sweepHost);
 const self=clone(stopHost);self.principal="producer";self.stop_receipt.supervisor="producer";test("self_stop_certification",swept.state,releaseReq,self);
 test("release_stale_fence",swept.state,{...releaseReq,fence:2},stopHost);
 const wrong=clone(stopHost);wrong.stop_receipt.artifact_disposition="accepted";test("release_as_acceptance",swept.state,releaseReq,wrong);
 for(const [id,s,h,p,fence] of [["write_outside",a.state,first.host,["production/features/f2"],1],["write_stale_fence",a.state,first.host,["production/features/f1"],2],["write_expired",a.state,sweepHost,["production/features/f1"],1],["write_quarantined",swept.state,sweepHost,["production/features/f1"],1],["write_released",released.state,sweepHost,["production/features/f1"],1],["provisional_final_write",pr.state,prov.host,["production/features/f1"],1]]){
  const r=checkCandidateWrite(s,h,"l1",fence,p);negatives.push({id,detected:!r.ok&&!r.dispatch_allowed,reason:r.reason});
 }
 return {ok:positives.every(x=>x.pass)&&negatives.every(x=>x.detected),positives,negatives,production_authorized:false,actual_leases:0,dispatch_allowed:false};
}
export {leaseTransition,checkCandidateWrite,selfTest};
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){const r=selfTest();console.log(JSON.stringify(r,null,2));if(!r.ok)process.exitCode=1;}
