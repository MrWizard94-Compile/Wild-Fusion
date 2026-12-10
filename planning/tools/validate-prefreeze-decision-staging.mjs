import {readFileSync} from 'node:fs';
function build(data){
 const [a,w]=data,wm=new Map(w.packages.map(x=>[x.id,x])),rows=a.rows,decisions=a.decisions,nodes=[],staged=new Set(["M6","M7","M8","M9","M10"]);
 const dep=(id,receipt)=>({id,receipt}),add=(id,kind,dependencies,scope)=>nodes.push({id,kind,dependencies,scope,actual_receipt:null});
 add("AUTH:PREFREEZE","external_freeze_authority",[],"Actual accepted PLAN-010 and separate production authorization; not supplied by model.");
 add("AUTH:STAGING","approved_staging_contract",[dep("AUTH:PREFREEZE","accepted")],"Independently adopted staging contract, procedure, scope and resource authorization; no dispatch while absent.");
 for(const p of w.packages){
  const phase=staged.has(p.milestone),local=rows.filter(r=>r.parent===p.id);
  if(phase){
   const deps=[dep("AUTH:STAGING","accepted"),...p.depends_on.map(id=>wm.get(id).milestone===p.milestone?dep("STAGE:"+id,"reviewed_candidate_only"):dep("FINAL:"+id,"accepted"))];
   add("STAGE:"+p.id,"bounded_candidate_workspace",deps,"Reviewed provisional harness and isolated artifacts only; no final package acceptance, unselected policy deployment, or next-milestone access. Original leases, capabilities, commands and review still required.");
  }
  add("RESIDUAL:"+p.id,"existing_unresolved_barrier",[],"Existing residual is unchanged and remains unresolved; actual accepted disposition required.");
  const deps=[dep("AUTH:PREFREEZE","accepted"),dep("RESIDUAL:"+p.id,"accepted"),...p.depends_on.map(id=>dep("FINAL:"+id,"accepted"))];
  if(phase)deps.push(dep("STAGE:"+p.id,"reviewed_candidate_only"),...local.map(r=>dep("SELECTED:"+r.id,"independently_reviewed_selected_option")));
  if(p.id==="G-"+p.milestone)deps.push(...decisions.filter(d=>d.phase===p.milestone).map(d=>dep("DECISION:"+d.id,"authority_accepted")));
  add("FINAL:"+p.id,"existing_parent_acceptance_boundary",deps,"Additional model obligations only: original graph's complete integration, registered cases, outputs, ownership, asset and evidence acceptance remain mandatory; not a substitute for the original graph.");
 }
 for(const r of rows){
  const d=decisions.find(d=>d.id===r.decision),deps=[dep("STAGE:"+r.parent,"reviewed_candidate_only"),...d.cross_decision_prerequisites.map(id=>dep("DECISION:"+id,"authority_accepted"))];
  add("EVAL:"+r.id,"bounded_decision_evaluation",deps,"Explicitly authorized option-specific procedure and local scope, actual evidence, no claim of selected policy. Shared packet references may be split by decision clause only when independently shown separable.");
  add("REVIEW:"+r.id,"independent_candidate_review",[dep("EVAL:"+r.id,"candidate_evidence")],"Distinct reviewer checks candidate procedure, option, raw evidence, negatives, fixture and provenance; no final policy acceptance.");
  add("SELECTED:"+r.id,"independent_selected_option_regression",[dep("REVIEW:"+r.id,"reviewed_candidate_only"),dep("DECISION:"+r.decision,"authority_accepted")],"Actual selected-option regression on matching build, scope and decision revision, distinct reviewer; quarantine nonselected artifacts.");
 }
 for(const d of decisions){
  const rr=rows.filter(r=>r.decision===d.id);
  add("DECISION:"+d.id,"designated_authority_decision",[...rr.map(r=>dep("REVIEW:"+r.id,"reviewed_candidate_only")),...d.cross_decision_prerequisites.map(id=>dep("DECISION:"+id,"authority_accepted"))],"Designated "+d.authority+" authority only; all scoped comparator/contributor reviews, complete contract hard gates, accepted procedure and actual selection receipt. No self-approval or invented evidence.");
 }
 return nodes;
}
function check(nodes,data){
 const [a,w]=data,wm=new Map(w.packages.map(x=>[x.id,x])),map=new Map(nodes.map(x=>[x.id,x])),errors=[],fail=(k,id)=>errors.push(k+":"+id),staged=new Set(["M6","M7","M8","M9","M10"]),same=(a,b)=>JSON.stringify([...a].sort())===JSON.stringify([...b].sort()),has=(id,d,r)=>map.get(id)?.dependencies.some(x=>x.id===d&&x.receipt===r);
 if(map.size!==nodes.length)fail("DUPLICATE","nodes");
 for(const n of nodes){if(n.actual_receipt!==null)fail("FALSE_RECEIPT",n.id);if(new Set(n.dependencies.map(x=>x.id)).size!==n.dependencies.length)fail("DUPLICATE",n.id);for(const d of n.dependencies)if(!map.has(d.id))fail("ORPHAN",n.id+"/"+d.id);}
 const pending=new Map(nodes.map(x=>[x.id,new Set(x.dependencies.map(y=>y.id))])),order=[];while(pending.size){const ready=[...pending].filter(([k,v])=>!v.size).map(([k])=>k).sort();if(!ready.length){fail("CYCLE","model");break;}for(const id of ready){order.push(id);pending.delete(id);for(const v of pending.values())v.delete(id);}}
 if(!has("AUTH:STAGING","AUTH:PREFREEZE","accepted"))fail("FREEZE","stage");
 if(!same(nodes.filter(x=>x.kind==="existing_parent_acceptance_boundary").map(x=>x.id),w.packages.map(p=>"FINAL:"+p.id))||!same(nodes.filter(x=>x.kind==="existing_unresolved_barrier").map(x=>x.id),w.packages.map(p=>"RESIDUAL:"+p.id)))fail("PARENT_COUNT","all");
 for(const p of w.packages){const final="FINAL:"+p.id,stage="STAGE:"+p.id;
  if(!has(final,"AUTH:PREFREEZE","accepted")||!has(final,"RESIDUAL:"+p.id,"accepted")||!p.depends_on.every(id=>has(final,"FINAL:"+id,"accepted")))fail("FINAL_BOUNDARY",p.id);
  if(staged.has(p.milestone)){
   if(!has(stage,"AUTH:STAGING","accepted")||!has(final,stage,"reviewed_candidate_only"))fail("STAGE_AUTHORITY",p.id);
   for(const id of p.depends_on){const samePhase=wm.get(id).milestone===p.milestone;if(!has(stage,(samePhase?"STAGE:":"FINAL:")+id,samePhase?"reviewed_candidate_only":"accepted"))fail("PHASE_ENTRY",p.id+"/"+id);}
   if(map.get(stage)?.dependencies.some(x=>x.id.startsWith("DECISION:")||x.id.startsWith("FINAL:")&&wm.get(x.id.slice(6))?.milestone===p.milestone))fail("PREMATURE_VALUE",p.id);
  }
  if(p.id==="G-"+p.milestone&&!a.decisions.filter(d=>d.phase===p.milestone).every(d=>has(final,"DECISION:"+d.id,"authority_accepted")))fail("GATE_VALUE",p.id);
 }
 if(!same(nodes.filter(x=>x.kind==="bounded_decision_evaluation").map(x=>x.id),a.rows.map(r=>"EVAL:"+r.id)))fail("EVAL_COUNT","all");
 for(const r of a.rows){const e="EVAL:"+r.id,b="REVIEW:"+r.id,s="SELECTED:"+r.id,d="DECISION:"+r.decision,contract=a.decisions.find(x=>x.id===r.decision);
  if(!has(e,"STAGE:"+r.parent,"reviewed_candidate_only")||!has(b,e,"candidate_evidence")||!has(d,b,"reviewed_candidate_only")||!has(s,b,"reviewed_candidate_only")||!has(s,d,"authority_accepted")||!has("FINAL:"+r.parent,s,"independently_reviewed_selected_option"))fail("EVIDENCE_CHAIN",r.id);
  if(map.get(e)?.dependencies.some(x=>x.id==="DECISION:"+r.decision)||!contract.cross_decision_prerequisites.every(id=>has(e,"DECISION:"+id,"authority_accepted")))fail("EVALUATION_BOUNDARY",r.id);
 }
 for(const d of a.decisions)if(!d.cross_decision_prerequisites.every(id=>has("DECISION:"+d.id,"DECISION:"+id,"authority_accepted"))||map.get("DECISION:"+d.id)?.kind!=="designated_authority_decision")fail("DECISION_AUTHORITY",d.id);
 const closure=id=>{const seen=new Set(),todo=[id];while(todo.length){const x=todo.pop();if(seen.has(x))continue;seen.add(x);todo.push(...(map.get(x)?.dependencies??[]).map(y=>y.id));}return seen;};
 if([...closure("FINAL:G-1.0")].some(id=>["FINAL:WP-PUBLISH","FINAL:WP-M12","FINAL:WP-POST-MODS"].includes(id)))fail("PUBLICATION_CYCLE","final");
 return{errors:errors.sort(),topological_order:order};
}
function controls(nodes,data){
 const mutations=[["missing_freeze","FREEZE",x=>x.find(n=>n.id==="AUTH:STAGING").dependencies=[]],["fake_receipt","FALSE_RECEIPT",x=>x[0].actual_receipt="fake"],["missing_residual","FINAL_BOUNDARY",x=>x.find(n=>n.id==="FINAL:WP-F-001").dependencies=x.find(n=>n.id==="FINAL:WP-F-001").dependencies.filter(d=>!d.id.startsWith("RESIDUAL:"))],["prior_phase_provisional","PHASE_ENTRY",x=>{const n=x.find(n=>n.id==="STAGE:WP-F-001");n.dependencies.find(d=>d.id==="FINAL:G-M5").receipt="reviewed_candidate_only"}],["same_phase_final_prerequisite","PREMATURE_VALUE",x=>x.find(n=>n.id==="STAGE:WP-F-002").dependencies.push({id:"FINAL:WP-F-001",receipt:"accepted"})],["self_decision_prerequisite","EVALUATION_BOUNDARY",x=>x.find(n=>n.kind==="bounded_decision_evaluation").dependencies.push({id:"DECISION:"+data[0].rows[0].decision,receipt:"authority_accepted"})],["missing_candidate_review","EVIDENCE_CHAIN",x=>x.find(n=>n.kind==="independent_candidate_review").dependencies=[]],["selected_without_decision","EVIDENCE_CHAIN",x=>x.find(n=>n.kind==="independent_selected_option_regression").dependencies=x.find(n=>n.kind==="independent_selected_option_regression").dependencies.filter(d=>!d.id.startsWith("DECISION:"))],["gate_bypass","GATE_VALUE",x=>x.find(n=>n.id==="FINAL:G-M6").dependencies=x.find(n=>n.id==="FINAL:G-M6").dependencies.filter(d=>!d.id.startsWith("DECISION:"))],["raid_policy_missing","DECISION_AUTHORITY",x=>x.find(n=>n.id==="DECISION:D-23").dependencies=x.find(n=>n.id==="DECISION:D-23").dependencies.filter(d=>d.id!=="DECISION:D-12")],["missing_evaluation","EVAL_COUNT",x=>x.splice(x.findIndex(n=>n.kind==="bounded_decision_evaluation"),1)],["circular_authority","CYCLE",x=>x.find(n=>n.id==="AUTH:PREFREEZE").dependencies.push({id:"FINAL:G-1.0",receipt:"accepted"})],["publication_before_private","PUBLICATION_CYCLE",x=>x.find(n=>n.id==="FINAL:G-1.0").dependencies.push({id:"FINAL:WP-PUBLISH",receipt:"accepted"})]];
 return mutations.map(([id,expected,mut])=>{const x=JSON.parse(JSON.stringify(nodes));mut(x);return{id,expected,detected:check(x,data).errors.some(y=>y.startsWith(expected+":"))}});
}
const read=p=>JSON.parse(readFileSync(p,'utf8'));const data=["planning/prefreeze-same-phase-decision-adjudication.v0.1.json","planning/work-packages.v0.1.json"].map(read),nodes=build(data),saved=read('planning/prefreeze-decision-staging-model.v0.1.json'),a=check(nodes,data),negative_controls=controls(nodes,data),matches=JSON.stringify(nodes)===JSON.stringify(saved.nodes)&&JSON.stringify(a.topological_order)===JSON.stringify(saved.topological_order),repeat_identical=JSON.stringify(nodes)===JSON.stringify(build(data));const ok=!a.errors.length&&matches&&repeat_identical&&negative_controls.every(x=>x.detected);console.log(JSON.stringify({errors:a.errors,negative_controls,matches,repeat_identical,ok,freeze_authorized:false},null,2));if(!ok)process.exitCode=1;
