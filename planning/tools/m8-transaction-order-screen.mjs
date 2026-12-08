// Synthetic transaction ordering screen, not runtime evidence.
import fs from 'node:fs';
function run(){
 const events=["confirmA","confirmB","edit","revoke","death","settle","retry"];
 function* perm(xs,p=[]){if(!xs.length){yield p;return}for(let i=0;i<xs.length;i++)yield*perm(xs.filter((_,j)=>j!==i),[...p,xs[i]])}
 function simulate(order,mutant="none"){
 const s={revision:1,aConfirm:null,bConfirm:null,allowed:true,alive:true,lifeEpoch:1,inventory:{A:["ore"],B:["gear"],recovery:[]},receipt:null,commits:0};const violations=[],trace=[];
 for(const ev of order){const pre=JSON.parse(JSON.stringify(s));let result="noop";
 if(ev==="confirmA"||ev==="confirmB"){if(s.allowed&&s.alive){s[ev==="confirmA"?"aConfirm":"bConfirm"]=s.revision;result="confirmed"}}
 else if(ev==="edit"){if(s.allowed&&s.alive&&s.commits===0){s.revision++;if(mutant!=="stale_confirmation"){s.aConfirm=null;s.bConfirm=null}result="edited"}}
 else if(ev==="revoke"){s.allowed=false;result="revoked"}
 else if(ev==="death"){s.alive=false;s.lifeEpoch++;s.inventory.recovery.push(...s.inventory.A.splice(0));result="death"}
 else {if(s.receipt!==null&&mutant!=="duplicate_retry")result="cached_"+s.receipt;else{const valid=(s.allowed||mutant==="stale_authority")&&(s.alive||mutant==="dead_actor")&&(mutant==="stale_confirmation"?s.aConfirm!==null&&s.bConfirm!==null:s.aConfirm===s.revision&&s.bConfirm===s.revision);
 const stock=s.inventory.A.includes("ore")&&s.inventory.B.includes("gear");if(valid&&(stock||mutant==="duplicate_retry"&&s.commits>0)){if(stock){s.inventory.A.splice(s.inventory.A.indexOf("ore"),1);s.inventory.B.splice(s.inventory.B.indexOf("gear"),1);s.inventory.A.push("gear");s.inventory.B.push("ore")}else if(mutant==="duplicate_retry"){s.inventory.A.push("gear");s.inventory.B.push("ore")}s.commits++;s.receipt="committed";result="committed"}else{s.receipt="denied";result="denied"}}}
 const all=Object.values(s.inventory).flat().sort();if(JSON.stringify(all)!=='["gear","ore"]')violations.push("conservation");if(s.commits>1)violations.push("duplicate_commit");if(result==="committed"){if(!pre.allowed)violations.push("revoked_commit");if(!pre.alive)violations.push("dead_commit");if(pre.aConfirm!==pre.revision||pre.bConfirm!==pre.revision)violations.push("stale_confirmation");if(!pre.inventory.A.includes("ore")||!pre.inventory.B.includes("gear"))violations.push("invalid_source");}
 if(ev==="death"&&(s.inventory.A.length||s.lifeEpoch!==pre.lifeEpoch+1))violations.push("invalid_death_partition");trace.push({event:ev,result,revision:s.revision,allowed:s.allowed,alive:s.alive,commits:s.commits,inventory:JSON.parse(JSON.stringify(s.inventory))});
 }return{violations:[...new Set(violations)],commits:s.commits,receipt:s.receipt,trace}}
 const scenarios=[...perm(events)];const modes=["none","stale_confirmation","stale_authority","duplicate_retry"];const summary={};for(const mode of modes){let invalid=0,committed=0;const counts={},witnesses={};for(const order of scenarios){const r=simulate(order,mode);if(r.commits)committed++;if(r.violations.length)invalid++;for(const v of r.violations){counts[v]=(counts[v]||0)+1;if(!witnesses[v])witnesses[v]={order,trace:r.trace}}}summary[mode]={orders:scenarios.length,invalid_orders:invalid,orders_with_commit:committed,violation_counts:counts,first_witnesses:witnesses}}
 if(summary.none.invalid_orders!==0||modes.slice(1).some(m=>summary[m].invalid_orders===0)||summary.none.orders_with_commit===0)throw Error("negative control or reachability failed");return{events,summary}
}
const expected=JSON.parse(fs.readFileSync(new URL('../m8-transaction-order-screen.v0.1.json',import.meta.url),'utf8'));const r=run();if(JSON.stringify(r)!==JSON.stringify(run()))throw Error('nondeterministic');for(const k of Object.keys(r))if(JSON.stringify(r[k])!==JSON.stringify(expected[k]))throw Error('mismatch '+k);console.log(JSON.stringify(Object.fromEntries(Object.entries(r.summary).map(([k,v])=>[k,{orders:v.orders,invalid_orders:v.invalid_orders,orders_with_commit:v.orders_with_commit,violation_counts:v.violation_counts}])),null,2));
