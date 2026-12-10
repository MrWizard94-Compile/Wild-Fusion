// Candidate content-addressed decision verifier. No authority issuer, no dispatch.
// Trusted host MUST independently authenticate current, non-revoked snapshot digest and phase.
// Never derive trust from the run, evidence objects, or agent assertions. This verifies byte identity and scoped assertions, not truth, source completeness or actual identity.
// Canonical JSON v1: sorted keys, exact JS JSON serialization, no duplicate keys or insignificant whitespace. Text artifacts only; binary resolver pending.
// Scorer copied (renamed) from planning/tools/validate-prefreeze-decision-execution.mjs blob 384bc4bfc6d5091108025af31dc5a18c42be7362; historical validator unchanged.
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';
const sha256=s=>createHash('sha256').update(s,'utf8').digest('hex');
function canonical(x){
 if(x===null||typeof x==="boolean"||typeof x==="string")return JSON.stringify(x);
 if(typeof x==="number"&&Number.isFinite(x)&&!Object.is(x,-0))return JSON.stringify(x);
 if(Array.isArray(x))return "["+x.map(canonical).join(",")+"]";
 if(x&&typeof x==="object"&&(Object.getPrototypeOf(x)===Object.prototype||Object.getPrototypeOf(x)===null))return "{"+Object.keys(x).sort().map(k=>JSON.stringify(k)+":"+canonical(x[k])).join(",")+"}";
 throw Error("noncanonical_value");
}
function scoreBound(contract,run){
 const bad=reason=>({status:"inconclusive",reason,recommendation:null,authority_accepted:false});
 const hash=s=>typeof s==="string"&&/^[a-f0-9]{64}$/.test(s);
 if(!run||run.decision!==contract.id||!hash(run.procedure_hash)||!hash(run.fixture_hash)||!hash(run.rubric_hash)||!hash(run.budget_hash)||!hash(run.scope_hash)||!hash(run.preregistration_receipt)||!Array.isArray(run.expected_options)||!run.expected_options.length||new Set(run.expected_options).size!==run.expected_options.length||run.expected_options.some(x=>typeof x!=="string"||!x)||!Array.isArray(run.expected_gates)||!run.expected_gates.length||new Set(run.expected_gates).size!==run.expected_gates.length||run.expected_gates.some(x=>typeof x!=="string"||!x)||!Array.isArray(run.options))return bad("procedure_not_preregistered");
 const eq=(a,b)=>JSON.stringify([...a].sort())===JSON.stringify([...b].sort());
 if(!eq(run.expected_options,run.options.map(x=>x.id)))return bad("option_inventory_mismatch");
 const scored=[],excluded=[],unknown=[];
 for(const o of run.options){
 if(!Array.isArray(o.gates)||!eq(run.expected_gates,o.gates.map(x=>x.id))||o.gates.some(g=>!["pass","fail","unknown"].includes(g.verdict))){unknown.push(o.id);continue;}
 if(o.gates.some(g=>g.verdict==="fail"&&hash(g.evidence)&&hash(g.independent_review))){excluded.push(o.id);continue;}
 if(o.gates.some(g=>g.verdict!=="pass"||!hash(g.evidence)||!hash(g.independent_review))){unknown.push(o.id);continue;}
 if(!Array.isArray(o.scores)||!eq(contract.criteria.map(x=>x.id),o.scores.map(x=>x.id))||o.scores.some(s=>!Number.isInteger(s.value)||s.value<0||s.value>5||!hash(s.evidence)||!hash(s.independent_review))||!Number.isFinite(o.lifecycle_risk)||o.lifecycle_risk<0||!Number.isFinite(o.cost_rework)||o.cost_rework<0||!hash(o.tie_evidence)){unknown.push(o.id);continue;}
 scored.push({id:o.id,score:contract.criteria.reduce((s,c)=>s+c.weight*o.scores.find(x=>x.id===c.id).value,0)/5,risk:o.lifecycle_risk,cost:o.cost_rework,default:o.id===run.registered_default_option});
 }
 if(unknown.length)return{...bad("unknown_option_evidence"),excluded,unknown,scored};
 if(!scored.length)return{status:"all_options_failed",recommendation:null,excluded,unknown,scored,authority_accepted:false};
 if(run.registered_default_option!==null&&!run.expected_options.includes(run.registered_default_option))return bad("unknown_default");
 scored.sort((a,b)=>b.score-a.score||a.risk-b.risk||a.cost-b.cost||Number(b.default)-Number(a.default)||(a.id<b.id?-1:a.id>b.id?1:0));
 return{status:contract.authority==="X"?"external_authority_required":"recommendation_only",recommendation:scored[0].id,scored,excluded,unknown,authority_accepted:false};
}

