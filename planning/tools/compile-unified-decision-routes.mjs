// Candidate route overlay compiler. No authority or dispatch inferred.
// node planning/tools/compile-unified-decision-routes.mjs [--emit]
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
const pins=[
  {
    "path": "planning/prefreeze-decision-execution-contracts.v0.1.json",
    "blob": "9157da057ebdab48953944c4d592a8422e1c5183"
  },
  {
    "path": "planning/prefreeze-legacy-decision-routing.v0.1.json",
    "blob": "d8ed9e3f2bc380521b94ee51c5d34ded135354c4"
  },
  {
    "path": "planning/prefreeze-same-phase-decision-adjudication.v0.1.json",
    "blob": "f19f61281c5ac7ca816da76a2cc6639529dfa746"
  },
  {
    "path": "planning/prefreeze-detailed-decision-staging-overlay.v0.1.json",
    "blob": "a73ca3235a44667b520d38ec1418007bdafeb8cb"
  },
  {
    "path": "planning/obligation-packet-index.v0.1.json",
    "blob": "ce6c13487f1e0e73c48c282bef7f4ea19adad4ba"
  },
  {
    "path": "planning/prefreeze-decision-phase-matrix.v0.1.json",
    "blob": "fedcc6c517fcb5811c56eeae3af14dfef432a9df"
  },
  {
    "path": "planning/tools/compile-unified-decision-procedures.mjs",
    "blob": "65a8c7f052ca8e45834980424fbb57844bdb2b7e"
  }
];
function compileRoutes(data){
 const [e,l,a,g,p,phase]=data,err=[],fail=(code,id="all")=>err.push(code+":"+id);
 const eq=(x,y)=>JSON.stringify(x)===JSON.stringify(y),nonempty=x=>typeof x==="string"&&x.trim().length>0;
 const map=(rows,key,label)=>{const m=new Map();for(const r of rows){const k=key(r);if(m.has(k)||!nonempty(k))fail(label+"_duplicate",k);else m.set(k,r);}return m;};
 const contracts=map(e.contracts,r=>r.id,"contract"),ph=map(phase.decisions,r=>r.id,"phase"),packets=map(p.rows,r=>r.id,"packet");
 const legacy=map(l.rows,r=>r.work,"legacy_pair"),same=map(a.rows,r=>r.id,"same_clause"),authority=map(a.decisions,r=>r.id,"authority"),added=map(g.added_nodes,r=>r.id,"graph_added"),updated=map(g.updated_parent_nodes,r=>r.id,"graph_updated"),conflict=map(a.conflicts,r=>r.id,"staging_conflict");
 const has=(n,id,receipt)=>n?.dependencies?.some(x=>x.id===id&&x.receipt===receipt)===true;
 const modes=["consume_compatible_accepted_value","consume_prefreeze_accepted_disposition","gate_phase_role_requires_explicit_adjudication","earlier_phase_compatibility_only","accepted_baseline_and_applicable_regression","private_preparation_only_external_boundary","external_authorization_required","separately_authorized_deferred_evaluation"];
 const sameRoles=["bounded_candidate_contributor","designated_comparator_evidence","integrated_regression_contributor","integrated_comparator_evidence"];
 const legacyUsed=new Set(),sameUsed=new Set(),routeUsed=new Set(),rows=[];
 if([e,l,a,g,phase].some(x=>x.freeze_authorized!==false)||g.stats.actual_receipts!==0||g.stats.ready!==0||l.summary.adopted!==0||l.summary.dispatchable!==0||a.summary.adopted!==0||a.summary.actual_decisions!==0)fail("false_authority");
 if(contracts.size!==44||ph.size!==44||legacy.size!==487||same.size!==284||authority.size!==24||conflict.size!==117||g.stats.existing_residuals!==86)fail("source_counts");
 for(const r of l.rows){
  if(r.dispatch_allowed!==false||!Array.isArray(r.preserved_modes)||r.preserved_modes.length!==0||new Set(r.roles.map(x=>x.id)).size!==r.roles.length)fail("legacy_shape",r.work);
  if(!eq(packets.get(r.work)?.decisions,r.roles.map(x=>x.id)))fail("legacy_packet_coverage",r.work);
 }
 for(const c of e.contracts){
  const d=ph.get(c.id);
  if(!d||c.authority!==d.authority||c.source_gate!==d.source_gate||!eq(c.value_gates,d.value_gates)||c.actual_selected_value!==null||c.actual_authority_receipt!==null)fail("decision_authority",c.id);
  for(const r of c.packet_routes){
   const key=r.work+"/"+c.id,q=packets.get(r.work),review=packets.get(r.review);
   if(routeUsed.has(key))fail("duplicate_route",key);routeUsed.add(key);
   if(!q||!review||q.parent!==r.parent||review.parent!==r.parent||r.review!==r.work.slice(0,-2)+"-B"||review.kind!=="independent_verification_slice"||!q.decisions.includes(c.id)||!review.decisions.includes(c.id))fail("packet_identity",key);
   const originalMode=q?.decision_modes.find(x=>x.id===c.id)??null;
   if(!eq(originalMode,r.mode))fail("original_mode_drift",key);
   const row={id:key,decision:c.id,work:r.work,review:r.review,parent:r.parent,authority:c.authority,value_gates:c.value_gates,original_mode:r.mode,source_kind:null,candidate_binding:null,staging:null,actual_role_adoption:null,actual_procedure_receipt:null,actual_decision_receipt:null,dispatch_allowed:false};
   if(r.mode!==null){
    if(legacy.get(r.work)?.roles.some(x=>x.id===c.id)||same.has(key))fail("overlay_on_explicit",key);
    if(!["approved_procedure_candidate_evaluation_not_final_value","accepted_before_freeze","accepted_compatible_value_required_unless_authorized_comparator"].includes(r.mode.mode))fail("explicit_mode",key);
    row.source_kind="original_explicit";row.candidate_binding={mode:r.mode.mode,source:r.mode,adoption_status:"original_candidate_not_execution_authority"};
   }else{
    const lr=legacy.get(r.work),lrRole=lr?.roles.find(x=>x.id===c.id);
    if(!lr||!lrRole){fail("missing_legacy",key);continue;}
    legacyUsed.add(key);
    if(lr.review!==r.review||lr.parent!==r.parent||lr.deliverable!==q?.deliverable||lr.source_registry!==q?.registry||lrRole.authority!==c.authority||lrRole.source_gate!==c.source_gate||lrRole.question!==c.question||lrRole.hard_gates!==c.hard_gate_statement||!eq(lrRole.value_gates,c.value_gates)||!modes.includes(lrRole.mode)||!nonempty(lrRole.entry)||!nonempty(lrRole.exit)||lrRole.actual_decision_receipt!==null||lrRole.actual_procedure_receipt!==null||lrRole.actual_role_adoption!==null)fail("legacy_identity_or_authority",key);
    if(lrRole.mode==="gate_phase_role_requires_explicit_adjudication"){
     const ar=same.get(key),ac=authority.get(c.id);
     if(!ar||!ac){fail("missing_same",key);continue;}
     sameUsed.add(key);
     if(ar.decision!==c.id||ar.work!==r.work||ar.review!==r.review||ar.parent!==r.parent||ar.milestone!==lr.milestone||ar.deliverable!==lr.deliverable||!eq(ar.source_refs,q.source_refs)||ar.selection_authority!==c.authority||ar.may_select!==false||!sameRoles.includes(ar.role)||!eq(ar.primary_evidence_packets,ac.primary_evidence_packets)||!nonempty(ar.entry_rule)||!nonempty(ar.candidate_output)||!nonempty(ar.postselection_rule)||["actual_procedure","actual_candidate_authorization","actual_review","actual_decision","adoption"].some(k=>ar[k]!==null))fail("same_identity_or_authority",key);
     const expectedPrimary=ac.primary_evidence_packets.includes(r.work);
     if(expectedPrimary!==["designated_comparator_evidence","integrated_comparator_evidence"].includes(ar.role)||(!expectedPrimary&&!ac.contributor_packets.includes(r.work))||ac.authority!==c.authority||ac.phase!==lr.milestone||ac.actual_selected_value!==null||ac.actual_authority_receipt!==null||ac.actual_procedure_receipt!==null||!eq(ac.cross_decision_prerequisites,c.cross_decision_prerequisites))fail("primary_or_authority",key);
     const evidence="EVIDENCE:"+key,evReview="EVIDENCE-REVIEW:"+key,selectedReview="SELECTED-REVIEW:"+key,select="SELECT:"+c.id,integration=r.work.slice(0,-2)+"-C";
     const en=added.get(evidence),rn=added.get(evReview),sn=added.get(selectedReview),an=added.get(select),provisional=added.get("PROV:"+integration);
     if(en?.kind!=="decision_clause_evidence"||en.decision!==c.id||en.role!==ar.role||en.original_work!==r.work||en.parent_wp!==r.parent||!has(en,"PROV:"+integration,"provisional_reviewed")||provisional?.receipt_type!=="provisional_reviewed")fail("staged_evidence",key);
     if(rn?.kind!=="decision_clause_independent_review"||rn.decision!==c.id||rn.parent_wp!==r.parent||!has(rn,evidence,"clause_self_tested"))fail("staged_review",key);
     if(an?.kind!=="designated_decision_authority"||an.decision!==c.id||!has(an,evReview,"clause_independently_reviewed"))fail("staged_authority",key);
     if(sn?.kind!=="selected_option_clause_review"||sn.decision!==c.id||sn.parent_wp!==r.parent||!has(sn,integration,"accepted")||!has(sn,select,"authority_accepted")||!has(updated.get(r.work),select,"authority_accepted")||!has(updated.get("ACCEPT:"+r.parent),selectedReview,"independently_reviewed_selected_option"))fail("final_selected_review",key);
     if([en,rn,sn,an,provisional].some(n=>n?.actual_receipt!==null))fail("staged_actual_receipt",key);
     for(const dep of ac.cross_decision_prerequisites)if(!has(en,"SELECT:"+dep,"authority_accepted")||!has(an,"SELECT:"+dep,"authority_accepted"))fail("cross_decision_staging",key);
     const cf=conflict.get(key);
     if(ar.graph_staging_required!==Boolean(cf)||Boolean(cf)!==Boolean(ar.downstream_evidence_parents.length)||cf&&(cf.decision!==c.id||cf.upstream_parent!==r.parent||!eq(cf.downstream_evidence_parents,ar.downstream_evidence_parents)))fail("conflict_binding",key);
     row.source_kind="same_phase_candidate_overlay";row.candidate_binding={mode:ar.role,legacy_mode:lrRole.mode,entry:ar.entry_rule,exit:ar.postselection_rule,candidate_output:ar.candidate_output,may_select:false,primary_evidence_packets:ar.primary_evidence_packets,adoption_status:"candidate_not_adopted"};
     row.staging={evidence,independent_review:evReview,authority:select,selected_option_review:selectedReview,provisional_integration:"PROV:"+integration,conflict:cf??null};
    }else{
     if(same.has(key))fail("unexpected_same",key);
     if(lrRole.mode==="earlier_phase_compatibility_only"&&(lrRole.selection!=="forbidden"||lrRole.entry.includes("accepted future")))fail("future_authority",key);
     if(lrRole.mode==="consume_prefreeze_accepted_disposition"&&d?.phase_class!=="prefreeze_value_and_contract")fail("prefreeze_role",key);
     if(["private_preparation_only_external_boundary","external_authorization_required"].includes(lrRole.mode)&&(c.id!=="D-39"||c.authority!=="X"||lrRole.selection!=="external_only"))fail("external_boundary",key);
     if(lrRole.mode==="separately_authorized_deferred_evaluation"&&(c.id!=="D-16"||lr.milestone!=="POST-1.0"))fail("deferred_boundary",key);
     row.source_kind="legacy_candidate_overlay";row.candidate_binding={mode:lrRole.mode,entry:lrRole.entry,exit:lrRole.exit,selection:lrRole.selection,adoption_status:"candidate_not_adopted"};
    }
   }
   rows.push(row);
  }
 }
 const expectedKeys=p.rows.filter(x=>x.kind!=="independent_verification_slice").flatMap(x=>x.decisions.map(d=>x.id+"/"+d));
 if(expectedKeys.length!==routeUsed.size||expectedKeys.some(k=>!routeUsed.has(k)))fail("packet_route_inventory");
 if(legacyUsed.size!==1202||l.rows.flatMap(r=>r.roles.map(v=>r.work+"/"+v.id)).some(k=>!legacyUsed.has(k)))fail("legacy_coverage");
 if(sameUsed.size!==284||a.rows.some(r=>!sameUsed.has(r.id))||a.conflicts.some(r=>!sameUsed.has(r.id)))fail("same_coverage");
 const count=k=>rows.filter(r=>r.source_kind===k).length,modeCounts={};for(const r of rows){const k=r.candidate_binding?.mode??"unbound";modeCounts[k]=(modeCounts[k]??0)+1;}
 const summary={total:rows.length,explicit:count("original_explicit"),legacy_non_same:count("legacy_candidate_overlay"),same_phase:count("same_phase_candidate_overlay"),legacy_reconciled:legacyUsed.size,staging_conflicts:rows.filter(r=>r.staging?.conflict).length,unclassified:rows.filter(r=>!r.candidate_binding).length,adopted:0,dispatchable:0,mode_counts:modeCounts};
 if(summary.total!==1320||summary.explicit!==118||summary.legacy_non_same!==918||summary.same_phase!==284||summary.staging_conflicts!==117||summary.unclassified!==0)fail("aggregate");
 return err.length?{ok:false,errors:err.sort(),freeze_authorized:false}:{ok:true,status:"candidate_route_projection_not_adopted",summary,rows,freeze_authorized:false};
}
function attachRoutes(unified,projection){
 if(unified?.ok!==true||unified.status!=="unified_candidate_projection_not_preregistered"||unified.acceptance?.freeze_authorized!==false||unified.acceptance?.production_authorized!==false||unified.decisions?.length!==44||projection?.ok!==true)throw Error("upstream_candidate_invalid");
 const map=new Map(projection.rows.map(r=>[r.id,r])),seen=new Set(),ids=new Set();
 const decisions=unified.decisions.map(d=>{
  if(ids.has(d.id))throw Error("duplicate_decision");ids.add(d.id);
  if(d.selection?.value!==null||d.selection?.authority_receipt!==null)throw Error("false_selection");
  const candidate_bindings=d.routing.packet_routes.map(r=>{
   const k=r.work+"/"+d.id,b=map.get(k);
   if(!b||seen.has(k)||b.review!==r.review||b.parent!==r.parent||b.authority!==d.authority||JSON.stringify(b.value_gates)!==JSON.stringify(d.value_gates)||JSON.stringify(b.original_mode)!==JSON.stringify(r.mode))throw Error("route_attach_mismatch:"+k);
   seen.add(k);return b;
  });
  return {...d,routing:{...d.routing,candidate_bindings,candidate_unclassified_count:0,adopted_count:0,dispatchable_count:0}};
 });
 if(seen.size!==map.size)throw Error("route_attach_coverage");
 return {...unified,status:"unified_candidate_projection_with_routes_not_adopted",summary:{...unified.summary,candidate_route_bindings:seen.size,candidate_unclassified_routes:0,adopted_routes:0,dispatchable_routes:0},route_summary:projection.summary,decisions};
}
function testRoutes(data){
 const clone=x=>JSON.parse(JSON.stringify(x)),base=compileRoutes(data);
 const cases=[
 ["missing_legacy",x=>x[1].rows.pop()],["duplicate_legacy",x=>x[1].rows[1]=x[1].rows[0]],["missing_same",x=>x[2].rows.pop()],["wrong_review",x=>x[1].rows[0].review="fake"],["wrong_parent",x=>x[2].rows[0].parent="fake"],["wrong_source_gate",x=>x[1].rows[0].roles[0].source_gate="M99"],["fake_legacy_receipt",x=>x[1].rows[0].roles[0].actual_decision_receipt="fake"],["fake_dispatch",x=>x[1].rows[0].dispatch_allowed=true],["self_selection",x=>x[2].rows[0].may_select=true],["fake_same_review",x=>x[2].rows[0].actual_review="fake"],["primary_role_drift",x=>x[2].rows[0].role="designated_comparator_evidence"],["lost_clause_evidence",x=>{const k=x[2].rows[0].id;x[3].added_nodes=x[3].added_nodes.filter(n=>n.id!=="EVIDENCE:"+k);}],["lost_clause_review_edge",x=>x[3].added_nodes.find(n=>n.kind==="decision_clause_independent_review").dependencies=[]],["lost_authority_edge",x=>x[3].added_nodes.find(n=>n.kind==="designated_decision_authority").dependencies.pop()],["missing_final_review",x=>x[3].added_nodes.find(n=>n.kind==="selected_option_clause_review").dependencies.pop()],["missing_final_gate",x=>{const r=x[2].rows[0];const n=x[3].updated_parent_nodes.find(n=>n.id==="ACCEPT:"+r.parent);n.dependencies=n.dependencies.filter(d=>d.id!=="SELECTED-REVIEW:"+r.id);}],["missing_d12",x=>{const n=x[3].added_nodes.find(n=>n.kind==="decision_clause_evidence"&&n.decision==="D-23");n.dependencies=n.dependencies.filter(d=>d.id!=="SELECT:D-12");}],["missing_conflict",x=>x[2].conflicts.pop()],["external_role_drift",x=>x[1].rows.flatMap(r=>r.roles).find(r=>r.mode==="external_authorization_required").selection="forbidden"],["future_selection",x=>x[1].rows.flatMap(r=>r.roles).find(r=>r.mode==="earlier_phase_compatibility_only").selection="self"],["explicit_mode_replaced",x=>x[0].contracts[0].packet_routes[0].mode=null],["duplicate_route",x=>x[0].contracts[0].packet_routes[1]=x[0].contracts[0].packet_routes[0]],["fake_graph_receipt",x=>x[3].added_nodes.find(n=>n.kind==="decision_clause_evidence").actual_receipt="fake"],["fake_freeze",x=>x[3].freeze_authorized=true]
 ];
 const controls=cases.map(([id,mut])=>{const x=clone(data);mut(x);try{const r=compileRoutes(x);return{id,detected:!r.ok,errors:r.errors??[]};}catch(e){return{id,detected:false,unexpected_exception:String(e)};}});
 const repeat_identical=JSON.stringify(base)===JSON.stringify(compileRoutes(data));
 return {ok:base.ok&&repeat_identical&&controls.every(r=>r.detected),summary:base.summary??null,errors:base.errors??[],repeat_identical,controls,freeze_authorized:false};
}
try {
 const args=process.argv.slice(2);if(args.length>1||(args.length===1&&args[0]!=='--emit'))throw Error('unknown arguments');
 const raw=pins.map(({path,blob})=>{const bytes=readFileSync(path);const hash=createHash('sha1').update('blob '+bytes.length+String.fromCharCode(0)).update(bytes).digest('hex');if(hash!==blob)throw Error('pinned blob mismatch: '+path);return bytes;});
 const data=raw.slice(0,6).map(x=>JSON.parse(x.toString('utf8')));
 const report=testRoutes(data);if(!report.ok)throw Error(JSON.stringify(report));
 const r=spawnSync(process.execPath,[pins[6].path,'--emit'],{encoding:'utf8',timeout:120000,maxBuffer:32*1024*1024});if(r.status!==0||r.error)throw Error('unified compiler failed: '+(r.stderr||r.stdout||r.error));
 const unified=JSON.parse(r.stdout),projection=compileRoutes(data),combined=attachRoutes(unified,projection);
 const fixtureTests=[['wrong_work',x=>x.decisions[0].routing.packet_routes[0].work='bad'],['wrong_mode',x=>x.decisions[0].routing.packet_routes[0].mode=null],['missing_route',x=>x.decisions[0].routing.packet_routes.pop()],['fake_selection',x=>x.decisions[0].selection.value='fake'],['false_freeze',x=>x.acceptance.freeze_authorized=true]];
 const attachment_controls=fixtureTests.map(([id,mut])=>{const x=JSON.parse(JSON.stringify(unified));mut(x);try{attachRoutes(x,projection);return{id,detected:false}}catch{return{id,detected:true}}});
 if(attachment_controls.some(x=>!x.detected))throw Error('attachment controls failed');
 console.log(JSON.stringify(args[0]==='--emit'?{...combined,route_input_pins:pins}:{...report,attachment_controls,combined_summary:combined.summary},null,2));
}catch(error){console.log(JSON.stringify({ok:false,error:String(error),freeze_authorized:false}));process.exitCode=1;}
