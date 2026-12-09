// Planning-only abstract fixture; not real networking or power implementation.
function admission(s,r,mutant=""){
 const key=r.id,signature=JSON.stringify(r);const prev=s.receipts[key];
 if(prev&&! (mutant==="replay"))return prev.signature===signature?{state:s,outcome:"replay",receipt:prev}:{state:s,outcome:"id_conflict"};
 if(!r.authorized&&mutant!=="authority"||!r.inRange||!r.legalTarget||!r.cooldownReady||!r.chargeReady||r.revision!==s.revision||!Number.isInteger(r.delay)||r.delay<0||r.delay>3||!Number.isInteger(r.delta)||r.delta<=0||r.delta>s.health||r.delta>s.condition)return{state:s,outcome:"denied"};
 const receipt={signature,revision:s.revision+1,delta:r.delta};
 const next={health:s.health-r.delta,condition:s.condition-r.delta,revision:s.revision+1,receipts:{...s.receipts,[key]:receipt},journal:[...s.journal,receipt]};
 if(mutant==="partial")next.condition=s.condition;
 if(mutant==="replay")return{state:{...next,revision:s.revision+1},outcome:"accepted",receipt};
 return{state:next,outcome:"accepted",receipt};
}
function fuel(s,r,mutant=""){
 const signature=JSON.stringify(r),prev=s.receipts[r.id];
 if(prev&&mutant!=="replay")return prev.signature===signature?{state:s,outcome:"replay",receipt:prev}:{state:s,outcome:"id_conflict"};
 if(r.revision!==s.revision||!Number.isSafeInteger(r.units)||r.units<=0||r.units>s.fuel||!Number.isSafeInteger(r.demand)||r.demand<0)return{state:s,outcome:"denied"};
 const allocated=Math.min(r.units*4,r.demand),receipt={signature,debit:r.units,allocated,unused:r.units*4-allocated,revision:s.revision+1};
 if(r.interrupt&&mutant!=="partial")return{state:s,outcome:"interrupted"};
 return{state:{fuel:s.fuel-(mutant==="free"?0:r.units),allocated:s.allocated+allocated,unused:s.unused+receipt.unused,revision:s.revision+1,receipts:{...s.receipts,[r.id]:receipt},journal:[...s.journal,receipt]},outcome:"accepted",receipt};
}
function runFixtures(){
 const results=[];const check=(id,actual,expected)=>results.push({id,actual,expected,pass:JSON.stringify(actual)===JSON.stringify(expected)});
 const a={health:20,condition:20,revision:0,receipts:{},journal:[]},r={id:"a",authorized:true,inRange:true,legalTarget:true,cooldownReady:true,chargeReady:true,revision:0,delay:1,delta:3};
 const first=admission(a,r);check("R138_admit",[first.outcome,first.state.health,first.state.condition,first.state.revision,first.state.journal.length],["accepted",17,17,1,1]);
 const replay=admission(first.state,r);check("R138_replay",[replay.outcome,replay.state, replay.receipt],["replay",first.state,first.receipt]);
 const conflict=admission(first.state,{...r,delta:2});check("R138_id_conflict",[conflict.outcome,conflict.state],["id_conflict",first.state]);
 for(const [name,change] of Object.entries({authority:{authorized:false},range:{inRange:false},target:{legalTarget:false},cooldown:{cooldownReady:false},charge:{chargeReady:false},stale:{revision:1},late:{delay:4},negative:{delta:-1},overdraw:{delta:21}})){const out=admission(a,{...r,...change});check("R138_"+name,[out.outcome,out.state],["denied",a]);}
 const s={fuel:10,allocated:0,unused:0,revision:0,receipts:{},journal:[]},q={id:"f",revision:0,units:3,demand:9,interrupt:false};
 const f=fuel(s,q);check("R075_admit",[f.outcome,f.state.fuel,f.state.allocated,f.state.unused,f.state.revision,f.state.journal.length],["accepted",7,9,3,1,1]);
 check("R075_conserve",4*(10-f.state.fuel),f.state.allocated+f.state.unused);
 const re=fuel(f.state,q);check("R075_replay",[re.outcome,re.state,re.receipt],["replay",f.state,f.receipt]);
 const con=fuel(f.state,{...q,units:2});check("R075_id_conflict",[con.outcome,con.state],["id_conflict",f.state]);
 for(const [name,change] of Object.entries({negative:{units:-1},zero:{units:0},overdraw:{units:11},stale:{revision:1},negativeDemand:{demand:-1},fractional:{units:1.5}})){const out=fuel(s,{...q,...change});check("R075_"+name,[out.outcome,out.state],["denied",s]);}
 const interrupted=fuel(s,{...q,interrupt:true});check("R075_interrupt",[interrupted.outcome,interrupted.state],["interrupted",s]);const retry=fuel(interrupted.state,q);check("R075_retry",[retry.outcome,retry.state],["accepted",f.state]);
 const negatives=[{id:"R138_forged_authority",detected:admission(a,{...r,authorized:false},"authority").outcome!=="denied"},{id:"R138_partial_atomic_update",detected:admission(a,r,"partial").state.condition!==17},{id:"R138_replay_bypass",detected:admission(first.state,{...r,revision:1},"replay").state.journal.length!==1},{id:"R075_free_energy",detected:4*(10-fuel(s,q,"free").state.fuel)!==12},{id:"R075_interrupted_commit",detected:JSON.stringify(fuel(s,{...q,interrupt:true},"partial").state)!==JSON.stringify(s)},{id:"R075_duplicate_debit",detected:fuel(f.state,{...q,revision:1},"replay").state.fuel!==7}];
 return {results,negative_controls:negatives,passed:results.filter(x=>x.pass).length,all_pass:results.every(x=>x.pass)&&negatives.every(x=>x.detected)};
}
const report=runFixtures();const repeat_identical=JSON.stringify(report)===JSON.stringify(runFixtures());console.log(JSON.stringify({...report,repeat_identical,freeze_authorized:false},null,2));if(!report.all_pass||!repeat_identical)process.exitCode=1;
