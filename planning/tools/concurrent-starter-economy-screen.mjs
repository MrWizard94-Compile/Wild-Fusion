// Candidate concurrent manufacturing economic screen; no production implementation.
import {readFileSync} from 'node:fs';
function runConcurrent(ind,world,fp,thr,stage,op){
 const I="resource.iron_ore",C="resource.copper_ore",F="resource.coal",IG="material.iron_ingot",CG="material.copper_ingot",W="component.wire",M="component.mechanical_parts",B="component.basic_circuit",S="resource.scrap";
 const items=new Map(ind.items.map(x=>[x.id,x])),dep=new Map(world.deposits.map(x=>[x.item,x])),recipes=new Map(ind.recipes.map(x=>[x.id,x])),P=fp.power,T=thr.targets_per_player_day;
 const ceil=Math.ceil,add=(a,k,n)=>{a[k]=(a[k]||0)+n;return a[k];},sum=x=>Object.values(x).reduce((a,b)=>a+b,0),assert=(x,m)=>{if(!x)throw Error(m)};
 const capital={};for(const s of stage.scenarios.find(x=>x.players===1).stages.slice(0,2))for(const [k,v] of Object.entries(s.raw_increment))add(capital,k,v);
 function sim(o,mutation="none"){
  const {distance,session,coal,warehouse,carry,mode,siteCapacity}=o;
  const initial={...capital,[I]:(capital[I]||0)+120*thr.days,[C]:(capital[C]||0)+32*thr.days,[F]:(capital[F]||0)+coal*thr.days,[S]:(capital[S]||0)+op.params.core_daily_scrap*thr.days};
  const sites={},stock={},gathered={},spent={},produced={},delivered={},trace=[];let fuel=0,fuelDebit=0,smeltDebit=0,activePowered=0,peak=0,total=0,capitalSeconds=0,clock=0,operatorSeconds=0,totalOperator=0,lastIronSite=null,relocations=0;
  const qty=k=>stock[k]||0,slots=()=>Object.entries(stock).reduce((a,[k,v])=>a+ceil(v/items.get(k).capacity),0);
  function put(k,n){assert(items.get(k)?.scope==="M6","early_scope:"+k);assert(add(stock,k,n)>=0,"negative:"+k);peak=Math.max(peak,slots());assert(slots()<=warehouse,"warehouse_capacity");}
  function pay(k,n){assert(qty(k)>=n,"unpaid:"+k);put(k,-n);add(spent,k,n);}
  for(const [k,v] of Object.entries(initial)){let remaining=v;sites[k]=[];const cap=dep.get(k).capacity[siteCapacity==="min"?0:1];while(remaining){const n=Math.min(remaining,cap);sites[k].push({remaining:n,metres:distance+16*Math.floor(sites[k].length/3)});remaining-=n;}}
  function collect(k,n,auto=false){let left=n;const d=dep.get(k),perTrip=items.get(k).capacity*carry;while(left>0){const site=sites[k]?.find(x=>x.remaining>0);assert(site,"source_exhausted:"+k);let q=Math.min(left,site.remaining,perTrip);assert(q>0,"zero_trip");const duration=auto?q*P.extractor_seconds_per_unit:ceil(q/d.yield_per_action)*d.action_seconds;const travel=ceil(2*site.metres/4)+ceil(2*q/4);if(auto&&lastIronSite!==null&&lastIronSite!==site){clock+=(o.relocation_seconds||0);operatorSeconds+=(o.relocation_seconds||0);relocations++;}if(auto)lastIronSite=site;clock+=duration+travel;operatorSeconds+=travel+(auto?0:duration);if(auto)burn(duration);site.remaining-=q;add(gathered,k,q);put(k,q);left-=q;}}
  function burn(s){const n=Math.max(0,ceil((s-fuel)/P.coal_seconds));if(n){if(mutation!=="free_power")pay(F,n);fuelDebit+=n;fuel+=n*P.coal_seconds;}fuel-=s;activePowered+=s;assert(fuel>=0&&fuel<P.coal_seconds,"fuel_remainder");}
  function schedule(counts){
   const queue=[["recipe.copper_ingot",counts.copper],["recipe.iron_ingot",counts.iron],["recipe.wire",counts.wire],["recipe.mechanical_parts",counts.parts],["recipe.basic_circuit",counts.circuit]].map(([id,left])=>({id,left}));
   const jobs=[],reserved={};const combinedSlots=(s=stock,r=reserved)=>[...items.keys()].reduce((a,k)=>a+ceil(((s[k]||0)+(r[k]||0))/items.get(k).capacity),0);
   const kw=()=>jobs.reduce((a,j)=>a+j.r.kw,0);
   let guard=0;
   while(queue.some(x=>x.left)||jobs.length){
    assert(++guard<100000,"scheduler_guard");
    for(const x of queue){if(!x.left)continue;const r=recipes.get(x.id);assert(r.scope==="M6","early_recipe");if(jobs.some(j=>j.r.station===r.station)||kw()+r.kw>P.generator_kw||Object.entries(r.inputs).some(([k,q])=>qty(k)<q))continue;
     const ns={...stock},nr={...reserved};for(const [k,q] of Object.entries(r.inputs))add(ns,k,-q);for(const [k,q] of Object.entries(r.outputs))add(nr,k,q);if(combinedSlots(ns,nr)>warehouse)continue;
     for(const [k,q] of Object.entries(r.inputs))pay(k,q);for(const [k,q] of Object.entries(r.outputs))add(reserved,k,q);if(r.station==="machine.smelter")smeltDebit+=r.inputs[F]||0;if(r.station==="machine.workbench")operatorSeconds+=r.seconds;
     x.left--;jobs.push({r,end:clock+r.seconds});peak=Math.max(peak,combinedSlots());
    }
    assert(jobs.length>0,"scheduler_deadlock");
    const next=Math.min(...jobs.map(j=>j.end)),dt=next-clock;assert(dt>0&&kw()<=P.generator_kw,"power_schedule");if(kw()>0)burn(dt);clock=next;
    for(let i=jobs.length-1;i>=0;i--){const j=jobs[i];if(j.end!==clock)continue;for(const [k,q] of Object.entries(j.r.outputs)){add(reserved,k,-q);put(k,q);add(produced,k,q);}jobs.splice(i,1);}
    assert(combinedSlots()<=warehouse,"reservation_capacity");peak=Math.max(peak,combinedSlots());
   }
   assert(Object.values(reserved).every(x=>x===0),"reservation_leak");
  }
  function audit(){for(const k of items.keys()){assert((initial[k]||0)-(sites[k]||[]).reduce((a,x)=>a+x.remaining,0)===(gathered[k]||0),"source_balance:"+k);assert((gathered[k]||0)+(produced[k]||0)-(spent[k]||0)-(delivered[k]||0)===qty(k),"inventory_balance:"+k);}assert(fuelDebit*P.coal_seconds===activePowered+fuel,"fuel_balance");assert((spent[F]||0)===(capital[F]||0)+fuelDebit+smeltDebit,"coal_balance");}
  try{
   // Capital collection/debit is a proxy, not an actual construction or day-zero commissioning schedule.
   for(const [k,q] of Object.entries(capital)){collect(k,q);pay(k,q);}capitalSeconds=clock;audit();
   for(let day=1;day<=thr.days;day++){
    clock=0;operatorSeconds=0;const oldFuel=fuelDebit,oldSmelt=smeltDebit;
    const ironN=ceil(Math.max(0,T[IG]+2*T[M]+T[B]-qty(IG))/4),wireN=ceil(Math.max(0,2*T[B]-qty(W))/2),copperN=ceil(Math.max(0,wireN-qty(CG))/4);
    const powered=(mode==="automated"?ironN*4*P.extractor_seconds_per_unit:0)+T[M]*6+T[B]*8;
    const requiredCoal=ironN+copperN+Math.max(0,ceil((powered-fuel)/P.coal_seconds));
    // Batch raw deliveries by resource and site. Same serial operator and same clock for hauling, labor and processing.
    for(const [k,n] of [[F,requiredCoal],[C,copperN*4],[S,op.params.core_daily_scrap]])if(qty(k)<n)collect(k,n-qty(k));
    if(qty(I)<ironN*4)collect(I,ironN*4-qty(I),mode==="automated");
    schedule({iron:ironN,copper:copperN,wire:wireN,parts:T[M],circuit:T[B]});pay(S,op.params.core_daily_scrap);
    if(mutation==="early_fluid")put("resource.water",1);
    if(clock>session)return {...o,pass:false,completed:trace.length,first_failure:"session_elapsed",attempted_day:day,attempted_seconds:clock,peak_slots:peak,total_accepted_seconds:total,capital_collection_seconds:capitalSeconds,trace};
    for(const k of [M,B,IG]){assert(qty(k)>=T[k],"missing_output:"+k);put(k,-T[k]);add(delivered,k,T[k]);}
    if(mutation==="duplicate_output")add(delivered,M,1);
    audit();total+=clock;totalOperator+=operatorSeconds;trace.push({day,seconds:clock,operator_active_seconds:operatorSeconds,generator_coal:fuelDebit-oldFuel,smelter_coal:smeltDebit-oldSmelt,peak_slots:peak,delivered:{[M]:T[M],[B]:T[B],[IG]:T[IG]}});
   }
   return {...o,pass:true,completed:trace.length,first_failure:null,peak_slots:peak,total_accepted_seconds:total,total_operator_active_seconds:totalOperator,extractor_relocations:relocations,capital_collection_seconds:capitalSeconds,trace,ledger:{initial,gathered,spent,produced,delivered,closing_stock:stock,fuelDebit,smeltDebit,activePowered,fuel_remainder:fuel,remaining:Object.fromEntries(Object.entries(sites).map(([k,a])=>[k,a.reduce((s,x)=>s+x.remaining,0)]))}};
  }catch(e){return {...o,pass:false,completed:trace.length,first_failure:e.message,attempted_day:trace.length+1,attempted_seconds:clock,peak_slots:peak,total_accepted_seconds:total,capital_collection_seconds:capitalSeconds,trace};}
 }
 const rows=[];for(const distance of [16,64,128])for(const session of thr.session_seconds)for(const coal of thr.coal_per_player_day)for(const warehouse of [12,24])for(const carry of [1,2])for(const mode of ["manual","automated"])for(const siteCapacity of ["min","max"])for(const relocation_seconds of (mode==="automated"?[0,60,180]:[0]))rows.push(sim({distance,session,coal,warehouse,carry,mode,siteCapacity,relocation_seconds}));
 const control={distance:16,session:3600,coal:60,warehouse:24,carry:2,mode:"automated",siteCapacity:"max"};
 const good=sim(control),negatives=[["no_fuel",sim({...control,coal:0}),"source_exhausted:resource.coal"],["tiny_warehouse",sim({...control,warehouse:1}),"warehouse_capacity"],["free_power",sim(control,"free_power"),"coal_balance"],["early_fluid",sim(control,"early_fluid"),"early_scope:resource.water"],["duplicate_output",sim(control,"duplicate_output"),"inventory_balance:component.mechanical_parts"]].map(([id,row,expect])=>({id,observed:row.first_failure,expected:expect,detected:!row.pass&&row.first_failure===expect}));
 return {summary:{cases:rows.length,passes:rows.filter(x=>x.pass).length,passes_by_mode:Object.fromEntries(["manual","automated"].map(m=>[m,rows.filter(x=>x.mode===m&&x.pass).length])),failures:Object.fromEntries([...new Set(rows.filter(x=>!x.pass).map(x=>x.first_failure))].map(k=>[k,rows.filter(x=>x.first_failure===k).length])),positive_control:good.pass,negative_controls_detected:negatives.filter(x=>x.detected).length,negative_controls:negatives.length},positive_control:good,negatives,rows};
}
const args=["planning/industrial-catalog.v0.1.json","planning/world-catalog.v0.1.json","planning/first-playable-balance.v0.1.json","planning/starter-throughput-fixture.v0.2.json","planning/staged-demand-fixture.v0.1.json","planning/operating-cost-fixture.v0.1.json"].map(p=>JSON.parse(readFileSync(p,'utf8'))),r=runConcurrent(...args),e=JSON.parse(readFileSync('planning/concurrent-starter-economy-screen.v0.1.json','utf8'));if(JSON.stringify(r)!==JSON.stringify(e.result)){console.error('replay mismatch');process.exitCode=1}else console.log(JSON.stringify({summary:r.summary,repeat_identical:JSON.stringify(r)===JSON.stringify(runConcurrent(...args)),freeze_authorized:false},null,2));
