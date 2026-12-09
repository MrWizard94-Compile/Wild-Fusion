// Wild Fusion: deterministic structural compiler for v0.36–v0.45 candidate overlays.
// Node >= 18. Run from repository root: node planning/tools/compile-prefreeze-overlays.mjs
import {readFileSync, readdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join} from 'node:path';
function compile(inputs, blobs){
 const errors=[]; const check=(ok,code)=>{if(!ok)errors.push(code)}; const P=s=>`planning/${s}.v0.1.json`; const get=s=>inputs[P(s)]?.data;
 const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b); const eqset=(a,b)=>same([...a].sort(),[...b].sort()); const unique=a=>new Set(a).size===a.length;
 const all=(a,f)=>Array.isArray(a)&&a.every(f);const nonempty=s=>typeof s==="string"&&s.trim().length>0;
 for(const [path,entry] of Object.entries(inputs)){check(entry.blob===blobs[path],`INPUT_HASH:${path}`);for(const pin of entry.data.inputs??[])check(blobs[pin.path]===pin.blob,`SOURCE_PIN:${path}:${pin.path}`)}
 const parents=get("obligation-parent-inventory").parents, requirements=get("obligation-requirement-index").requirementRows, packets=get("obligation-packet-index").rows, cases=get("obligation-case-index").caseRows;
 const pm=new Map(parents.map(x=>[x.id,x])),rm=new Map(requirements.map(x=>[x.id,x])),pk=new Map(packets.map(x=>[x.id,x])),cs=new Set(cases.map(x=>x.id));
 check(parents.length===86&&pm.size===86,"PARENTS");check(requirements.length===170&&rm.size===170,"REQUIREMENTS");check(packets.length===1086&&pk.size===1086,"PACKETS");check(cases.length===97&&cs.size===97,"CASES");
 const pre=get("preflight-closure-contracts");const pf=new Set(pre.planning_gates.map(x=>x.owner));check(eqset(pf,Array.from({length:10},(_,i)=>`PLAN-${String(i+1).padStart(3,"0")}`))&&pre.planning_gates.length===10,"PREFLIGHT_GATE_IDS");for(const g of pre.planning_gates){check(g.status==="open_not_accepted"&&g.evidence===null&&g.actual_reviewer===null,`PREFLIGHT_PREMATURE:${g.id}`);check(nonempty(g.positive_oracle)&&nonempty(g.negative_control)&&nonempty(g.review_policy),`PREFLIGHT_ORACLE:${g.id}`)}
 check(eqset(pre.cases.map(x=>x.id),["PLAN-CASE-01","PLAN-CASE-05","PLAN-CASE-06"]),"PREFLIGHT_CASE_IDS");
 const capids=Array.from({length:16},(_,i)=>`CAP-${String(i+1).padStart(2,"0")}`);check(eqset(pre.cases.find(x=>x.id==="PLAN-CASE-05")?.capability_ids??[],capids),"PREFLIGHT_CAP_IDS");check(all(pre.cases,x=>x.status==="not_run"),"PREFLIGHT_CASE_STATUS");
 const f=get("foundation-requirement-applicability"),o=get("prefreeze-closure-index"),norm=get("normalized-output-dispositions");
 const gap=parents.flatMap(p=>p.family_candidates_not_work_referenced.map(r=>`${p.id}/${r}`)); const fr=f.relationships.map(x=>x.id), lr=o.remaining_family_links.map(x=>x.id);
 check(gap.length===1235&&unique(gap)&&eqset(gap,[...fr,...lr])&&unique([...fr,...lr]),"FAMILY_PARTITION");check(fr.length===378&&lr.length===857,"FAMILY_COUNTS");
 const unresolved=f.relationships.filter(x=>x.classification==="unresolved_scope_candidate").map(x=>x.id);
 check(eqset(unresolved,o.foundation_proposed_resolutions.map(x=>x.id))&&unresolved.length===2,"FOUNDATION_GAPS");
 for(const r of [...f.relationships,...o.remaining_family_links]){check(r.id===`${r.parent}/${r.requirement}`&&pm.has(r.parent)&&rm.has(r.requirement),`FAMILY_REF:${r.id}`);check(r.verdict===null,`FAMILY_VERDICT:${r.id}`)}
 for(const r of o.foundation_proposed_resolutions){check(r.verdict===null&&nonempty(r.positive)&&nonempty(r.negative)&&all(r.work_ids,id=>pk.has(id))&&all(r.review_ids,id=>pk.has(id))&&all(r.cases,id=>cs.has(id)),`FOUNDATION_PROPOSAL:${r.id}`)}
 const missing=requirements.filter(r=>r.registered_case_ids.length===0).map(r=>r.id);check(eqset(missing,o.proposed_direct_cases.flatMap(x=>x.requirement_ids))&&missing.length===29,"DIRECT_CASE_COVERAGE");
 for(const c of o.proposed_direct_cases){check(!cs.has(c.id)&&c.command===null&&c.verdict===null&&c.status==="proposed_case_not_registered_or_executed"&&nonempty(c.positive_oracle)&&nonempty(c.negative_control)&&all(c.requirement_ids,id=>rm.has(id)&&rm.get(id).direct_parent_ids.includes(c.owner_candidate)),`DIRECT_CASE:${c.id}`)}
 check(unique(o.proposed_direct_cases.map(x=>x.id)),"DIRECT_CASE_DUPLICATE");
 const scopes=["foundation","m6","m7","m8","m9","m10","final"];const counts=[39,55,43,24,25,10,15];
 const sourceRows=scopes.flatMap((s,i)=>{let path=P(s+"-output-dispositions"),rows=inputs[path].data.outputs;check(rows.length===counts[i],`OUTPUT_COUNT:${s}`);return rows.map((row,j)=>({row,path,pointer:`/outputs/${j}`}))});
 const expect=parents.flatMap(p=>p.declared_outputs.map(r=>r.id));const ids=sourceRows.map(x=>x.row.id);
 check(expect.length===211&&eqset(ids,expect)&&unique(ids),"SOURCE_OUTPUT_PARTITION");check(eqset(norm.outputs.map(x=>x.id),expect)&&unique(norm.outputs.map(x=>x.id)),"NORMAL_OUTPUT_PARTITION");
 const nm=new Map(norm.outputs.map(x=>[x.id,x]));
 for(const {row,path,pointer} of sourceRows){const n=nm.get(row.id);if(!n)continue;const p=pm.get(row.parent);
 check(!!p&&p.declared_outputs.some(x=>x.id===row.id&&x.statement===row.statement),`OUTPUT_OWNER:${row.id}`);
 check(row.verdict===null&&n.verdict===null&&n.status==="candidate_not_accepted",`OUTPUT_VERDICT:${row.id}`);
 check(all(row.work_ids,id=>pk.has(id))&&all(row.review_ids,id=>pk.has(id)),`OUTPUT_PACKET_REF:${row.id}`);
 check(row.case_ids===undefined||all(row.case_ids,id=>cs.has(id)),`OUTPUT_CASE_REF:${row.id}`);
 check(nonempty(row.positive_oracle)&&nonempty(row.negative_control)&&nonempty(row.required_evidence),`OUTPUT_ORACLE:${row.id}`);
 for(const k of ["parent","statement","source","work_ids","review_ids","positive_oracle","negative_control","required_evidence"])check(same(n[k],row[k]),`NORMAL_DRIFT:${row.id}:${k}`);
 check(same(n.case_ids,row.case_ids??null)&&n.disposition_source.path===path&&n.disposition_source.blob===inputs[path].blob&&n.disposition_source.pointer===pointer,`NORMAL_PROVENANCE:${row.id}`);
 }
 const cap=get("capability-probe-initial");check(eqset(cap.capabilities.map(x=>x.id),capids)&&cap.capabilities.length===16&&all(cap.capabilities,x=>x.verified_for_production===false)&&cap.status==="partial_environment_screen_not_case_pass","CAPABILITY_PROMOTION");
 const conf=get("economy-world-closure-candidates");check(eqset(conf.issues.map(x=>x.id),Array.from({length:6},(_,i)=>`EW-0${i+1}`))&&all(conf.issues,x=>x.status==="open_pending_evidence_and_authority"),"DOMAIN_CONFLICTS");
 return {errors:errors.sort(),counts:{parents:parents.length,requirements:requirements.length,packets:packets.length,registered_cases:cases.length,outputs:ids.length,foundation_links:fr.length,remaining_family_links:lr.length,proposed_direct_cases:o.proposed_direct_cases.length,capabilities:cap.capabilities.length},freeze_authorized:false};
}
const paths=["planning/obligation-parent-inventory.v0.1.json","planning/obligation-requirement-index.v0.1.json","planning/obligation-packet-index.v0.1.json","planning/obligation-case-index.v0.1.json","planning/preflight-closure-contracts.v0.1.json","planning/foundation-requirement-applicability.v0.1.json","planning/foundation-output-dispositions.v0.1.json","planning/m6-output-dispositions.v0.1.json","planning/m7-output-dispositions.v0.1.json","planning/m8-output-dispositions.v0.1.json","planning/m9-output-dispositions.v0.1.json","planning/m10-output-dispositions.v0.1.json","planning/final-output-dispositions.v0.1.json","planning/prefreeze-closure-index.v0.1.json","planning/normalized-output-dispositions.v0.1.json","planning/capability-probe-initial.v0.1.json","planning/economy-world-closure-candidates.v0.1.json"];
// Git blob header must contain a literal NUL byte.
const blobs={};function scan(dir){for(const e of readdirSync(dir,{withFileTypes:true})){if(e.name==='.git')continue;const p=join(dir,e.name);if(e.isDirectory())scan(p);else if(e.isFile()){const b=readFileSync(p);blobs[p.replaceAll('\\','/')]=createHash('sha1').update('blob '+b.length).update(Buffer.from([0])).update(b).digest('hex');}}}scan('.');
const inputs=Object.fromEntries(paths.map(p=>[p,{blob:blobs[p],data:JSON.parse(readFileSync(p,'utf8'))}]));
const baseline=compile(inputs,blobs);
const P=s=>`planning/${s}.v0.1.json`;
const mutations=[["duplicate_output",x=>x[P("normalized-output-dispositions")].data.outputs.push(x[P("normalized-output-dispositions")].data.outputs[0]),"NORMAL_OUTPUT_PARTITION"],
["missing_family_link",x=>x[P("prefreeze-closure-index")].data.remaining_family_links.pop(),"FAMILY_PARTITION"],
["forged_output_acceptance",x=>x[P("normalized-output-dispositions")].data.outputs[0].verdict="accepted","OUTPUT_VERDICT:"],
["stale_pin",x=>x[P("preflight-closure-contracts")].data.inputs[0].blob="0".repeat(40),"SOURCE_PIN:"],
["orphan_packet",x=>x[P("m6-output-dispositions")].data.outputs[0].work_ids=["NONEXISTENT"],"OUTPUT_PACKET_REF:"],
["orphan_case",x=>x[P("m6-output-dispositions")].data.outputs[0].case_ids=["NONEXISTENT"],"OUTPUT_CASE_REF:"],
["case_owner_drift",x=>x[P("prefreeze-closure-index")].data.proposed_direct_cases[0].owner_candidate="NONEXISTENT","DIRECT_CASE:"],
["false_capability",x=>x[P("capability-probe-initial")].data.capabilities[0].verified_for_production=true,"CAPABILITY_PROMOTION"],
["forged_gate",x=>x[P("preflight-closure-contracts")].data.planning_gates[0].status="accepted","PREFLIGHT_PREMATURE:"],
["normalization_drift",x=>x[P("normalized-output-dispositions")].data.outputs[0].positive_oracle="weakened","NORMAL_DRIFT:"]];
const negative_controls=mutations.map(([id,mutate,expected])=>{const copy=JSON.parse(JSON.stringify(inputs));mutate(copy);return {id,expected,detected:compile(copy,blobs).errors.some(e=>e.startsWith(expected))}});
const repeat_identical=JSON.stringify(baseline)===JSON.stringify(compile(inputs,blobs));
console.log(JSON.stringify({result:baseline,repeat_identical,negative_controls},null,2));
if(baseline.errors.length||!repeat_identical||negative_controls.some(x=>!x.detected))process.exitCode=1;
