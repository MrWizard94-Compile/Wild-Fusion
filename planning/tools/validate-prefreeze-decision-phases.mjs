// Prefreeze phase-boundary validation; no runtime acceptance.
import {readFileSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
function validate(d,m,p,r){
 const errors=[],eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b),fail=(c,i)=>errors.push(c+":"+i);
 const orig=new Map(d.decisions.map(x=>[x.id,x])),seen=new Set(),counts={};
 const derive=x=>x.gate.startsWith("PLAN-")?"prefreeze_value_and_contract":x.gate==="POST-1.0"?"deferred_value_no_base_launch_dependency":x.authority==="X"?"external_authority_at_declared_gate":"postfreeze_value_with_prefreeze_contract";
 const gates=x=>x.gate==="M5/M9"?["M5","M9"]:x.gate==="M5/M10"?["M5","M10"]:x.gate==="M6+"?["M6","each_later_applicable_milestone"]:x.gate==="M9 conditional"?["M9_if_included"]:[x.gate];
 for(const x of m.decisions){const o=orig.get(x.id);if(seen.has(x.id)||!o)fail("DECISION_ID",x.id);seen.add(x.id);if(!o)continue;
 if(x.authority!==o.authority||x.source_gate!==o.gate||x.hard_gates!==o.hard_gates||x.question!==o.question||x.decision_status!==o.status)fail("CONTRACT_DRIFT",x.id);
 if(x.phase_class!==derive(o)||!eq(x.value_gates,gates(o)))fail("PHASE_DRIFT",x.id);
 if(x.prefreeze_contract_required!==true||x.value_accepted!==false)fail("PREMATURE_AUTHORITY",x.id);
 counts[x.phase_class]=(counts[x.phase_class]??0)+1;
 }
 for(const id of orig.keys())if(!seen.has(id))fail("MISSING_DECISION",id);
 if(seen.size!==44||!eq(Object.entries(counts).sort(),Object.entries(m.summary).sort()))fail("SUMMARY","decisions");
 const gr=new Map(m.gate_rules.map(x=>[x.id,x]));
 for(const x of p.planning_gates){const y=gr.get(x.owner);if(!y||!eq(y.depends_on,x.depends_on.map(z=>"PLAN-"+z.slice(3).padStart(3,"0")))||y.prefreeze_required!==x.deliverable||y.oracle!==x.positive_oracle)fail("GATE_DRIFT",x.owner);if(y?.status!=="open_not_accepted")fail("GATE_AUTHORITY",x.owner);}
 if(m.gate_rules.length!==10||gr.size!==10)fail("GATE_COUNT","planning");
 if(m.freeze_authorized!==false||r.freeze_authorized!==false)fail("FREEZE_AUTHORITY","overlay");
 if(r.bindings.length!==2||new Set(r.bindings.map(x=>x.id)).size!==2||!r.bindings.some(x=>x.id==="WP-201/R-138")||!r.bindings.some(x=>x.id==="WP-303/R-075"))fail("FOUNDATION_COUNT","fixtures");
 for(const x of r.bindings)if(x.actual_runtime_proof_command!==null||x.production_verdict!==null)fail("RUNTIME_PROMOTION",x.id);
 if(r.results.length!==24||r.passed!==24||!r.all_pass||!r.repeat_identical||r.results.some(x=>x.pass!==true||!eq(x.actual,x.expected))||r.negative_controls.length!==6||r.negative_controls.some(x=>x.detected!==true))fail("FIXTURE_EVIDENCE","receipt");
 return errors.sort();
}
const read=p=>JSON.parse(readFileSync(p,'utf8'));
const d=read('planning/decisions.v0.1.json'),m=read('planning/prefreeze-decision-phase-matrix.v0.1.json'),p=read('planning/preflight-closure-contracts.v0.1.json'),r=read('planning/foundation-interface-fixture-report.v0.1.json');
const errors=validate(d,m,p,r);const repeat_identical=JSON.stringify(errors)===JSON.stringify(validate(d,m,p,r));
const mutants=[["future_value_to_freeze","PHASE_DRIFT",(m,r)=>m.decisions.find(x=>x.id==="D-01").phase_class="prefreeze_value_and_contract"],
["remove_hard_gate","CONTRACT_DRIFT",(m,r)=>m.decisions[0].hard_gates=""],
["external_promotion","PREMATURE_AUTHORITY",(m,r)=>m.decisions.find(x=>x.id==="D-39").value_accepted=true],
["omit_decision","MISSING_DECISION",(m,r)=>m.decisions.pop()],
["early_gate","GATE_AUTHORITY",(m,r)=>m.gate_rules[0].status="accepted"],
["gate_dependency_drift","GATE_DRIFT",(m,r)=>m.gate_rules[1].depends_on=[]],
["runtime_promotion","RUNTIME_PROMOTION",(m,r)=>r.bindings[0].production_verdict="pass"],
["forged_result","FIXTURE_EVIDENCE",(m,r)=>r.results[0].expected=null],
["freeze_promotion","FREEZE_AUTHORITY",(m,r)=>m.freeze_authorized=true]];
const negative_controls=mutants.map(([id,expected,mutate])=>{const a=JSON.parse(JSON.stringify(m)),b=JSON.parse(JSON.stringify(r));mutate(a,b);return{id,expected,detected:validate(d,a,p,b).some(x=>x.startsWith(expected+':'))}});
const run=spawnSync(process.execPath,['planning/tools/screen-foundation-interface-fixtures.mjs'],{encoding:'utf8',timeout:30000,maxBuffer:1048576});let observed=null;try{observed=JSON.parse(run.stdout)}catch{}
const fixture_replay_equal=run.status===0&&!run.error&&observed!==null&&['results','negative_controls','passed','all_pass','repeat_identical','freeze_authorized'].every(k=>JSON.stringify(observed[k])===JSON.stringify(r[k]));
const ok=!errors.length&&repeat_identical&&negative_controls.every(x=>x.detected)&&fixture_replay_equal;console.log(JSON.stringify({errors,repeat_identical,negative_controls,fixture_replay_equal,ok,freeze_authorized:false},null,2));if(!ok)process.exitCode=1;
