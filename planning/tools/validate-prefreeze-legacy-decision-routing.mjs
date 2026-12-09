import {readFileSync} from 'node:fs';
function build(data){
 const [p,w,m]=data,wp=new Map(w.packages.map(x=>[x.id,x])),dm=new Map(m.decisions.map(x=>[x.id,x])),pm=new Map(p.rows.map(x=>[x.id,x]));
 const phase=s=>s==="M11/1.0"?11:s==="1.0"?11.5:s==="POST-1.0"?13:/^M\d+/.test(s)?Number(s.match(/^M(\d+)/)[1]):null;
 const rules=(d,decision,packet,parent)=>{
 const n=phase(parent.milestone),gs=d.value_gates.filter(x=>phase(x)!==null).map(phase),first=Math.min(...gs),last=Math.max(...gs);
 if(d.phase_class==="prefreeze_value_and_contract")return{mode:"consume_prefreeze_accepted_disposition",entry:"accepted prefreeze disposition and frozen procedure",exit:"applicable implementation and regression proof; no new selection",selection:"forbidden"};
 if(d.phase_class==="external_authority_at_declared_gate")return parent.id==="WP-PUBLISH"||parent.id==="WP-M12"?{mode:"external_authorization_required",entry:"explicit action-specific external authority, actual resources and accepted upstream dependency",exit:"actual authorized operation receipt",selection:"external_only"}:{mode:"private_preparation_only_external_boundary",entry:"approved private-only procedure; no external action",exit:"private evidence and explicit blocked/external disposition",selection:"external_only"};
 if(d.phase_class==="deferred_value_no_base_launch_dependency")return parent.milestone==="POST-1.0"?{mode:"separately_authorized_deferred_evaluation",entry:"separate post-launch scope authorization and accepted procedure",exit:"designated deferred decision authority and actual proof",selection:"designated_authority_only"}:{mode:"base_scope_exclusion_only",entry:"frozen base exclusion and approved negative-test procedure",exit:"no executable modding exposed; no dependency on deferred value",selection:"forbidden"};
 if(n<first)return{mode:"earlier_phase_compatibility_only",entry:"approved bounded current-phase contract; do not depend on later value",exit:"prove current scope and preserve later seam; no future feature exposure",selection:"forbidden"};
 if(d.id==="D-32"&&n>6)return{mode:"accepted_baseline_and_applicable_regression",entry:"accepted M6 accessibility baseline and approved milestone-specific procedure",exit:"actual applicable milestone accessibility evidence; changes require designated authority",selection:"designated_authority_only"};
 if(gs.includes(n))return{mode:"gate_phase_role_requires_explicit_adjudication",entry:"accepted procedure; comparator work only if explicitly authorized, otherwise accepted compatible value required",exit:"independent evidence and designated authority receipt before dependent use; no self-approval",selection:"unresolved_comparator_or_consumer"};
 if(n>last||n>first)return{mode:"consume_compatible_accepted_value",entry:"accepted compatible prior-phase value and approved regression procedure",exit:"verify current use; changed assumptions reopen via authority",selection:"forbidden"};
 throw Error("unhandled "+decision+" "+packet.id);
 };
 const rows=[];
 for(const q of p.rows.filter(x=>x.kind!=="independent_verification_slice")){
 const r=pm.get(q.id.slice(0,-2)+"-B"),parent=wp.get(q.parent);
 const missing=q.decisions.filter(id=>!q.decision_modes.some(x=>x.id===id));
 if(!missing.length)continue;
 const roles=missing.map(id=>{const d=dm.get(id);return{id,question:d.question,authority:d.authority,source_gate:d.source_gate,value_gates:d.value_gates,hard_gates:d.hard_gates,...rules(d,id,q,parent),actual_decision_receipt:null,actual_procedure_receipt:null,actual_role_adoption:null};});
 rows.push({work:q.id,review:r.id,parent:q.parent,milestone:parent.milestone,deliverable:q.deliverable,source_registry:q.registry,preserved_modes:q.decision_modes,roles,review_rule:"Distinct review checks same route, source gate, exact decision/procedure receipts and scope. Same-phase comparator role is not inferred from a decision reference.",dispatch_allowed:false});
 }
 return rows;
}
function check(rows,data){
 const [p,w,m]=data,err=[],fail=(k,id)=>err.push(k+":"+id),expected=build(data),e=new Map(expected.map(x=>[x.work,x]));
 if(rows.length!==expected.length||new Set(rows.map(x=>x.work)).size!==expected.length)fail("COVERAGE","all");
 for(const r of rows){const x=e.get(r.work);if(!x){fail("UNKNOWN",r.work);continue}if(r.review!==x.review||r.parent!==x.parent||r.milestone!==x.milestone||JSON.stringify(r.preserved_modes)!==JSON.stringify(x.preserved_modes))fail("PAIR",r.work);
 if(JSON.stringify(r.roles.map(y=>y.id))!==JSON.stringify(x.roles.map(y=>y.id)))fail("DECISION_IDS",r.work);
 for(const a of r.roles){const b=x.roles.find(y=>y.id===a.id);if(!b)continue;if(a.mode!==b.mode||a.selection!==b.selection||a.entry!==b.entry||a.exit!==b.exit||a.authority!==b.authority||JSON.stringify(a.value_gates)!==JSON.stringify(b.value_gates))fail("ROLE",r.work+"/"+a.id);if(a.actual_decision_receipt!==null||a.actual_procedure_receipt!==null||a.actual_role_adoption!==null)fail("FALSE_RECEIPT",r.work+"/"+a.id);}
 if(r.dispatch_allowed!==false)fail("DISPATCH",r.work);}
 return err.sort();
}
function controls(rows,data){const muts=[["missing_pair","COVERAGE",x=>x.pop()],["duplicate_pair","COVERAGE",x=>x[0]=x[1]],["wrong_review","PAIR",x=>x[0].review="fake"],["missing_decision","DECISION_IDS",x=>x[0].roles.pop()],["future_value_required","ROLE",x=>x.flatMap(y=>y.roles).find(y=>y.mode==="earlier_phase_compatibility_only").entry="accepted future value"],["same_gate_self_selection","ROLE",x=>x.flatMap(y=>y.roles).find(y=>y.mode==="gate_phase_role_requires_explicit_adjudication").selection="self"],["external_bypass","ROLE",x=>x.flatMap(y=>y.roles).find(y=>y.mode==="external_authorization_required").entry="none"],["fake_receipt","FALSE_RECEIPT",x=>x[0].roles[0].actual_decision_receipt="fake"],["dispatch","DISPATCH",x=>x[0].dispatch_allowed=true]];return muts.map(([id,expected,mut])=>{const x=JSON.parse(JSON.stringify(rows));mut(x);return{id,expected,detected:check(x,data).some(y=>y.startsWith(expected+":"))}});}
const read=p=>JSON.parse(readFileSync(p,'utf8'));const data=["planning/obligation-packet-index.v0.1.json","planning/work-packages.v0.1.json","planning/prefreeze-decision-phase-matrix.v0.1.json"].map(read),rows=build(data),saved=read('planning/prefreeze-legacy-decision-routing.v0.1.json'),errors=check(rows,data),negative_controls=controls(rows,data),matches=JSON.stringify(rows)===JSON.stringify(saved.rows),repeat_identical=JSON.stringify(rows)===JSON.stringify(build(data));const ok=!errors.length&&matches&&repeat_identical&&negative_controls.every(x=>x.detected);console.log(JSON.stringify({errors,negative_controls,matches,repeat_identical,ok,freeze_authorized:false},null,2));if(!ok)process.exitCode=1;
