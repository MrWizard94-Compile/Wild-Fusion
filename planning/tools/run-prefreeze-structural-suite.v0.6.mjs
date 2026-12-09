// Unified structural suite; no freeze authority.
import {spawnSync} from 'node:child_process';
const tools=['compile-prefreeze-overlays.mjs','validate-m6-applicability.mjs','validate-m7-applicability.mjs','validate-m8-m9-applicability.mjs','validate-prefreeze-closure-increment.mjs','validate-prefreeze-phase-routes.mjs','validate-source-anchor-integrity.mjs','validate-prefreeze-decision-phases.mjs'];
const results=tools.map(tool=>{const r=spawnSync(process.execPath,['planning/tools/'+tool],{encoding:'utf8',timeout:120000,maxBuffer:16*1024*1024});let report=null;try{report=JSON.parse(r.stdout)}catch{}return {tool,exit_status:r.status,ok:r.status===0&&!r.error&&report!==null,report,error:r.error?.message??null,stderr:r.stderr||null};});
console.log(JSON.stringify({status:results.every(x=>x.ok)?'candidate_structural_suite_pass':'candidate_structural_suite_failed',results,freeze_authorized:false},null,2));if(results.some(x=>!x.ok))process.exitCode=1;
