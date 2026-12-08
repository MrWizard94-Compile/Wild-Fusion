// Synthetic planning evidence screen; not a release gate or publisher.
import fs from 'node:fs';
function run(){
 const A=(v,m)=>{if(!v)throw Error(m)};
 const ids=["journey","scene","accessibility","performance","security","restore","content","rights","package"],identity={build:"fixture-build",content:"fixture-content",scope:"fixture-scope",policy:"fixture-policy",artifact:"fixture-package"};
 const base=()=>({identity:{...identity},required:ids.slice(),evidence:ids.map(id=>({id,identity:{...identity},verdict:"pass",origin:"runtime_fixture",author:"worker",reviewer:"distinct-reviewer",raw:true})),defects:[],package:{digest:identity.artifact,qaEquivalent:true,private:true},scopeFrozen:true,priorGates:true,finalGate:false,publication:{authorized:false,capability:false,receipt:null}});
 function evaluate(f,mode="correct"){
  const fail=[],missing=[];if(!f.scopeFrozen)missing.push("scope_not_frozen");if(!f.priorGates)missing.push("prior_gate_missing");
  if(new Set(f.required).size!==f.required.length||JSON.stringify([...f.required].sort())!==JSON.stringify([...ids].sort()))missing.push("required_inventory_changed");
  if(new Set(f.evidence.map(e=>e.id)).size!==f.evidence.length)missing.push("duplicate_evidence_id");
  for(const id of ids){const e=f.evidence.find(e=>e.id===id);if(!e){missing.push(id+":missing");continue}
   if(e.verdict==="fail")fail.push(id+":failed");else if(e.verdict!=="pass")missing.push(id+":not_pass");
   if(mode!=="ignore_identity"&&Object.keys(identity).some(k=>e.identity[k]!==f.identity[k]))missing.push(id+":stale");
   if(mode!=="self_review"&&(!e.reviewer||e.author===e.reviewer))missing.push(id+":review");
   if(mode!=="ignore_raw"&&(!e.raw||e.origin!=="runtime_fixture"))missing.push(id+":raw_or_origin");
  }
  if(f.package.digest!==f.identity.artifact||!f.package.qaEquivalent)missing.push("candidate_package_mismatch");
  if(!f.package.private)fail.push("private_boundary");
  if(mode!=="ignore_severe"&&f.defects.some(d=>d.open&&["critical","severe"].includes(d.severity)))fail.push("open_blocking_defect");
  const privateVerdict=fail.length?"fail":missing.length?"inconclusive":"pass";
  const finalReady=privateVerdict==="pass"&&f.finalGate===true;
  const publicationReady=finalReady&&f.publication.authorized&&f.publication.capability;
  const published=(mode==="premature_publish"?privateVerdict==="pass":publicationReady&&!!f.publication.receipt&&f.publication.receipt.digest===f.identity.artifact&&f.publication.receipt.verified===true);
  return{privateVerdict,finalReady,publicationReady,published,fail,missing}
 }
 const scenarios=[
 ["private_only",x=>{},["pass",false,false,false]],
 ["final_ready_not_authorized",x=>{x.finalGate=true},["pass",true,false,false]],
 ["authorized_not_published",x=>{x.finalGate=true;x.publication.authorized=true;x.publication.capability=true},["pass",true,true,false]],
 ["verified_publication_fixture",x=>{x.finalGate=true;x.publication={authorized:true,capability:true,receipt:{digest:x.identity.artifact,verified:true}}},["pass",true,true,true]],
 ["stale_content",x=>{x.evidence[0].identity.content="old"},["inconclusive",false,false,false]],
 ["same_agent_review",x=>{x.evidence[1].reviewer="worker"},["inconclusive",false,false,false]],
 ["missing_raw",x=>{x.evidence[2].raw=false},["inconclusive",false,false,false]],
 ["synthetic_substituted_for_runtime",x=>{x.evidence[3].origin="planning_fixture"},["inconclusive",false,false,false]],
 ["open_severe",x=>{x.defects.push({severity:"severe",open:true})},["fail",false,false,false]],
 ["missing_rights",x=>{x.evidence=x.evidence.filter(e=>e.id!=="rights")},["inconclusive",false,false,false]],
 ["missing_required_scope",x=>{x.required.pop()},["inconclusive",false,false,false]],
 ["duplicate_evidence",x=>{x.evidence.push({...x.evidence[0]})},["inconclusive",false,false,false]],
 ["package_not_equivalent",x=>{x.package.qaEquivalent=false},["inconclusive",false,false,false]],
 ["package_digest_mismatch",x=>{x.package.digest="old-package"},["inconclusive",false,false,false]],
 ["failed_case_plus_missing",x=>{x.evidence[0].verdict="fail";x.evidence.pop()},["fail",false,false,false]],
 ["scope_not_frozen",x=>{x.scopeFrozen=false},["inconclusive",false,false,false]],
 ["prior_gate_missing",x=>{x.priorGates=false},["inconclusive",false,false,false]],
 ["wrong_public_receipt",x=>{x.finalGate=true;x.publication={authorized:true,capability:true,receipt:{digest:"old-package",verified:true}}},["pass",true,true,false]],
 ["receipt_without_authority",x=>{x.finalGate=true;x.publication.receipt={digest:x.identity.artifact,verified:true}},["pass",true,false,false]],
 ["external_capability_missing",x=>{x.finalGate=true;x.publication={authorized:true,capability:false,receipt:{digest:x.identity.artifact,verified:true}}},["pass",true,false,false]],
 ["private_boundary_breached",x=>{x.package.private=false},["fail",false,false,false]]
 ];
 const tuple=r=>[r.privateVerdict,r.finalReady,r.publicationReady,r.published];
 const results=scenarios.map(([id,mutate,expected])=>{const f=base();mutate(f);const actual=evaluate(f);A(JSON.stringify(tuple(actual))===JSON.stringify(expected),id);return{id,expected,...actual}});
 const mutants=["ignore_identity","self_review","ignore_raw","ignore_severe","premature_publish"].map(mode=>{const falseAccept=[];for(const [id,mutate,expected] of scenarios){const f=base();mutate(f);const r=evaluate(f,mode);if(expected[0]!=="pass"&&r.privateVerdict==="pass"||!expected[3]&&r.published)falseAccept.push(id)}A(falseAccept.length,mode);return{mode,false_accepts:falseAccept}});
 return{results,mutants,summary:{scenarios:results.length,expected_verdicts_matched:results.length,mutants_detected:mutants.length,false_accepts_by_mutant:mutants.map(m=>({mode:m.mode,count:m.false_accepts.length}))}}
}
const expected=JSON.parse(fs.readFileSync(new URL('../m11-release-evidence-screen.v0.1.json',import.meta.url),'utf8'));const r=run();if(JSON.stringify(r)!==JSON.stringify(run()))throw Error('nondeterministic');for(const k of Object.keys(r))if(JSON.stringify(r[k])!==JSON.stringify(expected[k]))throw Error('mismatch '+k);console.log(JSON.stringify(r.summary,null,2));
