// Wild Fusion candidate-only unified decision procedure projection.
// Run from repository root: node planning/tools/compile-unified-decision-procedures.mjs
// Add --emit to output the complete unified projection instead of the self-test report.
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const pins=[
  {
    "path": "planning/decisions.v0.1.json",
    "blob": "68b8599861f638817fbdbe5e618bfc4d34b7bf74"
  },
  {
    "path": "planning/prefreeze-decision-phase-matrix.v0.1.json",
    "blob": "fedcc6c517fcb5811c56eeae3af14dfef432a9df"
  },
  {
    "path": "planning/prefreeze-decision-execution-contracts.v0.1.json",
    "blob": "9157da057ebdab48953944c4d592a8422e1c5183"
  },
  {
    "path": "planning/prefreeze-five-decision-procedure-drafts.v0.1.json",
    "blob": "79ee346f806b4ee43f9c50b6430ba47250af7a81"
  },
  {
    "path": "planning/prefreeze-later-decision-procedure-drafts.v0.1.json",
    "blob": "96cb60f354df9c5b8f918eb51c4d1bd96d3b764a"
  }
];
function compileUnified(data,pins){
 const [source,phase,envelope,five,later]=data;
 const errors=[];
 const fail=(code,id="all")=>errors.push(code+":"+id);
 const equal=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
 const array=v=>Array.isArray(v)?v:[];
 const keys=v=>v&&typeof v==="object"?Object.keys(v).sort():[];
 const nonempty=v=>typeof v==="string"&&v.trim().length>0;
 const ids=Array.from({length:44},(_,i)=>"D-"+String(i+1).padStart(2,"0"));
 const mapRows=(rows,wanted,label)=>{
  const m=new Map();
  for(const r of array(rows)){if(!r||!wanted.includes(r.id)||m.has(r.id)){fail(label+"_unexpected_or_duplicate",r?.id??"null");continue;}m.set(r.id,r);}
  for(const id of wanted)if(!m.has(id))fail(label+"_missing",id);
  return m;
 };
 const pre=["D-35","D-36","D-42","D-43","D-44"];
 const post=ids.filter(id=>!pre.includes(id));
 const src=mapRows(source.decisions,ids,"source"),ph=mapRows(phase.decisions,ids,"phase"),env=mapRows(envelope.contracts,ids,"envelope"),a=mapRows(five.decisions,pre,"five"),b=mapRows(later.decisions,post,"later");
 const sourceFields=["default","fallback","hard_gates","options","protocol"];
 const draftBase=["id","authority","gate","source","option_families","hard_predicate_drafts","comparator_workload","criteria","actual_procedure_hash","actual_approved_authority_receipt","actual_selected_value","actual_resource_budget","status"];
 const fiveExtra=["inventory_closure_rule","candidate_threshold_boundary","default_rule","required_evidence","remaining"];
 const laterExtra=["question","phase_class","value_gates","unresolved_exact_bindings","cross_decision_prerequisites","packet_route_count","phase_boundary"];
 const emptyAcceptance={procedures_preregistered:0,values_accepted:0,plan_gates_accepted:0,residuals_closed:0,freeze_authorized:false,production_authorized:false,external_spend_usd:0};
 for(const [label,reg] of [["five",five],["later",later]]){
  if(reg.status!=="additive_candidate_not_active_baseline"||!equal(reg.acceptance,emptyAcceptance))fail(label+"_authority");
 }
 if(envelope.freeze_authorized!==false||phase.freeze_authorized!==false)fail("input_freeze");
 if(!equal(array(later.companion_five_decisions).slice().sort(),pre.slice().sort()))fail("companion");
 const rows=[];
 for(const id of ids){
  const s=src.get(id),p=ph.get(id),e=env.get(id),d=a.get(id)??b.get(id),isPre=pre.includes(id);
  if(!s||!p||!e||!d)continue;
  const expectedPhase=isPre?"prefreeze_value_and_contract":id==="D-16"?"deferred_value_no_base_launch_dependency":id==="D-39"?"external_authority_at_declared_gate":"postfreeze_value_with_prefreeze_contract";
  if(!equal(keys(d),[...draftBase,...(isPre?fiveExtra:laterExtra)].sort()))fail("draft_schema",id);
  if(!equal(keys(d.source),sourceFields)||sourceFields.some(k=>d.source[k]!==s[k]))fail("normative_drift",id);
  if(s.status!=="proposed_unvalidated"||array(s.evidence).length||!Array.isArray(s.evidence))fail("source_authority",id);
  if(p.phase_class!==expectedPhase||p.authority!==s.authority||p.question!==s.question||p.source_gate!==s.gate||p.hard_gates!==s.hard_gates||p.value_accepted!==false||p.prefreeze_contract_required!==true)fail("phase_drift",id);
  if(e.authority!==s.authority||e.question!==s.question||e.source_gate!==s.gate||e.source_options!==s.options||e.experiment!==s.protocol||e.hard_gate_statement!==s.hard_gates||e.default!==s.default||e.fallback!==s.fallback||e.phase_class!==p.phase_class||!equal(e.value_gates,p.value_gates)||e.phase_boundary!==p.pre_freeze_evidence_boundary)fail("envelope_drift",id);
  if(d.authority!==s.authority||d.gate!==s.gate)fail("draft_authority_drift",id);
  if(!isPre&&(d.question!==s.question||d.phase_class!==p.phase_class||!equal(d.value_gates,p.value_gates)||d.phase_boundary!==e.phase_boundary||!equal(d.cross_decision_prerequisites,e.cross_decision_prerequisites)||d.packet_route_count!==array(e.packet_routes).length))fail("draft_route_drift",id);
  if(id==="D-23"&&!equal(e.cross_decision_prerequisites,["D-12"]))fail("raid_prerequisite",id);
  if(id==="D-26"&&!equal(p.value_gates,["M9_if_included"]))fail("conditional_gate",id);
  if(id==="D-32"&&!equal(p.value_gates,["M6","each_later_applicable_milestone"]))fail("recurring_gate",id);
  if(id==="D-33"&&!equal(p.value_gates,["M5","M9"]))fail("two_phase_gate",id);
  if(id==="D-41"&&!equal(p.value_gates,["M5","M10"]))fail("two_phase_gate",id);
  if(id==="D-39"&&s.authority!=="X")fail("external_authority",id);
  if(d.status!=="candidate_draft_not_preregistered"||["actual_procedure_hash","actual_approved_authority_receipt","actual_selected_value","actual_resource_budget"].some(k=>d[k]!==null)||e.selection_status!=="blocked_unregistered_procedure_and_evidence"||e.actual_selected_value!==null||e.actual_authority_receipt!==null)fail("false_acceptance",id);
  const prereg=["option_inventory","hard_gate_predicates","workload_fixture_hash","criterion_rubrics","thresholds","resource_budget","authority_scope_receipt","independent_reviewer","procedure_hash"].sort();
  if(!equal(keys(e.procedure_preregistration),prereg)||Object.values(e.procedure_preregistration??{}).some(v=>v!==null))fail("false_preregistration",id);
  const opt=array(d.option_families),pred=array(d.hard_predicate_drafts),cr=array(d.criteria),weights=array(s.weights),ec=array(e.criteria);
  if(!opt.length||new Set(opt.map(o=>o.id)).size!==opt.length||opt.some(o=>!equal(keys(o),["id","meaning"])||!/^[A-Z][A-Z0-9_]*$/.test(o.id)||!nonempty(o.meaning)))fail("options",id);
  if(!pred.length||new Set(pred.map(g=>g.id)).size!==pred.length||pred.some((g,i)=>!equal(keys(g),isPre?["clause","id","oracle","status"]:["id","oracle","status"])||g.id!=="H"+String(i+1).padStart(2,"0")||!nonempty(g.oracle)||g.status!=="candidate_not_executed"||(isPre&&!nonempty(g.clause))))fail("predicates",id);
  if(!weights.length||weights.reduce((n,w)=>n+w.weight,0)!==100||cr.length!==weights.length||ec.length!==weights.length)fail("criterion_count_or_weight",id);
  for(let i=0;i<weights.length;i++){
   const w=weights[i],c=cr[i],z=ec[i],cid="C"+String(i+1).padStart(2,"0");
   if(!c||!z||!equal(keys(c),["criterion","id","observable_measure","score_anchors_status","weight"])||c.id!==cid||z.id!==cid||c.criterion!==w.criterion||z.criterion!==w.criterion||c.weight!==w.weight||z.weight!==w.weight||!nonempty(c.observable_measure)||c.score_anchors_status!=="unbound_candidate_measure_only"||!equal(z.scale,[0,1,2,3,4,5])||z.observable_rubric!==null||z.measurement_unit!==null||z.target!==null)fail("criterion",id);
  }
  const routes=array(e.packet_routes);
  if(!Array.isArray(e.packet_routes)||new Set(routes.map(r=>r.work)).size!==routes.length||routes.some(r=>!nonempty(r.work)||!nonempty(r.review)||!nonempty(r.parent)||!(r.mode===null||r.mode?.id===id)))fail("route_shape",id);
  if(!nonempty(d.comparator_workload)||(isPre?(!nonempty(d.inventory_closure_rule)||!nonempty(d.candidate_threshold_boundary)||!nonempty(d.default_rule)||!array(d.required_evidence).length||!array(d.remaining).length):!nonempty(d.unresolved_exact_bindings)))fail("workload_or_bindings",id);
  rows.push({
   id,question:s.question,authority:s.authority,source_gate:s.gate,phase_class:p.phase_class,value_gates:p.value_gates,phase_boundary:e.phase_boundary,prefreeze_authority_rule:e.prefreeze_authority_rule,
   normative_source:{options:s.options,protocol:s.protocol,hard_gates:s.hard_gates,default:s.default,fallback:s.fallback},
   draft_origin:{path:pins[isPre?3:4].path,blob:pins[isPre?3:4].blob,id},
   comparator:{families:opt,inventory_closure_rule:isPre?d.inventory_closure_rule:null,workload:d.comparator_workload,concrete_inventory:null,workload_fixture_hash:null},
   predicates:pred.map(g=>({id:g.id,clause:g.clause??null,oracle:g.oracle,status:g.status,executable_predicate:null})),
   criteria:cr.map((c,i)=>({...c,scale:ec[i]?.scale,artifact_requirement:ec[i]?.artifact_requirement,measurement_unit:null,target:null,score_anchors:null})),
   candidate_threshold_boundary:isPre?d.candidate_threshold_boundary:null,default_rule:isPre?d.default_rule:null,required_evidence_draft:isPre?d.required_evidence:null,
   unresolved_exact_bindings:isPre?d.remaining:[d.unresolved_exact_bindings],
   routing:{packet_routes:routes,primary_evidence:e.explicit_primary_evidence,primary_reviews:e.explicit_primary_reviews,cross_decision_prerequisites:e.cross_decision_prerequisites,unbound_route_count:routes.filter(r=>r.mode===null).length},
   preregistration:e.procedure_preregistration,selection:{status:e.selection_status,value:null,authority_receipt:null},draft_status:d.status
  });
 }
 const count=k=>rows.reduce((n,r)=>n+k(r),0);
 const summary={decisions:rows.length,option_families:count(r=>r.comparator.families.length),predicate_drafts:count(r=>r.predicates.length),criteria:count(r=>r.criteria.length),packet_routes:count(r=>r.routing.packet_routes.length),unbound_packet_routes:count(r=>r.routing.unbound_route_count),phase_counts:Object.fromEntries(["prefreeze_value_and_contract","postfreeze_value_with_prefreeze_contract","deferred_value_no_base_launch_dependency","external_authority_at_declared_gate"].map(k=>[k,rows.filter(r=>r.phase_class===k).length]))};
 if(summary.decisions!==44||summary.option_families!==119||summary.predicate_drafts!==115||summary.criteria!==139||summary.packet_routes!==1320)fail("aggregate_inventory");
 if(!equal(summary.phase_counts,{prefreeze_value_and_contract:5,postfreeze_value_with_prefreeze_contract:37,deferred_value_no_base_launch_dependency:1,external_authority_at_declared_gate:1}))fail("aggregate_phases");
 if(errors.length)return {ok:false,errors:errors.sort(),freeze_authorized:false};
 return {ok:true,schema_version:"0.1",status:"unified_candidate_projection_not_preregistered",input_pins:pins,summary,acceptance:emptyAcceptance,decisions:rows,limitations:["Drafts and envelope are projections of pinned sources, not independent semantic acceptance.","Null route modes remain unresolved here; original routes preserved. Other overlays may propose role bindings, but this compiler does not adopt them.","Concrete option inventory, executable predicates, scoring anchors, budgets, authority and trusted evidence remain unbound."]};
}
function testUnified(data,pins){
 const clone=x=>JSON.parse(JSON.stringify(x));
 const baseline=compileUnified(data,pins);
 const cases=[
 ["missing_source",x=>x[0].decisions.pop()],
 ["duplicate_five",x=>x[3].decisions[1]=x[3].decisions[0]],
 ["duplicate_later",x=>x[4].decisions[1]=x[4].decisions[0]],
 ["missing_envelope",x=>x[2].contracts.pop()],
 ["normative_drift",x=>x[4].decisions[0].source.hard_gates="waived"],
 ["unknown_draft_field",x=>x[3].decisions[0].approved=true],
 ["authority_drift",x=>x[4].decisions.find(r=>r.id==="D-39").authority="A1"],
 ["phase_drift",x=>x[1].decisions.find(r=>r.id==="D-16").phase_class="postfreeze_value_with_prefreeze_contract"],
 ["conditional_gate",x=>x[1].decisions.find(r=>r.id==="D-26").value_gates=["M9"]],
 ["recurring_gate",x=>x[1].decisions.find(r=>r.id==="D-32").value_gates=["M6"]],
 ["raid_prerequisite",x=>{x[2].contracts.find(r=>r.id==="D-23").cross_decision_prerequisites=[];x[4].decisions.find(r=>r.id==="D-23").cross_decision_prerequisites=[];}],
 ["lost_route",x=>x[2].contracts[0].packet_routes.pop()],
 ["duplicate_route",x=>x[2].contracts[0].packet_routes[1]=x[2].contracts[0].packet_routes[0]],
 ["cross_decision_route",x=>x[2].contracts[0].packet_routes[0].mode.id="D-02"],
 ["missing_option",x=>x[4].decisions[0].option_families.pop()],
 ["duplicate_option",x=>x[4].decisions[0].option_families[1]=x[4].decisions[0].option_families[0]],
 ["missing_predicate",x=>x[3].decisions[0].hard_predicate_drafts.pop()],
 ["blank_oracle",x=>x[4].decisions[0].hard_predicate_drafts[0].oracle=""],
 ["criterion_weight",x=>x[4].decisions[0].criteria[0].weight=1],
 ["missing_measure",x=>delete x[3].decisions[0].criteria[0].observable_measure],
 ["fake_selection",x=>x[4].decisions[0].actual_selected_value="BEVY"],
 ["fake_preregistration",x=>x[2].contracts[0].procedure_preregistration.procedure_hash="a".repeat(64)],
 ["missing_prereg_field",x=>delete x[2].contracts[0].procedure_preregistration.resource_budget],
 ["fake_budget",x=>x[3].decisions[0].actual_resource_budget=0],
 ["fake_freeze",x=>x[4].acceptance.freeze_authorized=true],
 ["missing_companion",x=>x[4].companion_five_decisions.pop()]
 ];
 const negatives=cases.map(([id,mut])=>{const x=clone(data);mut(x);const result=compileUnified(x,pins);return{id,detected:!result.ok,errors:result.errors??[]};});
 return {ok:baseline.ok&&negatives.every(x=>x.detected)&&JSON.stringify(baseline)===JSON.stringify(compileUnified(data,pins)),baseline_errors:baseline.errors??[],summary:baseline.summary??null,repeat_identical:JSON.stringify(baseline)===JSON.stringify(compileUnified(data,pins)),negatives,freeze_authorized:false};
}
try {
 const args=process.argv.slice(2);
 if(args.length>1||(args.length===1&&args[0]!=='--emit'))throw Error('unknown arguments');
 const data=pins.map(({path,blob})=>{const raw=readFileSync(path);const hash=createHash('sha1').update('blob '+raw.length+'\\0'.replace('\\0','\0')).update(raw).digest('hex');if(hash!==blob)throw Error('pinned blob mismatch: '+path);return JSON.parse(raw.toString('utf8'));});
 const report=testUnified(data,pins);
 if(!report.ok){console.log(JSON.stringify(report,null,2));process.exitCode=1;}else{console.log(JSON.stringify(args[0]==='--emit'?compileUnified(data,pins):report,null,2));}
} catch(error){console.log(JSON.stringify({ok:false,error:String(error),freeze_authorized:false}));process.exitCode=1;}
