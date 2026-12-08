// Planning-only abstract rail screen; no real-world train engineering or runtime proof.
import fs from 'node:fs';
function run(){
 const A=(v,m)=>{if(!v)throw Error(m)};
 // Abstract game units only. Integer millimetres and millimetres/second, exact comparator.
 const safe=(v,d)=>3*v*1000+v*v<=6*d*1000;
 const cap=(d)=>{let l=0,h=25000;while(l<h){const m=Math.ceil((l+h)/2);if(safe(m,d))l=m;else h=m-1}return l};
 const rows=[];for(let n=0;n<=4;n++)for(const offset of [0,1000,8000,16000,23000,31000]){const d=Math.max(0,n*32000-offset);for(const requested of [0,1000,5000,10000,15000,20000,25000]){const v=Math.min(requested,cap(d));A(safe(v,d),"unsafe cap");A(cap(d)===25000||!safe(cap(d)+1,d),"not maximal");rows.push({reserved_blocks:n,front_offset_mm:offset,clear_distance_mm:d,requested_mmps:requested,admitted_mmps:v,uncapped_unsafe:!safe(requested,d)})}}
 const events=["reserveA","reserveB","enterA","tailA","releaseA","restart","retryB"];
 function* perm(xs,p=[]){if(!xs.length){yield p;return}for(let i=0;i<xs.length;i++)yield*perm(xs.filter((_,j)=>j!==i),[...p,xs[i]])}
 function simulate(order,mode){let s={reservation:null,occupied:null,entered:false,cleared:false,receipts:{}};const violations=[],trace=[];for(const ev of order){let result="noop";if(ev==="reserveA"||ev==="reserveB"||ev==="retryB"){const actor=ev==="reserveA"?"A":"B",key=actor;if(s.receipts[key])result="cached_"+s.receipts[key];else if(s.reservation===null||s.reservation===actor||mode==="overwrite_reservation"){s.reservation=actor;s.receipts[key]="accepted";result="accepted"}else{s.receipts[key]="denied";result="denied"}}
 else if(ev==="enterA"){if(s.reservation==="A"&&!s.entered){s.occupied="A";s.entered=true;result="entered"}}
 else if(ev==="tailA"){if(s.occupied==="A"){s.occupied=null;s.cleared=true;result="cleared"}}
 else if(ev==="releaseA"){if(s.reservation==="A"&&(s.occupied===null||mode==="release_occupied")){s.reservation=null;result="released"}}
 else if(ev==="restart"){s=JSON.parse(JSON.stringify(s));if(mode==="lose_reservation")s.reservation=null;result="reloaded"}
 if(s.occupied&&s.reservation!==s.occupied)violations.push("occupied_without_matching_reservation");trace.push({event:ev,result,reservation:s.reservation,occupied:s.occupied,entered:s.entered,cleared:s.cleared,receipts:{...s.receipts}})}
 return{violations:[...new Set(violations)],entered:s.entered,cleared:s.cleared,trace}}
 const orders=[...perm(events)],modes=["baseline","overwrite_reservation","release_occupied","lose_reservation"],summary={};for(const mode of modes){let invalid=0,entered=0,cleared=0,first=null;for(const order of orders){const r=simulate(order,mode);if(r.entered)entered++;if(r.cleared)cleared++;if(r.violations.length){invalid++;if(!first)first={order,trace:r.trace,violations:r.violations}}}summary[mode]={orders:orders.length,invalid_orders:invalid,orders_with_entry:entered,orders_with_tail_clear:cleared,first_witness:first}}
 A(summary.baseline.invalid_orders===0&&summary.baseline.orders_with_tail_clear>0,"baseline");A(modes.slice(1).every(m=>summary[m].invalid_orders>0),"negative controls");return{braking:{cases:rows.length,unsafe_if_uncapped:rows.filter(x=>x.uncapped_unsafe).length,admitted_unsafe:rows.filter(x=>!safe(x.admitted_mmps,x.clear_distance_mm)).length,rows,example_caps:[0,32000,64000,96000,128000].map(d=>({clear_distance_mm:d,max_speed_mmps:cap(d)}))},reservation:{events,summary}}
}
const expected=JSON.parse(fs.readFileSync(new URL('../m9-rail-safety-screen.v0.1.json',import.meta.url),'utf8'));const r=run();if(JSON.stringify(r)!==JSON.stringify(run()))throw Error('nondeterministic');for(const k of Object.keys(r))if(JSON.stringify(r[k])!==JSON.stringify(expected[k]))throw Error('mismatch '+k);console.log(JSON.stringify({braking:{cases:r.braking.cases,unsafe_if_uncapped:r.braking.unsafe_if_uncapped,admitted_unsafe:r.braking.admitted_unsafe},reservation:Object.fromEntries(Object.entries(r.reservation.summary).map(([k,v])=>[k,{orders:v.orders,invalid_orders:v.invalid_orders,orders_with_entry:v.orders_with_entry,orders_with_tail_clear:v.orders_with_tail_clear}]))},null,2));
