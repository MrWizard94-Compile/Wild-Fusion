// Candidate authority resolver. No real keys, trust roots, grants, authority or dispatch are provisioned.
// host is privileged input, NEVER candidate-supplied. Host must obtain the current root/state hash/epoch,
// clock, baseline and evaluation ID from an authenticated monotonic store. Read-only repeated scoring is allowed;
// this is stale/cross-scope replay rejection, NOT an atomic single-use execution lease.
// Signed canonical JSON v1; Ed25519 only. State and attestation domain separation.
// Evidence verifier remains source of semantic shape checks; this authenticates receipt signers and lifecycle only.
import {createHash,createPublicKey,generateKeyPairSync,sign,verify} from 'node:crypto';
import {pathToFileURL} from 'node:url';
import {evaluateVerifiedDecision} from './verify-bound-decision-evidence.mjs';
const native={digest:s=>createHash('sha256').update(s,'utf8').digest('hex'),makeKey:()=>{const {publicKey,privateKey}=generateKeyPairSync('ed25519');return {publicKey:publicKey.export({type:'spki',format:'der'}).toString('base64'),privateKey};},sign:(k,s)=>sign(null,Buffer.from(s,'utf8'),k.privateKey).toString('base64'),verify:(k,s,sig)=>{try{if(typeof sig!=='string'||!/^[A-Za-z0-9+/]{86}==$/.test(sig))return false;const raw=Buffer.from(k,'base64');if(raw.toString('base64')!==k)return false;const pub=createPublicKey({key:raw,format:'der',type:'spki'});const b=Buffer.from(sig,'base64');return pub.asymmetricKeyType==='ed25519'&&b.toString('base64')===sig&&verify(null,Buffer.from(s,'utf8'),pub,b);}catch{return false;}}};
function canonical(x){if(x===null||typeof x==="boolean"||typeof x==="string")return JSON.stringify(x);if(typeof x==="number"&&Number.isFinite(x)&&!Object.is(x,-0))return JSON.stringify(x);if(Array.isArray(x))return "["+x.map(canonical).join(",")+"]";if(x&&typeof x==="object"&&(Object.getPrototypeOf(x)===Object.prototype||Object.getPrototypeOf(x)===null))return "{"+Object.keys(x).sort().map(k=>JSON.stringify(k)+":"+canonical(x[k])).join(",")+"}";throw Error("noncanonical_value");}
function authenticate(input,host,crypto){
 const denied=reason=>({ok:false,reason,trust:null,authority_accepted:false,dispatch_allowed:false});
 try{
 const fail=m=>{throw Error(m)},str=x=>typeof x==="string"&&x.length>0&&x.length<=512,h=x=>typeof x==="string"&&/^[a-f0-9]{64}$/.test(x),epoch=x=>Number.isSafeInteger(x)&&x>=0,exact=(x,fields)=>x&&typeof x==="object"&&!Array.isArray(x)&&Object.keys(x).sort().join(" ")===fields.split(" ").sort().join(" "),unique=x=>Array.isArray(x)&&x.length<=4096&&x.every(str)&&new Set(x).size===x.length,eq=(a,b)=>canonical(a)===canonical(b);
 const {objects,state_signature,signatures}=input;
 if(!exact(host,"root_public_key state_hash state_epoch now baseline decision gate evaluation_id max_ttl")||!str(host.root_public_key)||!h(host.state_hash)||!epoch(host.state_epoch)||!epoch(host.now)||!h(host.baseline)||!str(host.decision)||!str(host.gate)||!str(host.evaluation_id)||!epoch(host.max_ttl)||host.max_ttl===0)fail("missing_host_anchor");
 const read=id=>{if(!h(id)||!Object.prototype.hasOwnProperty.call(objects,id))fail("object_missing");const raw=objects[id];if(typeof raw!=="string"||raw.length>2000000||crypto.digest(raw)!==id)fail("object_digest");const v=JSON.parse(raw);if(canonical(v)!==raw)fail("noncanonical");return v;};
 const live=(o)=>epoch(o.issued_at)&&epoch(o.expires_at)&&o.issued_at<=host.now&&host.now<o.expires_at&&o.expires_at-o.issued_at<=host.max_ttl;
 const state=read(host.state_hash);
 if(!crypto.verify(host.root_public_key,"WF-AUTHORITY-STATE-v1\n"+objects[host.state_hash],state_signature))fail("root_signature");
 if(!exact(state,"kind epoch baseline issued_at expires_at grants revoked_keys revoked_objects active")||state.kind!=="authority_state_v1"||state.epoch!==host.state_epoch||state.baseline!==host.baseline||!live(state)||!unique(state.revoked_keys)||!unique(state.revoked_objects)||!Array.isArray(state.grants)||state.grants.length>4096||!Array.isArray(state.active)||state.active.length>4096)fail("state_scope_or_expiry");
 const grants=new Map(),subjects=new Map(),pubs=new Set();
 for(const g of state.grants){
  if(!exact(g,"key_id subject principal public_key roles decisions gates authorities issued_at expires_at")||!str(g.key_id)||!str(g.subject)||!str(g.principal)||!str(g.public_key)||grants.has(g.key_id)||pubs.has(g.public_key)||subjects.has(g.subject)&&subjects.get(g.subject)!==g.principal||!unique(g.roles)||!unique(g.decisions)||!unique(g.gates)||!unique(g.authorities)||!epoch(g.issued_at)||!epoch(g.expires_at)||g.issued_at>=g.expires_at)fail("grant_shape");
  grants.set(g.key_id,g);subjects.set(g.subject,g.principal);pubs.add(g.public_key);
 }
 const activeKeys=new Set();for(const a of state.active){if(!exact(a,"decision gate evaluation_id snapshot_hash")||!str(a.decision)||!str(a.gate)||!str(a.evaluation_id)||!h(a.snapshot_hash))fail("active_shape");const k=canonical([a.decision,a.gate]);if(activeKeys.has(k))fail("duplicate_active_scope");activeKeys.add(k);}
 const active=state.active.find(a=>a.decision===host.decision&&a.gate===host.gate);
 if(!active||active.evaluation_id!==host.evaluation_id||!h(active.snapshot_hash))fail("inactive_or_replayed_evaluation");
 const s=read(active.snapshot_hash);
 if(s.kind!=="decision_trust_snapshot_v1"||s.decision!==host.decision||s.gate!==host.gate||!h(s.procedure_hash)||!h(s.preregistration_receipt)||!unique(s.evidence_receipts)||!unique(s.review_receipts))fail("snapshot_scope");
 const approval=read(s.preregistration_receipt),authority=approval.authority;
 if(!["A0","A1","A2","X"].includes(authority)||approval.decision!==host.decision||approval.gate!==host.gate||approval.procedure_hash!==s.procedure_hash)fail("approval_scope");
 const required=new Map();
 const add=(object_hash,role,subject=null)=>{
  if(!h(object_hash)||state.revoked_objects.includes(object_hash))fail("object_revoked");
  const k=object_hash+"/"+role;if(required.has(k))fail("duplicate_required_signature");required.set(k,{object_hash,role,subject});
 };
 for(const id of [host.state_hash,s.procedure_hash,s.contract_hash])if(!h(id)||state.revoked_objects.includes(id))fail("object_revoked");
 add(active.snapshot_hash,"snapshot_publisher");add(s.preregistration_receipt,"procedure_authority",approval.actor);add(s.preregistration_receipt,"procedure_reviewer",approval.independent_reviewer);
 const evidence=new Map();
 for(const id of s.evidence_receipts){const v=read(id);if(v.kind!=="decision_evidence_v1"||v.decision!==host.decision||v.gate!==host.gate||v.procedure_hash!==s.procedure_hash||!h(v.artifact_hash)||state.revoked_objects.includes(v.artifact_hash))fail("evidence_scope_or_revocation");evidence.set(id,v);add(id,"evidence_producer",v.actor);}
 const reviewed=new Set();
 for(const id of s.review_receipts){const v=read(id),e=evidence.get(v.evidence_hash);if(v.kind!=="independent_review_v1"||v.decision!==host.decision||v.gate!==host.gate||v.procedure_hash!==s.procedure_hash||!e||v.artifact_hash!==e.artifact_hash||reviewed.has(v.evidence_hash))fail("review_scope");reviewed.add(v.evidence_hash);add(id,"evidence_reviewer",v.reviewer);}
 if(reviewed.size!==evidence.size)fail("missing_review");
 if(!Array.isArray(signatures)||signatures.length!==required.size)fail("signature_inventory");
 const checked=new Map(),signer=(hash,role)=>checked.get(hash+"/"+role);
 for(const envelope of signatures){
  if(!exact(envelope,"payload signature")||!exact(envelope.payload,"kind object_hash role key_id decision gate baseline evaluation_id state_epoch issued_at expires_at"))fail("signature_shape");
  const t=envelope.payload,k=t.object_hash+"/"+t.role,r=required.get(k),g=grants.get(t.key_id);
  if(!r||checked.has(k)||t.kind!=="authority_attestation_v1"||t.decision!==host.decision||t.gate!==host.gate||t.baseline!==host.baseline||t.evaluation_id!==host.evaluation_id||t.state_epoch!==host.state_epoch||!live(t))fail("attestation_scope_or_expiry");
  if(!g||state.revoked_keys.includes(g.key_id)||host.now<g.issued_at||host.now>=g.expires_at||t.issued_at<g.issued_at||t.expires_at>g.expires_at||!g.roles.includes(t.role)||!g.decisions.includes(host.decision)||!g.gates.includes(host.gate)||!g.authorities.includes(authority)||r.subject!==null&&g.subject!==r.subject)fail("grant_scope_or_revocation");
  if(!crypto.verify(g.public_key,"WF-AUTHORITY-ATTESTATION-v1\n"+canonical(t),envelope.signature))fail("attestation_signature");
  checked.set(k,g.principal);
 }
 if(checked.size!==required.size)fail("missing_attestation");
 const publisher=signer(active.snapshot_hash,"snapshot_publisher"),approver=signer(s.preregistration_receipt,"procedure_authority"),reviewer=signer(s.preregistration_receipt,"procedure_reviewer");
 if(new Set([publisher,approver,reviewer]).size!==3)fail("approval_independence");
 for(const id of s.review_receipts){const v=read(id),prod=signer(v.evidence_hash,"evidence_producer"),rev=signer(id,"evidence_reviewer");if(prod===rev||publisher===prod||publisher===rev)fail("evidence_independence");}
 const proc=read(s.procedure_hash);for(const k of ["fixture_hash","rubric_hash","budget_hash","scope_hash"])if(!h(proc[k])||state.revoked_objects.includes(proc[k]))fail("procedure_component_revoked");
 return {ok:true,status:"authenticated_snapshot_for_recommendation_only",trust:{snapshot_hash:active.snapshot_hash,expected_decision:host.decision,expected_gate:host.gate},authority_accepted:false,dispatch_allowed:false};
 }catch(e){return denied(e.message);}
}
function fixtures(crypto){
 const clone=x=>JSON.parse(JSON.stringify(x)),D="D-01",G="M5",now=1000;
 function build(){
  const objects={},put=x=>{const raw=canonical(x),id=crypto.digest(raw);objects[id]=raw;return id;};
  const key=label=>crypto.makeKey(label),root=key("root"),baseline=crypto.digest("baseline");
  const keys=["publisher","authority","approval-review","producer","reviewer"].map(key);
  const roles=["snapshot_publisher","procedure_authority","procedure_reviewer","evidence_producer","evidence_reviewer"];
  const grants=keys.map((k,i)=>({key_id:"k"+i,subject:"subject"+i,principal:"principal"+i,public_key:k.publicKey,roles:[roles[i]],decisions:[D],gates:[G],authorities:["A2"],issued_at:900,expires_at:1100}));
  const contract_hash=crypto.digest("contract"),ph=put({fixture_hash:crypto.digest("fixture"),rubric_hash:crypto.digest("rubric"),budget_hash:crypto.digest("budget"),scope_hash:crypto.digest("scope")});
  const pr=put({authority:"A2",decision:D,gate:G,procedure_hash:ph,actor:"subject1",independent_reviewer:"subject2"});
  const art=crypto.digest("artifact"),ev=put({kind:"decision_evidence_v1",decision:D,gate:G,procedure_hash:ph,artifact_hash:art,actor:"subject3"});
  const rev=put({kind:"independent_review_v1",decision:D,gate:G,procedure_hash:ph,evidence_hash:ev,artifact_hash:art,reviewer:"subject4"});
  const sh=put({kind:"decision_trust_snapshot_v1",decision:D,gate:G,contract_hash,procedure_hash:ph,preregistration_receipt:pr,evidence_receipts:[ev],review_receipts:[rev]});
  const state={kind:"authority_state_v1",epoch:7,baseline,issued_at:950,expires_at:1050,grants,revoked_keys:[],revoked_objects:[],active:[{decision:D,gate:G,evaluation_id:"eval-7",snapshot_hash:sh}]};
  const state_hash=put(state),state_signature=crypto.sign(root,"WF-AUTHORITY-STATE-v1\n"+objects[state_hash]);
  const signatures=[sh,pr,pr,ev,rev].map((object_hash,i)=>{const payload={kind:"authority_attestation_v1",object_hash,role:roles[i],key_id:"k"+i,decision:D,gate:G,baseline,evaluation_id:"eval-7",state_epoch:7,issued_at:970,expires_at:1030};return {payload,signature:crypto.sign(keys[i],"WF-AUTHORITY-ATTESTATION-v1\n"+canonical(payload))};});
  return {input:{objects,state_signature,signatures},host:{root_public_key:root.publicKey,state_hash,state_epoch:7,now,baseline,decision:D,gate:G,evaluation_id:"eval-7",max_ttl:300},root,keys,refs:{sh,pr,ev,rev,art,ph}};
 }
 const base=build(),resign=(x,mut)=>{const s=JSON.parse(x.input.objects[x.host.state_hash]);mut(s);const raw=canonical(s),id=crypto.digest(raw);x.input.objects[id]=raw;x.host.state_hash=id;x.input.state_signature=crypto.sign(x.root,"WF-AUTHORITY-STATE-v1\n"+raw);},reattest=(x,i,mut)=>{const e=x.input.signatures[i];mut(e.payload);e.signature=crypto.sign(x.keys[i],"WF-AUTHORITY-ATTESTATION-v1\n"+canonical(e.payload));};
 // Preserve private fixture key handles without JSON copying them.
 const cases=[
 ["root_signature",x=>x.input.state_signature="bad"],["wrong_root",x=>x.host.root_public_key=x.keys[0].publicKey],["state_tamper",x=>x.input.objects[x.host.state_hash]+=" "],["stale_epoch",x=>x.host.state_epoch=8],["expired_state",x=>x.host.now=1050],["expired_attestation",x=>x.host.now=1030],["future_attestation",x=>reattest(x,0,p=>p.issued_at=1001)],["ttl_exceeded",x=>x.host.max_ttl=50],["wrong_baseline",x=>x.host.baseline=crypto.digest("other")],["wrong_gate",x=>x.host.gate="M2"],["wrong_decision",x=>x.host.decision="D-02"],["replay_evaluation",x=>x.host.evaluation_id="eval-8"],["missing_active",x=>resign(x,s=>s.active=[])],["duplicate_active",x=>resign(x,s=>s.active.push(s.active[0]))],["revoked_key",x=>resign(x,s=>s.revoked_keys=["k3"])],["revoked_evidence",x=>resign(x,s=>s.revoked_objects=[x.refs.ev])],["revoked_artifact",x=>resign(x,s=>s.revoked_objects=[x.refs.art])],["revoked_procedure",x=>resign(x,s=>s.revoked_objects=[x.refs.ph])],["wrong_role",x=>resign(x,s=>s.grants[3].roles=["evidence_reviewer"])],["wrong_authority",x=>resign(x,s=>s.grants[1].authorities=["A1"])],["wrong_subject",x=>resign(x,s=>s.grants[4].subject="impostor")],["same_principal_alias",x=>resign(x,s=>s.grants[4].principal=s.grants[3].principal)],["publisher_alias",x=>resign(x,s=>s.grants[0].principal=s.grants[3].principal)],["duplicate_public_key",x=>resign(x,s=>s.grants[4].public_key=s.grants[3].public_key)],["missing_signature",x=>x.input.signatures.pop()],["duplicate_signature",x=>x.input.signatures[4]=x.input.signatures[3]],["forged_signature",x=>x.input.signatures[3].signature=x.input.signatures[4].signature],["attestation_replay",x=>reattest(x,3,p=>p.evaluation_id="older")],["attestation_epoch",x=>reattest(x,3,p=>p.state_epoch=6)],["attestation_scope",x=>reattest(x,3,p=>p.gate="M2")],["expired_grant",x=>resign(x,s=>s.grants[3].expires_at=999)],["missing_object",x=>delete x.input.objects[x.refs.rev]]
 ];
 const positive=authenticate(base.input,base.host,crypto),negatives=cases.map(([id,mut])=>{const x=build();mut(x);const r=authenticate(x.input,x.host,crypto);return{id,detected:!r.ok&&r.trust===null&&!r.authority_accepted&&!r.dispatch_allowed,reason:r.reason};});
 return {ok:positive.ok&&negatives.every(x=>x.detected),positive,negatives,freeze_authorized:false,production_authorized:false};
}
export function authenticateDecisionSnapshot(input,host){return authenticate(input,host,native);}
export function evaluateAuthenticatedDecision(input,host){const result=authenticateDecisionSnapshot(input,host);if(!result.ok)return {status:'inconclusive',reason:result.reason,recommendation:null,authority_accepted:false,dispatch_allowed:false};return evaluateVerifiedDecision({contract:input.contract,run:input.run,objects:input.objects,trust:result.trust});}
export function selfTest(){return fixtures(native);}
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){const r=selfTest();console.log(JSON.stringify(r,null,2));if(!r.ok)process.exitCode=1;}
