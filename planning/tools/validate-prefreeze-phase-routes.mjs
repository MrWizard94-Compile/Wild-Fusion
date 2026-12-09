// Candidate phase-routing verification; no authority promotion.
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
function validate(old,n,req,packet,baseline,pinMap){
 const e=[];const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);const rank=x=>/^M\d+$/.test(x)?Number(x.slice(1)):NaN;const pk=new Map(packet.rows.map(x=>[x.id,x]));const requirements=new Set(req.requirements.map(x=>x.id));const existing=new Map(old.existing_cases.map(x=>[x.id,x]));const ids=new Set();
 const fail=(code,id)=>e.push(code+":"+id);
 if(!eq(old.existing_cases,n.existing_cases))fail("REGISTERED_DRIFT","97");
 if(n.additional_direct_cases.length!==29||n.inspector_variant_bindings.length!==12||n.foundation_fixture_bindings.length!==2)fail("COUNT","overlay");
 const prior=new Map(old.additional_direct_cases.map(x=>[x.id,x]));
 for(const c of n.additional_direct_cases){const o=prior.get(c.id);if(!o||ids.has(c.id)||existing.has(c.id))fail("CASE_ID",c.id);ids.add(c.id);if(!o||!["owner_wp","gate","requirements","setup","expected","negative_control","owner_routes","contributor_routes"].every(k=>eq(c[k],o[k])))fail("CASE_DRIFT",c.id);if(c.verdict!==null||c.status!=="draft_registration_candidate_not_adopted")fail("FALSE_ACCEPTANCE",c.id);for(const q of c.requirements)if(!requirements.has(q))fail("REQ",q);
 for(const r of [...c.owner_routes,...c.contributor_routes]){const a=pk.get(r.work_id),b=pk.get(r.review_id);if(!a||!b||a.parent!==r.parent||b.parent!==r.parent||r.work_id===r.review_id||!b.depends_on.includes(r.work_id))fail("PACKET_ROUTE",c.id+"/"+r.review_id);if(!Number.isFinite(rank(r.phase))||rank(r.phase)>rank(c.full_clause_completion_phase_candidate))fail("COMPLETION_PHASE",c.id);}
 if(rank(c.gate)>rank(c.full_clause_completion_phase_candidate))fail("COMPLETION_PHASE",c.id);
 if(!eq(c.owner_gate_prerequisite_routes,c.contributor_routes.filter(r=>rank(r.phase)<=rank(c.gate)))||!eq(c.later_clause_routes,c.contributor_routes.filter(r=>rank(r.phase)>rank(c.gate))))fail("FUTURE_PREREQUISITE",c.id);
 }
 const covered=new Set([...n.existing_cases,...n.additional_direct_cases].flatMap(c=>c.requirements??[]));for(const q of requirements)if(!covered.has(q))fail("UNCOVERED",q);
 const oldVariants=new Map(old.inspector_variant_bindings.map(x=>[x.id,x]));const scopes=[];
 for(const v of n.inspector_variant_bindings){const o=oldVariants.get(v.id);if(!o||!["ux_owner","m7_machines","provider_routes","case_routes","proposed_logical_write_scope","existing_asset_parent"].every(k=>eq(o[k],v[k])))fail("VARIANT_DRIFT",v.id);if(v.actual_write_lease!==null||v.existing_asset_slot_transfer!==false||v.verdict!==null)fail("LEASE_OR_ASSET",v.id);if(scopes.some(s=>s.startsWith(v.proposed_logical_write_scope)||v.proposed_logical_write_scope.startsWith(s)))fail("SCOPE_OVERLAP",v.id);scopes.push(v.proposed_logical_write_scope);
 for(const c of v.case_routes){const x=existing.get(c.id);if(!x||x.owner_wp!==c.registered_owner||x.gate!==c.gate)fail("CASE_ROUTE",v.id+"/"+c.id);}
 if(!eq(v.owner_gate_case_routes,v.case_routes.filter(r=>rank(r.gate)<=7))||!eq(v.later_regression_case_routes,v.case_routes.filter(r=>rank(r.gate)>7)))fail("VARIANT_FUTURE",v.id);}
 for(const r of n.earlier_owner_rerun_bindings){const o=old.earlier_owner_rerun_bindings.find(x=>x.id===r.id);if(!o||!eq([...r.gate_rerun_contributors,...r.later_regression_contributors].sort(),[...o.gate_rerun_contributors].sort()))fail("RERUN_LOSS",r.id);for(const id of [...r.gate_rerun_contributors,...r.later_regression_contributors])if(!pk.has(id))fail("RERUN_PACKET",id);for(const id of r.gate_rerun_contributors)if(Number(id.match(/^M(\d+)P/)?.[1])>rank(r.gate))fail("RERUN_FUTURE",id);for(const id of r.later_regression_contributors)if(Number(id.match(/^M(\d+)P/)?.[1])<=rank(r.gate))fail("RERUN_LATE",id);if(r.actual_command!==null||r.verdict!==null)fail("FALSE_ACCEPTANCE",r.id);}
 if(!eq(n.foundation_fixture_bindings,old.foundation_fixture_bindings)||!eq(n.deferred_exclusion_binding,old.deferred_exclusion_binding))fail("FOUNDATION_OR_DEFERRED_DRIFT","overlay");
 for(const p of [...baseline.registries,...baseline.historical_registries,...baseline.source_documents,...n.inputs])if(pinMap.get(p.path)!==p.blob)fail("PIN_DRIFT",p.path);
 if(n.summary.registered_authoritative_new_cases!==0||n.summary.actual_leases!==0||n.summary.independent_accepted!==0||baseline.freeze.accepted||baseline.freeze.production_authorized)fail("FALSE_AUTHORITY","summary");
 return e.sort();
}
const read=p=>JSON.parse(readFileSync(p,'utf8'));
const paths=["planning/prefreeze-phase-case-bindings.v0.2.json","planning/requirements.v0.9.json","planning/obligation-packet-index.v0.1.json","planning/current-baseline.v0.41.json","planning/preflight-closure-contracts.v0.1.json"];
const [old,req,packet,baseline]=paths.slice(0,4).map(read);
const n=read('planning/prefreeze-phase-case-bindings.v0.3.json');
const pins=[...baseline.registries,...baseline.historical_registries,...baseline.source_documents,...n.inputs];
const pinMap=new Map();for(const p of pins){const bytes=readFileSync(p.path);pinMap.set(p.path,createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'));}
const errors=validate(old,n,req,packet,baseline,pinMap);
const repeat=JSON.stringify(errors)===JSON.stringify(validate(old,n,req,packet,baseline,pinMap));
const mutants=[["premature_completion","COMPLETION_PHASE",x=>x.additional_direct_cases.find(c=>c.id==="RC-R-092").full_clause_completion_phase_candidate="M8"],\n["future_prerequisite","FUTURE_PREREQUISITE",x=>x.additional_direct_cases.find(c=>c.id==="RC-R-092").owner_gate_prerequisite_routes.push(x.additional_direct_cases.find(c=>c.id==="RC-R-092").later_clause_routes[0])],\n["future_rerun","RERUN_FUTURE",x=>{let r=x.earlier_owner_rerun_bindings[0];r.gate_rerun_contributors.push(r.later_regression_contributors.pop())}],\n["future_inspector","VARIANT_FUTURE",x=>{let v=x.inspector_variant_bindings.find(v=>v.later_regression_case_routes.length);v.owner_gate_case_routes.push(v.later_regression_case_routes.pop())}],\n["asset_transfer","LEASE_OR_ASSET",x=>x.inspector_variant_bindings[0].existing_asset_slot_transfer=true],\n["forged_verdict","FALSE_ACCEPTANCE",x=>x.additional_direct_cases[0].verdict="pass"],\n["registered_owner","REGISTERED_DRIFT",x=>x.existing_cases[0].owner_wp="FAKE"],\n["dropped_requirement","CASE_DRIFT",x=>x.additional_direct_cases[0].requirements=[]],\n["pin_drift","PIN_DRIFT",x=>x.inputs[0].blob="0".repeat(40)],\n["scope_overlap","SCOPE_OVERLAP",x=>x.inspector_variant_bindings[1].proposed_logical_write_scope=x.inspector_variant_bindings[0].proposed_logical_write_scope],\n["foundation_promotion","FOUNDATION_OR_DEFERRED_DRIFT",x=>x.foundation_fixture_bindings[0].verdict="pass"],\n["false_registration","FALSE_AUTHORITY",x=>x.summary.registered_authoritative_new_cases=29]];
const negative_controls=mutants.map(([id,expected,mutate])=>{const x=JSON.parse(JSON.stringify(n));mutate(x);return{id,expected,detected:validate(old,x,req,packet,baseline,pinMap).some(s=>s.startsWith(expected+':'))}});
console.log(JSON.stringify({errors,repeat_identical:repeat,negative_controls,freeze_authorized:false},null,2));
if(errors.length||!repeat||negative_controls.some(x=>!x.detected))process.exitCode=1;
