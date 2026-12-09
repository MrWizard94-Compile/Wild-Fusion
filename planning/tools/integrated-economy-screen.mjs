// Wild Fusion bounded economic feasibility screen, not game implementation.
import {readFileSync} from 'node:fs';
function analyze(ind,world,fp,thr,stage,layouts,ic,scope,op){
 const I="resource.iron_ore",C="resource.copper_ore",F="resource.coal",IG="material.iron_ingot",CG="material.copper_ingot",W="component.wire",M="component.mechanical_parts",B="component.basic_circuit",S="resource.scrap";
 const items=new Map(ind.items.map(x=>[x.id,x])),deps=new Map(world.deposits.map(x=>[x.item,x])),recipes=new Map(ind.recipes.map(x=>[x.id,x])),power=fp.power;
 const sum=o=>Object.values(o).reduce((a,b)=>a+b,0),ceil=Math.ceil,add=(a,b,n=1)=>{for(const [k,v] of Object.entries(b))a[k]=(a[k]||0)+v*n;return a;};
 const lookup=id=>recipes.get(id),targets=thr.targets_per_player_day;
 // Proof for recipe-only inventory cycles: every recipe strictly decreases a positive integer potential.
 function potential(rs){
  const ids=[...items.keys()].sort(),edges=new Map(ids.map(k=>[k,new Set()])),errors=[];
  for(const r of rs){for(const [k,q] of [...Object.entries(r.inputs),...Object.entries(r.outputs)])if(!items.has(k)||!Number.isSafeInteger(q)||q<=0)errors.push("invalid_quantity_or_id:"+r.id+":"+k);if(!Object.keys(r.inputs).length||!Object.keys(r.outputs).length)errors.push("empty_recipe:"+r.id);for(const i of Object.keys(r.inputs))for(const o of Object.keys(r.outputs)){if(edges.has(i)&&edges.has(o))edges.get(i).add(o);}}
  if(errors.length)return {errors};const indeg=new Map(ids.map(k=>[k,0]));for(const vs of edges.values())for(const v of vs)indeg.set(v,indeg.get(v)+1);
  const order=[],ready=ids.filter(k=>!indeg.get(k));while(ready.length){const k=ready.shift();order.push(k);for(const v of edges.get(k)){indeg.set(v,indeg.get(v)-1);if(indeg.get(v)===0){ready.push(v);ready.sort();}}}
  if(order.length!==ids.length)return {errors:["recipe_dependency_cycle"],remaining:ids.filter(k=>!order.includes(k))};
  const w=new Map(ids.map(k=>[k,1n]));for(const k of [...order].reverse())for(const r of rs.filter(r=>Object.hasOwn(r.inputs,k))){const val=Object.entries(r.outputs).reduce((a,[o,q])=>a+BigInt(q)*w.get(o),0n)+1n;if(val>w.get(k))w.set(k,val);}
  const delta=rs.map(r=>({id:r.id,decrease:(Object.entries(r.inputs).reduce((a,[k,q])=>a+BigInt(q)*w.get(k),0n)-Object.entries(r.outputs).reduce((a,[k,q])=>a+BigInt(q)*w.get(k),0n)).toString()}));if(delta.some(x=>BigInt(x.decrease)<=0n))errors.push("nondecreasing_recipe");
  return {errors,order,weights:Object.fromEntries([...w].map(([k,v])=>[k,v.toString()])),decreases:delta,recipe_count:rs.length};
 }
 const cycle=potential(ind.recipes),cycleNegative=potential([...ind.recipes,{id:"fixture.reverse_iron",inputs:{[IG]:4},outputs:{[I]:4}}]).errors.includes("recipe_dependency_cycle");
 const scopeIds=scope.definitions.filter(x=>x.scope==="M6"&&x.kind==="item").map(x=>x.id).sort(),expectedIds=ind.items.filter(x=>x.scope==="M6").map(x=>x.id).sort(),m6rs=ind.recipes.filter(x=>x.scope==="M6"),m6Guard=JSON.stringify(scopeIds)===JSON.stringify(expectedIds)&&fp.recipes.length===m6rs.length&&fp.recipes.every(x=>{const r=lookup(x.id);return r?.scope==="M6"&&JSON.stringify(r.inputs)===JSON.stringify(x.inputs)&&JSON.stringify(r.outputs)===JSON.stringify(x.outputs)&&r.seconds===x.seconds&&r.kw===x.kw;})&&m6rs.every(r=>[...Object.keys(r.inputs),...Object.keys(r.outputs)].every(k=>scopeIds.includes(k)));
 // Post-capital workload replaces the old input-only 120 iron/40 coal stress; use exact pooled recipe batch counts.
 function requirements(p,days){
  const t=Object.fromEntries(Object.entries(targets).map(([k,v])=>[k,v*p*days]));const parts=t[M],circuits=t[B],iron=ceil((t[IG]+2*parts+circuits)/4),wire=circuits,copper=ceil(wire/4);
  const batches={"recipe.iron_ingot":iron,"recipe.copper_ingot":copper,"recipe.wire":wire,"recipe.mechanical_parts":parts,"recipe.basic_circuit":circuits};const machine={extractor:iron*4*power.extractor_seconds_per_unit,smelter:(iron+copper)*20,assembler:parts*6+circuits*8,workbench:wire*3};
  const energy=machine.extractor*power.extractor_kw+machine.assembler*power.assembler_kw;
  return {targets:t,batches,machine,raw:{[I]:iron*4,[C]:copper*4,[F]:iron+copper+ceil(energy/(power.generator_kw*power.coal_seconds))},generator_coal_lower:ceil(energy/(power.generator_kw*power.coal_seconds)),generator_coal_serial:ceil((machine.extractor+machine.assembler)/power.coal_seconds),smelter_coal:iron+copper,energy_kw_s:energy};
 }
 const bounds=[];for(const p of thr.cohorts)for(const session of thr.session_seconds)for(const coal of thr.coal_per_player_day)for(const l of thr.layouts){const r=requirements(p,thr.days);const time=l.parallel?Math.max(ceil(r.machine.extractor/l.extractors),ceil(r.machine.smelter/l.smelters),ceil(r.machine.assembler/l.assemblers),ceil(r.machine.workbench/l.workbenches),ceil(r.energy_kw_s/power.generator_kw)):sum(r.machine);const fuel=l.parallel?r.raw[F]:r.smelter_coal+r.generator_coal_serial;bounds.push({players:p,session,coal,layout:l.id,minimum_coal:fuel,available_coal:coal*p*thr.days,minimum_machine_elapsed_seconds:time,available_elapsed_seconds:session*thr.days,excluded:fuel>coal*p*thr.days||time>session*thr.days});}
 // Concrete finite campaign: fixed serial strategy, one operator, no advanced transport before M7.
 // Capital is paid with the historical S0+S1 raw ledger (not a constructed-machine proof).
 // Raw supply is a bounded campaign pool, partitioned into sites; one nearest site denied.
 function campaign(distance,session,coalDaily,warehouse,carrySlots,mutation="none"){
  const p=1,days=thr.days,capital={};const sourceStage=stage.scenarios.find(x=>x.players===1).stages;for(const s of sourceStage.slice(0,2))add(capital,s.raw_increment);
  const stock={},initial={},pools={},taken={},used={},made={},delivered={},failures=[],traces=[];let fuelSeconds=0,fuelBurn=0,smeltCoal=0,peakSlots=0,elapsedTotal=0,completedDays=0;
  const caps={...capital,[I]:(capital[I]||0)+120*days,[C]:(capital[C]||0)+32*days,[F]:(capital[F]||0)+coalDaily*days,[S]:(capital[S]||0)+op.params.core_daily_scrap*days};
  // Finite sources from candidate budgets, split across bounded catalog-minimum sites; blocked source excluded, not replaced by free replenishment.
  for(const [k,q] of Object.entries(caps)){const unit=deps.get(k).capacity[0],sites=[];let left=q;while(left>0){const n=Math.min(left,unit);sites.push({remaining:n,distance:distance+Math.floor(sites.length/3)*16});left-=n;}pools[k]=sites;initial[k]=q;}
  const slots=(s=stock)=>Object.entries(s).reduce((a,[k,v])=>a+ceil(v/items.get(k).capacity),0);
  const assert=(ok,m)=>{if(!ok)throw Error(m);};
  const get=k=>stock[k]||0;
  function put(k,q){stock[k]=get(k)+q;assert(get(k)>=0,"negative stock:"+k);if(mutation!=="ignore_warehouse")assert(slots()<=warehouse,"warehouse_overflow");peakSlots=Math.max(peakSlots,slots());}
  function debit(k,q){assert(get(k)>=q,"negative debit:"+k);put(k,-q);used[k]=(used[k]||0)+q;}
  let clock=0;
  function take(k,n,automatic=false){
   if(n<=0)return;const d=deps.get(k),max=items.get(k).capacity*carrySlots;let todo=n;
   while(todo>0){
    const site=(pools[k]||[]).find(x=>x.remaining>0);if(!site)throw Error("source_exhausted:"+k);
    const q=Math.min(todo,site.remaining,max);assert(q>0,"invalid haul");const gathering=automatic?q*power.extractor_seconds_per_unit:ceil(q/d.yield_per_action)*d.action_seconds;
    // Manual handling/travel charged to the same serial clock. Automated iron is extracted at the site, not teleported.
    if(automatic){burn(gathering);clock+=gathering;}else clock+=gathering;
    clock+=ceil(2*site.distance/4)+ceil(2*q/4);site.remaining-=q;taken[k]=(taken[k]||0)+q;put(k,q);todo-=q;
   }
  }
  function ensure(k,n,auto=false){if(get(k)<n)take(k,n-get(k),auto);}
  function burn(seconds){const needed=Math.max(0,ceil((seconds-fuelSeconds)/power.coal_seconds));if(needed){ensure(F,needed);debit(F,needed);fuelBurn+=needed;fuelSeconds+=needed*power.coal_seconds;}fuelSeconds-=seconds;assert(fuelSeconds>=0,"fuel balance");}
  function runRecipe(id){const r=lookup(id);assert(r.scope==="M6","early_recipe");for(const [k,q] of Object.entries(r.inputs))assert(get(k)>=q,"missing input:"+id);if(r.kw){assert(r.kw<=power.generator_kw,"power cap");burn(r.seconds);}for(const [k,q] of Object.entries(r.inputs))debit(k,q);if(r.station==="machine.smelter")smeltCoal+=r.inputs[F]||0;clock+=r.seconds;for(const [k,q] of Object.entries(r.outputs)){put(k,q);made[k]=(made[k]||0)+q;}}
  function make(k,n){
   while(get(k)<n){
    const rid={[IG]:"recipe.iron_ingot",[CG]:"recipe.copper_ingot",[W]:"recipe.wire",[M]:"recipe.mechanical_parts",[B]:"recipe.basic_circuit"}[k];if(!rid)throw Error("no recipe:"+k);
    const r=lookup(rid);for(const [id,q] of Object.entries(r.inputs)){if(id.startsWith("resource."))ensure(id,q,id===I);else make(id,q);}runRecipe(rid);
   }
  }
  function check(){
   for(const k of items.keys()){assert((initial[k]||0)-(pools[k]||[]).reduce((a,x)=>a+x.remaining,0)===(taken[k]||0),"source conservation:"+k);assert((taken[k]||0)+(made[k]||0)-(used[k]||0)-(delivered[k]||0)===get(k),"stock conservation:"+k);}
   assert(fuelBurn*power.coal_seconds>=fuelSeconds,"fuel identity");assert((used[F]||0)===(capital[F]||0)+fuelBurn+smeltCoal,"coal conservation");
  }
  try{
   // Charge capital atomically as a raw-bill proxy, with acquisition and historical non-travel serial work not falsely claimed as a build simulation.
   // Source extraction for capital uses manual actions only; remove each raw input immediately to keep typed stock finite.
   for(const [k,q] of Object.entries(capital)){take(k,q);debit(k,q);}
   const capitalLog={raw_bill:{...capital},collection_elapsed_seconds:clock,historical_serial_work_seconds:sourceStage.slice(0,2).reduce((a,x)=>a+x.serial_work_seconds,0),status:"paid_raw_proxy_not_commissioning_evidence"};
   check();clock=0;
   for(let day=1;day<=days;day++){
    clock=0;const before={...delivered},beforeFuel=fuelBurn,beforeSmelt=smeltCoal;
    // Each required product leaves through a typed consumption/delivery boundary; no output counted twice.
    for(const k of [M,B,IG]){const n=targets[k];make(k,n);put(k,-n);delivered[k]=(delivered[k]||0)+n;}
    ensure(S,op.params.core_daily_scrap);debit(S,op.params.core_daily_scrap);
    check();if(clock>session)failures.push({day,reason:"session_elapsed",seconds:clock});else completedDays++;
    elapsedTotal+=clock;traces.push({day,elapsed_seconds:clock,on_time:clock<=session,delivered:Object.fromEntries([M,B,IG].map(k=>[k,delivered[k]-(before[k]||0)])),generator_coal:fuelBurn-beforeFuel,smelter_coal:smeltCoal-beforeSmelt,slots:slots()});
    if(clock>session)break; // reject witness; no claiming outputs were delivered on time after deadline.
   }
   return {distance,session,coalDaily,warehouse,carrySlots,capital:capitalLog,completedDays,pass:completedDays===days&&failures.length===0,first_failure:failures[0]??null,elapsedTotal,peakSlots,initial,taken,used,made,delivered,remaining:Object.fromEntries(Object.entries(pools).map(([k,v])=>[k,v.reduce((a,x)=>a+x.remaining,0)])),closing_stock:stock,trace:traces,fuelBurn,smeltCoal,fuelSeconds};
  }catch(e){return {distance,session,coalDaily,warehouse,carrySlots,completedDays,pass:false,first_failure:{day:traces.length+1,reason:e.message},elapsedTotal,peakSlots,trace:traces};}
 }
 const campaigns=[];for(const d of [16,64,128])for(const s of thr.session_seconds)for(const c of thr.coal_per_player_day)for(const w of [12,24])for(const h of [1,2])campaigns.push(campaign(d,s,c,w,h));
 // Full staged regional demand: retain S0-S6, replace S7 iron and coal chain, retain S7 scrap/biomass and residual rail allowance; replace truck travel fuel with actual lower-bound route fuel.
 const regional=[];const truck=ind.vehicles.find(x=>x.id==="vehicle.freight_truck"),truckFuel=ic.vehicle_fuel.freight_truck;
 for(const l of layouts.filter(x=>x.policy==="resilient"))for(const hub of ["da","db"])for(const reserve of ["catalog_min","catalog_max"]) {
  const p=l.players,st=stage.scenarios.find(x=>x.players===p),raw={};for(const s of st.stages.slice(0,7))add(raw,s.raw_increment);
  const prev=st.stages[7].raw_increment,r=requirements(p,thr.days),maintenance={...prev};delete maintenance[I];maintenance[F]-=op.params.core_daily_chain_coal*p*thr.days+op.params.daily_truck_roundtrip_m/1000*truckFuel.units_per_km*thr.days;
  add(raw,maintenance);add(raw,r.raw);
  const siteRows={},shortfalls=[];let truckFuelMilli=0,truckSeconds=0;
  // Optimistic: all delivered solid raw can use truck at any point; this is a lower-bound diagnostic, not stage access proof.
  for(const [k,n] of Object.entries(raw)){
   const dep=deps.get(k),sources=(l.placed[k]||[]).filter(x=>Number.isFinite(x[hub])).sort((a,b)=>a[hub]-b[hub]||a.i-b.i).slice(1); // nearest site outage
   const cap=dep.capacity[reserve==="catalog_min"?0:1],renew=stage.resources.find(x=>x.id===k)?.regrowth||0;
   const supply=sources.length*(cap+renew*stage.days),reachable=sources.filter(x=>2*x[hub]*truckFuel.units_per_km*1.2<=truckFuel.capacity*1000);
   const capTrip=truck.cargo_slots*items.get(k).capacity;
   let q=n,fuel=0,travel=0;
   if(dep.unit==="item"&&reachable.length){for(const s of reachable){let amount=Math.min(q,cap+renew*stage.days);if(amount<=0)break;const trips=ceil(amount/capTrip);fuel+=trips*2*s[hub]*truckFuel.units_per_km;travel+=trips*ceil(2*s[hub]/(truck.max_speed_mps*0.5))+ceil(2*amount/4);q-=amount;}}
   truckFuelMilli+=fuel;truckSeconds+=travel;
   const reason=supply<n?"finite_source_shortfall":dep.unit==="L"&&n>0?"typed_fluid_route_unproven":q>0?"direct_truck_range_or_supply":"none";
   if(reason!=="none")shortfalls.push({resource:k,reason,required:n,supply,undelivered_solid:dep.unit==="item"?q:null});
   siteRows[k]={required:n,sites_after_outage:sources.length,available_upper:supply,truck_reachable_sites:reachable.length,distinct_biomes_after_outage:[...new Set(sources.map(s=>s.biome))].sort(),lower_transport_fuel_milli:fuel};
  }
  // Transport fuel must also be sourced; add its known lower bound (not recursively paid transport).
  const coalWithFreight=(raw[F]||0)+ceil(truckFuelMilli/1000);if((siteRows[F]?.available_upper||0)<coalWithFreight)shortfalls.push({resource:F,reason:"joint_coal_plus_transport_shortfall",required:coalWithFreight,supply:siteRows[F]?.available_upper||0});
  regional.push({seed:l.seed,extent:l.extent,mask:l.mask,players:p,sulfur_alternative:l.alt,hub,reserve,raw_required:raw,coal_with_known_transport:coalWithFreight,truck_fuel_milli:truckFuelMilli,truck_work_seconds:truckSeconds,siteRows,shortfalls,screen_pass:shortfalls.length===0,limitations:"Optimistic full-horizon capacity and direct solid transport, not commissioned staged schedule, no fluid policy, actual terrain, repair cycle, storage, or recursive haul fuel."});
 }
 const stats={bounds:bounds.length,bounds_excluded:bounds.filter(x=>x.excluded).length,campaigns:campaigns.length,campaign_passes:campaigns.filter(x=>x.pass).length,campaign_failure_reasons:Object.fromEntries([...new Set(campaigns.filter(x=>!x.pass).map(x=>x.first_failure.reason.split(":")[0]))].map(k=>[k,campaigns.filter(x=>!x.pass&&x.first_failure.reason.startsWith(k)).length])),regional:regional.length,regional_passes:regional.filter(x=>x.screen_pass).length,regional_source_failures:regional.filter(x=>x.shortfalls.some(y=>y.reason==="finite_source_shortfall")).length,regional_joint_coal_failures:regional.filter(x=>x.shortfalls.some(y=>y.reason==="joint_coal_plus_transport_shortfall")).length,regional_fluid_gaps:regional.filter(x=>x.shortfalls.some(y=>y.reason==="typed_fluid_route_unproven")).length,regional_sulfur_alt_cross_biome:regional.filter(x=>x.sulfur_alternative&&x.siteRows["resource.sulfur"]?.distinct_biomes_after_outage.length>=2).length,recipe_count:cycle.recipe_count,recipe_potential_pass:cycle.errors.length===0,m6_scope_guard:m6Guard,cycle_negative:cycleNegative};
 return {stats,recipe_potential:cycle,bounds,campaigns,regional};
}
const paths=["planning/industrial-catalog.v0.1.json","planning/world-catalog.v0.1.json","planning/first-playable-balance.v0.1.json","planning/starter-throughput-fixture.v0.2.json","planning/staged-demand-fixture.v0.1.json","planning/staged-geography-results/sample-layouts.json","planning/integration-contracts.v0.1.json","planning/release-scope.v0.2.json","planning/operating-cost-fixture.v0.1.json"];
const args=paths.map(p=>JSON.parse(readFileSync(p,'utf8')));
const result=analyze(...args),expected=JSON.parse(readFileSync('planning/integrated-economy-screen.v0.1.json','utf8'));
if(JSON.stringify(result)!==JSON.stringify(expected.result)){console.error('replay mismatch');process.exitCode=1}else console.log(JSON.stringify({stats:result.stats,repeat_identical:JSON.stringify(result)===JSON.stringify(analyze(...args)),freeze_authorized:false},null,2));
