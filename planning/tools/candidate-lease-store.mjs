// Candidate-only SQLite transaction host. Requires Node 22+ node:sqlite.
// Never treat the database or fixture host as an authority source. No production dispatch.
// Use a private local filesystem; network FS, rollback of the whole DB, hostile writers,
// authenticated host receipts, real process fencing and resource metering are out of scope.
import {DatabaseSync} from 'node:sqlite';
import {createHash} from 'node:crypto';
import {mkdtempSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import {spawn} from 'node:child_process';
const hash=s=>createHash('sha256').update(s,'utf8').digest('hex');
const json=x=>JSON.stringify(x);
const nat=x=>Number.isSafeInteger(x)&&x>=0;
const fail=m=>{throw Error(m);};
const blocked=reason=>({ok:false,reason,dispatch_allowed:false,production_authorized:false});
function open(path){
 const db=new DatabaseSync(path);
 try{db.exec('PRAGMA busy_timeout=10000; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;');return db;}catch(e){db.close();throw e;}
}
function tx(db,fn){db.exec('BEGIN IMMEDIATE');try{const r=fn();db.exec('COMMIT');return r;}catch(e){try{db.exec('ROLLBACK');}catch{}throw e;}}
function stateShape(s){
 if(!s||s.kind!=='candidate_lease_state_v1'||!nat(s.revision)||!nat(s.highwater_time)||!Array.isArray(s.used_request_ids)||s.used_request_ids.length!==s.revision||new Set(s.used_request_ids).size!==s.revision||s.used_request_ids.some(x=>typeof x!=='string'||!x))fail('invalid_candidate_state');
}
const entryHash=(revision,requestId,prev,stateHash)=>hash(json(['WF-CANDIDATE-LEASE-JOURNAL-v1',revision,requestId,prev,stateHash]));
export function initializeCandidateStore(path,initial){
 stateShape(initial);if(initial.revision!==0||!Array.isArray(initial.leases)||initial.leases.length!==0)fail('genesis_only');
 const db=open(path);
 try{return tx(db,()=>{
  db.exec('CREATE TABLE IF NOT EXISTS current_state (id INTEGER PRIMARY KEY CHECK(id=1), revision INTEGER NOT NULL, body TEXT NOT NULL, digest TEXT NOT NULL, tip TEXT NOT NULL); CREATE TABLE IF NOT EXISTS journal (revision INTEGER PRIMARY KEY, request_id TEXT UNIQUE, previous TEXT NOT NULL, state_hash TEXT NOT NULL, entry_hash TEXT NOT NULL);');
  if(db.prepare('SELECT id FROM current_state').get()||db.prepare('SELECT revision FROM journal LIMIT 1').get())fail('already_initialized');
  const body=json(initial),digest=hash(body),tip=entryHash(0,null,'genesis',digest);
  db.prepare('INSERT INTO current_state VALUES(1,0,?,?,?)').run(body,digest,tip);db.prepare('INSERT INTO journal VALUES(0,NULL,?,?,?)').run('genesis',digest,tip);return {revision:0,digest,tip};
 });}finally{db.close();}
}
function readVerified(db){
 const row=db.prepare('SELECT revision,body,digest,tip FROM current_state WHERE id=1').get();if(!row||!nat(row.revision)||hash(row.body)!==row.digest)fail('state_digest_mismatch');
 const state=JSON.parse(row.body);stateShape(state);if(state.revision!==row.revision)fail('state_revision_mismatch');
 const history=db.prepare('SELECT revision,request_id,previous,state_hash,entry_hash FROM journal ORDER BY revision').all();
 if(history.length!==row.revision+1)fail('journal_length');let prev='genesis';
 for(let i=0;i<history.length;i++){const r=history[i],id=i===0?null:state.used_request_ids[i-1];if(r.revision!==i||r.request_id!==id||r.previous!==prev||r.entry_hash!==entryHash(i,id,prev,r.state_hash))fail('journal_chain');prev=r.entry_hash;}
 if(prev!==row.tip||history.at(-1).state_hash!==row.digest)fail('journal_tip');return {row,state};
}
export function readCandidateStore(path){const db=open(path);try{return tx(db,()=>readVerified(db).state);}finally{db.close();}}
function apply(path,request,host,transition,afterWrite){
 let db;try{
  if(host?.kind!=='synthetic_trusted_host_fixture'||typeof transition!=='function'||!request||!nat(request.expected_revision)||typeof request.request_id!=='string'||!request.request_id)fail('fixture_only');
  db=open(path);return tx(db,()=>{
   const {row,state}=readVerified(db);
   if(request.expected_revision!==row.revision||state.used_request_ids.includes(request.request_id))return blocked('stale_or_replayed_request');
   // Transition must be trusted local code, not agent-supplied; no side effects inside it.
   const result=transition(JSON.parse(row.body),request,host);
   if(!result?.ok)return blocked(result?.reason??'transition_rejected');
   if(result.dispatch_allowed!==false||result.production_authorized!==false||result.status!=='candidate_transition_requires_atomic_host_commit')fail('noncandidate_transition');
   const next=result.state;stateShape(next);
   if(next.revision!==row.revision+1||next.highwater_time<state.highwater_time||next.highwater_time!==host.now||json(next.used_request_ids)!==json([...state.used_request_ids,request.request_id]))fail('transition_revision_or_time');
   for(const k of ['kind','baseline','environment','registry','freeze_receipt','authority_epoch','limits','max_active','max_lease_seconds'])if(json(next[k])!==json(state[k]))fail('immutable_state_field:'+k);
   const body=json(next),digest=hash(body),tip=entryHash(next.revision,request.request_id,row.tip,digest);
   const changes=db.prepare('UPDATE current_state SET revision=?,body=?,digest=?,tip=? WHERE id=1 AND revision=? AND digest=?').run(next.revision,body,digest,tip,row.revision,row.digest).changes;
   if(changes!==1)fail('cas_conflict');db.prepare('INSERT INTO journal VALUES(?,?,?,?,?)').run(next.revision,request.request_id,row.tip,digest,tip);
   if(afterWrite)afterWrite(); // private crash-injection hook; public interface cannot supply it
   return {ok:true,status:'candidate_transition_committed',revision:next.revision,digest,tip,lease:result.lease??null,dispatch_allowed:false,production_authorized:false};
  });
 }catch(e){return blocked(e.message);}finally{if(db)db.close();}
}
export function applyCandidateTransition(path,request,host,transition){return apply(path,request,host,transition);}
// Synthetic transition fixture tests the transaction host, not semantic lease validation.
function genesis(){return {kind:'candidate_lease_state_v1',revision:0,highwater_time:100,baseline:'a'.repeat(40),environment:'b'.repeat(64),registry:'c'.repeat(64),freeze_receipt:'d'.repeat(64),authority_epoch:1,limits:{wall_seconds:100,compute_units:100,storage_bytes:100,external_spend_cents:0},max_active:1,max_lease_seconds:30,leases:[],used_request_ids:[]};}
const fixtureHost={kind:'synthetic_trusted_host_fixture',now:101};
const req=(id,revision)=>({request_id:id,expected_revision:revision});
function fixtureTransition(s,r,h){return {ok:true,status:'candidate_transition_requires_atomic_host_commit',state:{...s,revision:s.revision+1,highwater_time:h.now,used_request_ids:[...s.used_request_ids,r.request_id]},lease:null,dispatch_allowed:false,production_authorized:false};}
function worker(path,id,crash=false){const r=apply(path,req(id,0),fixtureHost,fixtureTransition,crash?()=>process.exit(77):undefined);console.log(json(r));}
function child(path,id,crash=false){return new Promise((resolve,reject)=>{const p=spawn(process.execPath,[fileURLToPath(import.meta.url),'--fixture-worker',path,id,crash?'crash':'normal'],{stdio:['ignore','pipe','pipe']});let out='',err='';p.stdout.on('data',b=>out+=b);p.stderr.on('data',b=>err+=b);p.on('error',reject);p.on('close',code=>resolve({code,out,err}));});}
export async function selfTest(){
 const dir=mkdtempSync(join(tmpdir(),'wf-candidate-store-')),checks=[];
 const check=(id,pass)=>checks.push({id,pass:Boolean(pass)});
 try{
  const path=join(dir,'race.sqlite');initializeCandidateStore(path,genesis());
  check('genesis',readCandidateStore(path).revision===0);
  const race=await Promise.all([child(path,'race-a'),child(path,'race-b')]);const results=race.map(r=>JSON.parse(r.out));
  check('two_process_single_commit',race.every(r=>r.code===0)&&results.filter(r=>r.ok).length===1&&results.filter(r=>r.reason==='stale_or_replayed_request').length===1&&readCandidateStore(path).revision===1);
  const winner=readCandidateStore(path).used_request_ids[0];
  check('request_replay',!applyCandidateTransition(path,req(winner,1),fixtureHost,fixtureTransition).ok);
  check('stale_revision',!applyCandidateTransition(path,req('stale',0),fixtureHost,fixtureTransition).ok);
  check('reject_nonfixture',!applyCandidateTransition(path,req('prod',1),{kind:'production',now:101},fixtureTransition).ok);
  check('reject_dispatch',!applyCandidateTransition(path,req('dispatch',1),fixtureHost,(...a)=>({...fixtureTransition(...a),dispatch_allowed:true})).ok);
  check('reject_wrong_revision',!applyCandidateTransition(path,req('revision',1),fixtureHost,(...a)=>{const r=fixtureTransition(...a);r.state.revision=9;return r;}).ok);
  check('reject_immutable_mutation',!applyCandidateTransition(path,req('mutate',1),fixtureHost,(...a)=>{const r=fixtureTransition(...a);r.state.authority_epoch=2;return r;}).ok);
  check('reject_transition_without_state_change',!applyCandidateTransition(path,req('noop',1),fixtureHost,()=>({ok:false,reason:'blocked'})).ok&&readCandidateStore(path).revision===1);
  check('second_commit',applyCandidateTransition(path,req('next',1),fixtureHost,fixtureTransition).ok&&readCandidateStore(path).revision===2);
  const crashPath=join(dir,'crash.sqlite');initializeCandidateStore(crashPath,genesis());const crash=await child(crashPath,'crash',true);
  check('crash_after_writes_before_commit',crash.code===77&&readCandidateStore(crashPath).revision===0);
  check('retry_after_crash',applyCandidateTransition(crashPath,req('crash',0),fixtureHost,fixtureTransition).ok&&readCandidateStore(crashPath).revision===1);
  const tamper=open(path);tamper.prepare('UPDATE journal SET previous=? WHERE revision=1').run('bad');tamper.close();
  check('journal_tamper',!applyCandidateTransition(path,req('after-tamper',2),fixtureHost,fixtureTransition).ok);
  const bodyTamper=open(crashPath);bodyTamper.exec("UPDATE current_state SET body='{}'");bodyTamper.close();
  check('state_tamper',!applyCandidateTransition(crashPath,req('after-tamper',1),fixtureHost,fixtureTransition).ok);
  return {ok:checks.every(x=>x.pass),checks,production_authorized:false,dispatch_allowed:false,real_concurrent_processes:2,fixture_transition_only:true};
 }finally{rmSync(dir,{recursive:true,force:true});}
}
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){if(process.argv[2]==='--fixture-worker')worker(process.argv[3],process.argv[4],process.argv[5]==='crash');else if(process.argv.length===2){const r=await selfTest();console.log(json(r));if(!r.ok)process.exitCode=1;}else process.exitCode=2;}