function verifyBoundDecision({contract,run,trust,objects},digest){
 const bad=reason=>({status:"inconclusive",reason,recommendation:null,authority_accepted:false,dispatch_allowed:false});
 try{
 const fail=m=>{throw Error(m)},h=x=>typeof x==="string"&&/^[a-f0-9]{64}$/.test(x),str=x=>typeof x==="string"&&x.length>0&&x.length<=256;
 const exact=(x,fields)=>x&&typeof x==="object"&&!Array.isArray(x)&&JSON.stringify(Object.keys(x).sort())===JSON.stringify(fields.split(" ").sort()),same=(a,b)=>canonical(a)===canonical(b),unique=x=>Array.isArray(x)&&x.length>0&&x.length<=4096&&x.every(str)&&new Set(x).size===x.length,eqSet=(a,b)=>unique(a)&&unique(b)&&same([...a].sort(),[...b].sort());
 const readRaw=id=>{if(!h(id)||!objects||!Object.prototype.hasOwnProperty.call(objects,id))fail("missing_object");const raw=objects[id];if(typeof raw!=="string"||raw.length>2000000||digest(raw)!==id)fail("object_digest_mismatch");return raw;};
 const read=id=>{const raw=readRaw(id);let val;try{val=JSON.parse(raw)}catch{fail("invalid_json");}if(canonical(val)!==raw)fail("noncanonical_json");return val;};
 if(!exact(trust,"snapshot_hash expected_decision expected_gate")||!h(trust.snapshot_hash)||!str(trust.expected_decision)||!str(trust.expected_gate))fail("missing_trusted_anchor");
 if(!contract||!run||contract.id!==trust.expected_decision||run.decision!==contract.id||!["A0","A1","A2","X"].includes(contract.authority)||!Array.isArray(contract.value_gates)||!contract.value_gates.includes(trust.expected_gate))fail("decision_or_phase_scope");
 if(!Array.isArray(contract.criteria)||!contract.criteria.length||contract.criteria.reduce((n,c)=>n+c.weight,0)!==100||contract.criteria.some(c=>!str(c.id)||!Number.isInteger(c.weight)||c.weight<=0)||!unique(contract.criteria.map(c=>c.id)))fail("invalid_contract_criteria");
 const snapshot=read(trust.snapshot_hash);
 if(!exact(snapshot,"kind decision gate contract_hash procedure_hash preregistration_receipt evidence_receipts review_receipts")||snapshot.kind!=="decision_trust_snapshot_v1"||snapshot.decision!==contract.id||snapshot.gate!==trust.expected_gate||snapshot.contract_hash!==digest(canonical(contract))||!h(snapshot.procedure_hash)||!h(snapshot.preregistration_receipt)||!unique(snapshot.evidence_receipts)||!unique(snapshot.review_receipts)||snapshot.evidence_receipts.some(x=>!h(x))||snapshot.review_receipts.some(x=>!h(x)))fail("trusted_snapshot_scope");
 const procedure=read(snapshot.procedure_hash),approval=read(snapshot.preregistration_receipt);
 if(!exact(procedure,"kind decision gate contract_hash options hard_gates criteria default_option fixture_hash rubric_hash budget_hash scope_hash")||procedure.kind!=="decision_procedure_v1"||procedure.decision!==contract.id||procedure.gate!==trust.expected_gate||procedure.contract_hash!==snapshot.contract_hash||!unique(procedure.options)||!unique(procedure.hard_gates)||!eqSet(procedure.criteria,contract.criteria.map(c=>c.id))||(procedure.default_option!==null&&!procedure.options.includes(procedure.default_option))||["fixture_hash","rubric_hash","budget_hash","scope_hash"].some(k=>!h(procedure[k])))fail("invalid_bound_procedure");
 if(!exact(approval,"kind decision gate contract_hash procedure_hash authority actor independent_reviewer verdict")||approval.kind!=="procedure_approval_v1"||approval.decision!==contract.id||approval.gate!==trust.expected_gate||approval.contract_hash!==snapshot.contract_hash||approval.procedure_hash!==snapshot.procedure_hash||approval.authority!==contract.authority||!str(approval.actor)||!str(approval.independent_reviewer)||approval.actor===approval.independent_reviewer||approval.verdict!=="approved")fail("preregistration_scope");
 for(const k of ["fixture_hash","rubric_hash","budget_hash","scope_hash"]){if(run[k]!==procedure[k])fail("procedure_field_mismatch:"+k);readRaw(procedure[k]);}
 if(run.procedure_hash!==snapshot.procedure_hash||run.preregistration_receipt!==snapshot.preregistration_receipt||!eqSet(run.expected_options,procedure.options)||!eqSet(run.expected_gates,procedure.hard_gates)||run.registered_default_option!==procedure.default_option||!Array.isArray(run.options)||!eqSet(run.options.map(x=>x.id),procedure.options))fail("procedure_inventory_mismatch");
 const evidenceSet=new Set(snapshot.evidence_receipts),reviewSet=new Set(snapshot.review_receipts),usedEvidence=new Set(),usedReview=new Set();
 const resolve=(evId,revId,option,kind,item,value)=>{
  if(!evidenceSet.has(evId)||!reviewSet.has(revId)||usedEvidence.has(evId)||usedReview.has(revId))fail("receipt_untrusted_or_reused");
  const ev=read(evId),rev=read(revId);
  if(!exact(ev,"kind decision gate procedure_hash option evidence_kind item value artifact_hash actor")||ev.kind!=="decision_evidence_v1"||ev.decision!==contract.id||ev.gate!==trust.expected_gate||ev.procedure_hash!==snapshot.procedure_hash||ev.option!==option||ev.evidence_kind!==kind||ev.item!==item||!same(ev.value,value)||!str(ev.actor)||!h(ev.artifact_hash))fail("evidence_scope_or_value");
  if(!exact(rev,"kind decision gate procedure_hash evidence_hash artifact_hash reviewer verdict")||rev.kind!=="independent_review_v1"||rev.decision!==contract.id||rev.gate!==trust.expected_gate||rev.procedure_hash!==snapshot.procedure_hash||rev.evidence_hash!==evId||rev.artifact_hash!==ev.artifact_hash||!str(rev.reviewer)||rev.reviewer===ev.actor||rev.verdict!=="verified")fail("review_scope_or_independence");
  readRaw(ev.artifact_hash);usedEvidence.add(evId);usedReview.add(revId);
 };
 for(const o of run.options){
  if(!o||!Array.isArray(o.gates)||!eqSet(o.gates.map(g=>g.id),procedure.hard_gates))fail("hard_gate_inventory_mismatch");
  for(const g of o.gates){if(!["pass","fail"].includes(g.verdict))fail("inconclusive_hard_gate");resolve(g.evidence,g.independent_review,o.id,"hard_gate",g.id,g.verdict);}
  if(o.gates.some(g=>g.verdict==="fail"))continue;
  if(!Array.isArray(o.scores)||!eqSet(o.scores.map(s=>s.id),procedure.criteria))fail("criterion_inventory_mismatch");
  for(const s of o.scores){if(!Number.isInteger(s.value)||s.value<0||s.value>5)fail("invalid_score");resolve(s.evidence,s.independent_review,o.id,"criterion",s.id,s.value);}
  if(!Number.isFinite(o.lifecycle_risk)||o.lifecycle_risk<0||!Number.isFinite(o.cost_rework)||o.cost_rework<0)fail("invalid_tie_value");
  resolve(o.tie_evidence,o.tie_review,o.id,"tie_break","risk_cost",{lifecycle_risk:o.lifecycle_risk,cost_rework:o.cost_rework});
 }
 return {...scoreBound(contract,run),trust_boundary:"host_supplied_snapshot_verified_structure_and_bytes",authority_accepted:false,dispatch_allowed:false};
 }catch(e){return bad(e.message);}
}
function runFixtures(digest){
 const clone=x=>JSON.parse(JSON.stringify(x));
 function build(authority="A2",failA=false){
  const objects={},put=x=>{const raw=typeof x==="string"?x:canonical(x),id=digest(raw);objects[id]=raw;return id;};
  const decision=authority==="X"?"D-39":"D-01",gate=authority==="X"?"M11":"M5";
  const contract={id:decision,authority,value_gates:[gate],source_gate:gate,phase_class:authority==="X"?"external_authority_at_declared_gate":"postfreeze_value_with_prefreeze_contract",criteria:[{id:"C01",weight:60},{id:"C02",weight:40}]},ch=digest(canonical(contract));
  const p={kind:"decision_procedure_v1",decision,gate,contract_hash:ch,options:["A","B"],hard_gates:["H1","H2"],criteria:["C01","C02"],default_option:"B",fixture_hash:put("fixture"),rubric_hash:put("rubric"),budget_hash:put("budget"),scope_hash:put("scope")},ph=put(p);
  const pr=put({kind:"procedure_approval_v1",decision,gate,contract_hash:ch,procedure_hash:ph,authority,actor:"authority-1",independent_reviewer:"approval-reviewer",verdict:"approved"}),evs=[],revs=[];
  const evidence=(option,kind,item,value)=>{const artifact_hash=put({option,kind,item,value}),evidence=put({kind:"decision_evidence_v1",decision,gate,procedure_hash:ph,option,evidence_kind:kind,item,value,artifact_hash,actor:"producer-"+option}),independent_review=put({kind:"independent_review_v1",decision,gate,procedure_hash:ph,evidence_hash:evidence,artifact_hash,reviewer:"reviewer-"+option,verdict:"verified"});evs.push(evidence);revs.push(independent_review);return {evidence,independent_review};};
  const option=(id,value)=>{const gates=p.hard_gates.map(item=>{const verdict=failA&&id==="A"&&item==="H1"?"fail":"pass";return {id:item,verdict,...evidence(id,"hard_gate",item,verdict)};});if(gates.some(g=>g.verdict==="fail"))return{id,gates};const scores=p.criteria.map(item=>({id:item,value,...evidence(id,"criterion",item,value)})),tie=evidence(id,"tie_break","risk_cost",{lifecycle_risk:1,cost_rework:1});return{id,gates,scores,lifecycle_risk:1,cost_rework:1,tie_evidence:tie.evidence,tie_review:tie.independent_review};};
  const run={decision,procedure_hash:ph,fixture_hash:p.fixture_hash,rubric_hash:p.rubric_hash,budget_hash:p.budget_hash,scope_hash:p.scope_hash,preregistration_receipt:pr,expected_options:p.options.slice(),expected_gates:p.hard_gates.slice(),registered_default_option:p.default_option,options:[option("A",4),option("B",3)]};
  const trust={snapshot_hash:put({kind:"decision_trust_snapshot_v1",decision,gate,contract_hash:ch,procedure_hash:ph,preregistration_receipt:pr,evidence_receipts:evs,review_receipts:revs}),expected_decision:decision,expected_gate:gate};return {contract,run,trust,objects};
 }
 const base=build(),positive=verifyBoundDecision(base,digest),external=verifyBoundDecision(build("X"),digest),failedGate=verifyBoundDecision(build("A2",true),digest);
 const omitOption=x=>{x.run.expected_options.shift();x.run.options.shift();},omitGate=x=>{x.run.expected_gates.pop();x.run.options.forEach(o=>o.gates.pop());};
 const old=[omitOption,omitGate].map(mut=>{const x=clone(base);mut(x);return scoreBound(x.contract,x.run).status==="recommendation_only";});
 const resnapshot=(x,fn)=>{const s=JSON.parse(x.objects[x.trust.snapshot_hash]);fn(s);const raw=canonical(s),id=digest(raw);x.objects[id]=raw;x.trust.snapshot_hash=id;};
 const rereceipt=(x,key,oldId,fn)=>{const r=JSON.parse(x.objects[oldId]);fn(r);const raw=canonical(r),id=digest(raw);x.objects[id]=raw;resnapshot(x,s=>s[key]=s[key].map(z=>z===oldId?id:z));return id;};
 const tests=[
 ["consistent_option_omission",omitOption],["consistent_gate_omission",omitGate],["missing_anchor",x=>delete x.trust],["wrong_anchor",x=>x.trust.snapshot_hash="0".repeat(64)],["wrong_phase",x=>x.trust.expected_gate="M2"],["cross_decision",x=>x.contract.id="D-02"],["contract_weight_change",x=>{x.contract.criteria[0].weight=50;x.contract.criteria[1].weight=50;}],["procedure_bytes_changed",x=>x.objects[x.run.procedure_hash]+=" "],...["procedure_hash","preregistration_receipt","fixture_hash","rubric_hash","budget_hash","scope_hash"].map(k=>[k+"_substitute",x=>x.run[k]="a".repeat(64)]),["default_substitute",x=>x.run.registered_default_option="A"],["duplicate_option",x=>x.run.options[1].id="A"],["duplicate_gate",x=>x.run.options[0].gates[1].id="H1"],["score_changed",x=>x.run.options[0].scores[0].value=5],["verdict_changed",x=>x.run.options[0].gates[0].verdict="fail"],["unknown_gate",x=>x.run.options[0].gates[0].verdict="unknown"],["tie_changed",x=>x.run.options[0].cost_rework=0],["missing_review",x=>delete x.run.options[0].scores[0].independent_review],["cross_option_receipt",x=>{const a=x.run.options[0].gates[0],b=x.run.options[1].gates[0];a.evidence=b.evidence;a.independent_review=b.independent_review;}],["missing_artifact",x=>delete x.objects[JSON.parse(x.objects[x.run.options[0].gates[0].evidence]).artifact_hash]],["artifact_changed",x=>x.objects[JSON.parse(x.objects[x.run.options[0].gates[0].evidence]).artifact_hash]="changed"],["review_self",x=>{const g=x.run.options[0].gates[0],ev=JSON.parse(x.objects[g.evidence]);g.independent_review=rereceipt(x,"review_receipts",g.independent_review,r=>r.reviewer=ev.actor);}],["review_wrong_artifact",x=>{const g=x.run.options[0].gates[0];g.independent_review=rereceipt(x,"review_receipts",g.independent_review,r=>r.artifact_hash="f".repeat(64));}],["untrusted_evidence",x=>resnapshot(x,s=>s.evidence_receipts.shift())],["untrusted_review",x=>resnapshot(x,s=>s.review_receipts.shift())],["duplicate_json_key",x=>{const raw=x.objects[x.trust.snapshot_hash].replace("{","{\"kind\":\"fake\",");const id=digest(raw);x.objects[id]=raw;x.trust.snapshot_hash=id;}],["noncanonical_json",x=>{const raw=x.objects[x.trust.snapshot_hash]+" ",id=digest(raw);x.objects[id]=raw;x.trust.snapshot_hash=id;}],["missing_criterion",x=>x.run.options[0].scores.pop()],["missing_tie_review",x=>delete x.run.options[0].tie_review]];
 const negatives=tests.map(([id,mut])=>{const x=clone(base);mut(x);const r=verifyBoundDecision(x,digest);return{id,detected:r.status==="inconclusive"&&r.recommendation===null&&!r.authority_accepted&&!r.dispatch_allowed,reason:r.reason};});
 return {ok:positive.status==="recommendation_only"&&positive.recommendation==="A"&&external.status==="external_authority_required"&&!external.authority_accepted&&failedGate.status==="recommendation_only"&&failedGate.recommendation==="B"&&old.every(Boolean)&&negatives.every(x=>x.detected),positive,external,failedGate,old_omission_vulnerabilities_reproduced:old,negatives,freeze_authorized:false,actual_trusted_anchor_available:false};
}
export function evaluateVerifiedDecision(input){return verifyBoundDecision(input,sha256);}
export function selfTest(){return runFixtures(sha256);}
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){const r=selfTest();console.log(JSON.stringify(r,null,2));if(!r.ok)process.exitCode=1;}
