// Candidate combined structural suite; not independent semantic acceptance or production authority.
import {spawnSync} from 'node:child_process';
const tools=['compile-prefreeze-overlays.mjs','validate-m6-applicability.mjs','validate-m7-applicability.mjs','validate-m8-m9-applicability.mjs','validate-prefreeze-closure-increment.mjs'];
const results=[];
for(const tool of tools){
 const r=spawnSync(process.execPath,['planning/tools/'+tool],{encoding:'utf8',timeout:120000,maxBuffer:16*1024*1024});
 let report=null;try{report=JSON.parse(r.stdout)}catch{}
 const ok=r.status===0&&!r.error&&report!==null;
 results.push({tool,exit_status:r.status,ok,report,error:r.error?.message??null,stderr:r.stderr||null});
}
console.log(JSON.stringify({status:results.every(x=>x.ok)?'candidate_structural_suite_pass':'candidate_structural_suite_failed',results,freeze_authorized:false},null,2));
if(results.some(x=>!x.ok))process.exitCode=1;
