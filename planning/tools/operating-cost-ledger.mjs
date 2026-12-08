// Planning cost accounting, not game simulation.
import fs from 'node:fs';
const read=p=>JSON.parse(fs.readFileSync(new URL(p,import.meta.url),'utf8'));
function runLedger(ind,world,fixture,equipment){
 const stock={},raw={},built={},unlocks=new Set(["technology.starter"]),batches={},events=[],stages=[],active=new Set();let gatherSeconds=0,processSeconds=0,researchSeconds=0,energy=0,poweredSeconds=0,coal=0,remaining=0,vehicleCoal=0;
 const items=new Set(ind.items.map(x=>x.id)),deps=new Map(world.deposits.map(x=>[x.item,x])),defs=new Map([...ind.machines,...ind.structures,...ind.vehicles].map(x=>[x.id,x])),techs=new Map(ind.technology.map(x=>[x.id,x])),projects=new Map(fixture.projects.map(x=>[x.id,x]));const count=id=>stock[id]||0; const eqMap=new Map(equipment.map(e=>[e.id,e]));
 function add(id,n){if(!items.has(id)||!Number.isSafeInteger(n)||count(id)+n<0)throw Error("invalid balance "+id+" "+n);stock[id]=count(id)+n}
 function guard(k,fn){if(active.has(k))throw Error("dependency cycle "+k);active.add(k);try{return fn()}finally{active.delete(k)}}
 function gather(id,n,automatic=false){const d=deps.get(id);if(!d)throw Error("missing source "+id);let q=n;if(automatic){if(id!=="resource.iron_ore")throw Error("unsupported automated source");build("machine.extractor",1);power(2,3*n);processSeconds+=3*n}else{let a=Math.ceil(n/d.yield_per_action);q=a*d.yield_per_action;gatherSeconds+=a*d.action_seconds}add(id,q);raw[id]=(raw[id]||0)+q;events.push({kind:automatic?"automatic_source":"manual_source",id,quantity:q})}
 function need(id,n){if(count(id)>=n)return;if(id.startsWith("resource.")){gather(id,n-count(id));return}
 guard("item:"+id,()=>{let rs=ind.recipes.filter(r=>r.outputs[id]&&r.id!=="recipe.residue_reprocess");
 if(id==="component.mechanical_parts")rs=rs.filter(r=>r.id===(built["machine.assembler"]?"recipe.mechanical_parts":"recipe.mechanical_parts_manual"));
 if(id==="material.iron_ingot"||id==="material.copper_ingot")rs=rs.filter(r=>r.station==="machine.smelter");
 const r=rs[0];if(!r)throw Error("no recipe "+id);unlock(r.technology);build(r.station,1);
 const b=Math.max(0,Math.ceil((n-count(id))/r.outputs[id]));if(!b)return;
 pay(Object.fromEntries(Object.entries(r.inputs).map(([k,v])=>[k,v*b])));
 if(r.kw)power(r.kw,r.seconds*b);for(const [k,v] of Object.entries(r.outputs))add(k,v*b);
 processSeconds+=r.seconds*b;batches[r.id]=(batches[r.id]||0)+b;events.push({kind:"recipe",id:r.id,batches:b});});if(count(id)<n)throw Error("short output "+id)}
 // Debit each prerequisite immediately after acquiring it, modeling reservation against the parent cost.
 function pay(cost){for(const [k,n] of Object.entries(cost)){need(k,n);add(k,-n)}}
 function build(id,n){if((built[id]||0)>=n)return;guard("build:"+id,()=>{const d=defs.get(id);if(!d)throw Error("missing build "+id);unlock(d.technology);const q=n-(built[id]||0);pay(Object.fromEntries(Object.entries(d.cost).map(([k,v])=>[k,v*q])));built[id]=n;events.push({kind:"build",id,count:q})})}
 function power(kw,s){if(kw>fixture.assumptions.generator_kw)throw Error("load exceeds generator");build("machine.generator",1);const cycles=Math.max(0,Math.ceil((s-remaining)/fixture.assumptions.coal_cycle_seconds));if(cycles){pay({"resource.coal":cycles});coal+=cycles;remaining+=cycles*fixture.assumptions.coal_cycle_seconds}remaining-=s;poweredSeconds+=s;energy+=kw*s/3600}
 function unlock(id){if(unlocks.has(id))return;guard("tech:"+id,()=>{const t=techs.get(id);if(!t)throw Error("missing tech "+id);for(const p of t.prerequisites)unlock(p);build(t.station,1);pay(t.cost);power(2,t.seconds);researchSeconds+=t.seconds;unlocks.add(id);events.push({kind:"research",id})})}
 function snap(){return {stock:{...stock},raw:{...raw},built:{...built},tech:[...unlocks],batches:{...batches},gatherSeconds,processSeconds,researchSeconds,poweredSeconds,energyKwh:+energy.toFixed(4),generatorCoal:coal,vehicleCoal,serialWorkSeconds:gatherSeconds+processSeconds+researchSeconds}}
 for(const s of fixture.scenarios){const before=snap();for(const t of s.research)unlock(t);for(const [id,n] of Object.entries(s.build))build(id,n);if(s.automated_ore)gather("resource.iron_ore",s.automated_ore,true);for(const [id,n] of Object.entries(s.produce))need(id,count(id)+n);
 if(s.trip){const v=fixture.vehicle_fuel[s.trip.vehicle],q=Math.ceil(v.units_per_km*s.trip.distance_m/1000);if(q>v.capacity)throw Error("fuel capacity");pay({"resource.coal":q});vehicleCoal+=q;}
 for(const id of s.projects||[]){const p=projects.get(id);unlock(p.technology);for(const [k,n] of Object.entries(p.infrastructure))build(k,n);pay(p.cost);if(p.trial.cargo)need(p.trial.cargo,p.trial.deliveries*p.trial.units_per_delivery);events.push({kind:"project_capital_only",id})}
 for(const [id,q] of Object.entries(s.equipment||{})){const e=eqMap.get(id);if(!e||!unlocks.has(e.technology)||e.station!=="hand"&&!built[e.station])throw Error("unavailable equipment "+id);pay(Object.fromEntries(Object.entries(e.ingredients).map(([k,v])=>[k,v*q])));processSeconds+=e.craft_seconds*q;events.push({kind:"equipment_acquisition_or_consumption_cost",id,count:q});}
 if(s.operating_inputs){pay(s.operating_inputs);events.push({kind:"operating_input_cost",id:s.id,inputs:s.operating_inputs});}
 if(s.additional_recipe_seconds){processSeconds+=s.additional_recipe_seconds;}
 if(s.additional_travel_fuel){pay({"resource.coal":s.additional_travel_fuel});vehicleCoal+=s.additional_travel_fuel;}
 const after=snap();stages.push({id:s.id,raw_increment:Object.fromEntries(Object.entries(after.raw).map(([k,v])=>[k,v-(before.raw[k]||0)]).filter(([k,v])=>v>0)),serial_work_seconds:after.serialWorkSeconds-before.serialWorkSeconds,generator_coal:after.generatorCoal-before.generatorCoal,vehicle_coal:after.vehicleCoal-before.vehicleCoal,cumulative:after});}
 return {status:"arithmetic_fixture_executed_not_gameplay",stages,final:snap(),events,minimum_deposit_instances:Object.fromEntries(Object.entries(raw).map(([k,v])=>[k,Math.ceil(v/deps.get(k).capacity[1])])),exclusions:["No finite map, placement, travel time, storage/slot limits, concurrent machines, equipment or sustained economy.","Projects capital/contributions only; operational trials not executed.","Power serial load with carried fuel cycle remainder; no dispatch network/idle loss.","No actual construction time, salvage, network or runtime gameplay."]};
}
const i=read('../industrial-catalog.v0.1.json'),w=read('../world-catalog.v0.1.json'),p=read('../player-catalog.v0.1.json'),r=read('../operating-cost-report.v0.1.json');for(const s of r.scenarios){const x=runLedger(i,w,s.fixture,p.equipment);if(JSON.stringify(x.final)!==JSON.stringify(s.final))throw Error('mismatch '+s.players+'/'+s.contests);}console.log(JSON.stringify(r.summary,null,2));
