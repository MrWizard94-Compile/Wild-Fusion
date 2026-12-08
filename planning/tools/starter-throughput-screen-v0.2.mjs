// Planning-only deterministic replay; v0.1 rejected.
import fs from 'node:fs';
const read=p=>JSON.parse(fs.readFileSync(new URL(p,import.meta.url),'utf8'));
function run(ind,world,starter,op,cfg){
 const A=(x,m)=>{if(!x)throw Error(m)},items=new Map(ind.items.filter(x=>x.scope==="M6").map(x=>[x.id,x])),recipes=new Map(ind.recipes.filter(x=>x.scope==="M6").map(x=>[x.id,x])),machines=new Map(ind.machines.map(x=>[x.id,x])),dep=new Map(world.deposits.map(x=>[x.item,x])),P=starter.power;
 const I="resource.iron_ore",C="resource.copper_ore",F="resource.coal",IG="material.iron_ingot",CG="material.copper_ingot",W="component.wire",M="component.mechanical_parts",B="component.basic_circuit";
 const products=Object.keys(cfg.targets_per_player_day),zero=()=>Object.fromEntries([...items.keys()].map(k=>[k,0])),add=(o,v,n=1)=>{for(const [k,q] of Object.entries(v))o[k]+=q*n};
 const rids={iron:"recipe.iron_ingot",copper:"recipe.copper_ingot",wire:"recipe.wire",parts:"recipe.mechanical_parts",circuit:"recipe.basic_circuit"};
 const rows=[];
 for(const players of cfg.cohorts)for(const session of cfg.session_seconds)for(const coal of cfg.coal_per_player_day)for(const layout of cfg.layouts){
  const source=zero(),initial=zero(),stock=zero(),reserved=zero(),gathered=zero(),consumed=zero(),made=zero(),delivered=zero(),requested=zero(),late=zero();initial[I]=source[I]=op.params.core_daily_iron_ore*players*cfg.days;initial[C]=source[C]=32*players*cfg.days;initial[F]=source[F]=coal*players*cfg.days;
  const queues=Object.fromEntries(products.map(k=>[k,[]])),jobs=[],batches={},trace=[],metrics={peak_kw:0,peak_slots:0,generator_coal:0,smelter_coal:0,active_power_seconds:0,energy_kw_seconds:0,manual_worker_seconds:0,machine_seconds:{},power_rejections:0,storage_rejections:0,fuel_rejections:0,source_rejections:0};let fuelSeconds=0;
  const backlog=k=>requested[k]-delivered[k],future=k=>stock[k]+reserved[k];
  function serve(){for(const k of products)for(const o of queues[k]){const n=Math.min(o.left,stock[k]);o.left-=n;stock[k]-=n;delivered[k]+=n}for(const k of products)queues[k]=queues[k].filter(o=>o.left)}
  const slots=(s,r)=>[...items].reduce((a,[k,d])=>a+Math.ceil((s[k]+r[k])/d.capacity),0);
  function demands(){const p=Math.max(0,backlog(M)-reserved[M]),c=Math.max(0,backlog(B)-reserved[B]),ing=Math.max(0,backlog(IG)+2*p+c-future(IG)),wire=Math.max(0,2*c-future(W)),copper=Math.max(0,Math.ceil(wire/2)-future(CG));return {p,c,ing,wire,copper,ironRaw:Math.max(0,4*Math.ceil(ing/4)-future(I)),copperRaw:Math.max(0,4*Math.ceil(copper/4)-future(C)),smeltFuel:Math.ceil(ing/4)+Math.ceil(copper/4)}}
  const currentKw=()=>jobs.reduce((a,j)=>a+j.kw,0),countKind=k=>jobs.filter(j=>j.kind===k).length,manual=()=>jobs.filter(j=>j.worker).length;
  function start(kind,id,input,output,seconds,kw,worker,now,end,src=null){
   if(now+seconds>end||!layout.parallel&&jobs.length)return false;
   if(worker&&manual()>=players)return false;
   const cap={extractor:layout.extractors,smelter:layout.smelters,assembler:layout.assemblers,workbench:layout.workbenches,gather:players}[kind];
   if(countKind(kind)>=cap)return false;
   if(Object.entries(input).some(([k,v])=>stock[k]<v))return false;
   if(currentKw()+kw>P.generator_kw){metrics.power_rejections++;return false}
   // Protect generator fuel for longest admitted powered job (all current jobs overlap now); unreserved coal cannot be spent by smelting.
   const longest=Math.max(kw?seconds:0,...jobs.filter(j=>j.kw).map(j=>j.end-now));
   const hold=Math.max(0,Math.ceil((longest-fuelSeconds)/P.coal_seconds));
   if(stock[F]-(input[F]||0)<hold){metrics.fuel_rejections++;return false}
   const ns={...stock},nr={...reserved};add(ns,input,-1);add(nr,output);if(slots(ns,nr)>cfg.warehouse_slots){metrics.storage_rejections++;return false}
   if(src){if(source[src]<output[src]){metrics.source_rejections++;return false}source[src]-=output[src]}
   add(stock,input,-1);add(consumed,input);add(reserved,output);
   jobs.push({kind,id,output,end:now+seconds,kw,worker,src,seconds});metrics.peak_kw=Math.max(metrics.peak_kw,currentKw());metrics.peak_slots=Math.max(metrics.peak_slots,slots(stock,reserved));return true
  }
  function gather(k,now,end,automatic=false){const d=dep.get(k),n=Math.min(source[k],automatic?1:d.yield_per_action);if(!n){metrics.source_rejections++;return false}return start(automatic?"extractor":"gather",automatic?"extract_iron":"gather_"+k,{}, {[k]:n},automatic?P.extractor_seconds_per_unit:d.action_seconds,automatic?P.extractor_kw:0,!automatic,now,end,k)}
  function recipe(id,now,end){const r=recipes.get(id),kind=r.station.split(".")[1];return start(kind,id,r.inputs,r.outputs,r.seconds,r.kw,kind==="workbench",now,end)}
  for(let day=1;day<=cfg.days;day++){
   for(const k of products){const n=cfg.targets_per_player_day[k]*players;requested[k]+=n;queues[k].push({day,left:n})}
   // Ingots for final orders are delivered only after reserving material needed by outstanding components, below.
   const serveComponents=()=>{for(const k of [M,B])for(const o of queues[k]){const n=Math.min(o.left,stock[k]);o.left-=n;stock[k]-=n;delivered[k]+=n}for(const k of [M,B])queues[k]=queues[k].filter(o=>o.left);const reserve=2*Math.max(0,backlog(M)-reserved[M])+Math.max(0,backlog(B)-reserved[B]);let available=Math.max(0,stock[IG]-reserve);for(const o of queues[IG]){const n=Math.min(o.left,available);o.left-=n;stock[IG]-=n;delivered[IG]+=n;available-=n}queues[IG]=queues[IG].filter(o=>o.left)};
   const before={coal:metrics.generator_coal,smelt:metrics.smelter_coal,delivered:{...delivered},gathered:{...gathered},power:metrics.active_power_seconds};let now=0;
   while(now<session){
    serveComponents();let started=false;
    // Start at most one candidate each pass; re-evaluate demand after reservation. Maintain bounded target buffers to avoid filling warehouse with coal.
    for(let guard=0;guard<32;guard++){
     const d=demands(),coalTarget=Math.min(24,Math.max(0,d.smeltFuel)+Math.ceil((d.p*6+d.c*8+d.ironRaw*3)/P.coal_seconds)+2);let ok=false;
     if((d.p||d.c||d.ing||d.copper||d.wire)&&future(F)<coalTarget)ok=gather(F,now,session);
     if(!ok&&d.copperRaw>0)ok=gather(C,now,session);
     if(!ok&&d.ironRaw>0)ok=gather(I,now,session,true);
     if(!ok&&d.ing>0)ok=recipe(rids.iron,now,session);
     if(!ok&&d.copper>0)ok=recipe(rids.copper,now,session);
     if(!ok&&d.wire>0)ok=recipe(rids.wire,now,session);
     if(!ok&&d.p>0)ok=recipe(rids.parts,now,session);
     if(!ok&&d.c>0)ok=recipe(rids.circuit,now,session);
     if(!ok)break;started=true;
    }
    if(!jobs.length)break;
    const next=Math.min(...jobs.map(j=>j.end)),dt=next-now,kw=currentKw();A(dt>0,"time step");if(kw){const newFuel=Math.max(0,Math.ceil((dt-fuelSeconds)/P.coal_seconds));A(stock[F]>=newFuel,"unreserved fuel");stock[F]-=newFuel;consumed[F]+=newFuel;metrics.generator_coal+=newFuel;fuelSeconds+=newFuel*P.coal_seconds-dt;metrics.active_power_seconds+=dt;metrics.energy_kw_seconds+=kw*dt;A(fuelSeconds>=0&&fuelSeconds<P.coal_seconds,"fuel remainder")}
    now=next;for(let i=jobs.length-1;i>=0;i--){const j=jobs[i];if(j.end!==now)continue;add(reserved,j.output,-1);add(stock,j.output);if(j.src)add(gathered,j.output);else{add(made,j.output);batches[j.id]=(batches[j.id]||0)+1;if(j.kind==="smelter")metrics.smelter_coal+=recipes.get(j.id).inputs[F]||0}if(j.worker)metrics.manual_worker_seconds+=j.seconds;metrics.machine_seconds[j.kind]=(metrics.machine_seconds[j.kind]||0)+j.seconds;jobs.splice(i,1)}
    A(slots(stock,reserved)<=cfg.warehouse_slots,"storage");A(currentKw()<=P.generator_kw,"power");
   }
   A(jobs.length===0,"session overflow");serveComponents();for(const k of products)late[k]+=queues[k].filter(o=>o.day===day).reduce((a,o)=>a+o.left,0);
   for(const k of items.keys()){A(stock[k]>=0&&source[k]>=0&&reserved[k]===0,"negative/reserved stock "+k);A(initial[k]-source[k]===gathered[k],"source balance "+k);A(gathered[k]+made[k]-consumed[k]-delivered[k]===stock[k],"typed conservation "+k)}
   trace.push({day,elapsed_seconds:now,delivered:Object.fromEntries(products.map(k=>[k,delivered[k]-before.delivered[k]])),backlog:Object.fromEntries(products.map(k=>[k,backlog(k)])),coal_generator:metrics.generator_coal-before.coal,coal_smelter:metrics.smelter_coal-before.smelt,powered_seconds:metrics.active_power_seconds-before.power,source_remaining:{[I]:source[I],[C]:source[C],[F]:source[F]}})
  }
  A(metrics.generator_coal*P.coal_seconds===metrics.active_power_seconds+fuelSeconds,"fuel identity");A(consumed[F]===metrics.generator_coal+metrics.smelter_coal,"coal double count");
  const all=Object.fromEntries(products.map(k=>[k,backlog(k)])),pass=products.every(k=>late[k]===0&&all[k]===0);
  rows.push({players,session,coal,layout:layout.id,pass,requested:Object.fromEntries(products.map(k=>[k,requested[k]])),delivered:Object.fromEntries(products.map(k=>[k,delivered[k]])),late:Object.fromEntries(products.map(k=>[k,late[k]])),backlog:all,initial_source:initial,remaining_source:source,gathered,consumed,made,closing_stock:stock,batches,metrics,fuelSeconds,trace});
 }
 const capital=cfg.layouts.map(l=>{const counts={"machine.smelter":l.smelters,"machine.extractor":l.extractors,"machine.assembler":l.assemblers,"machine.workbench":l.workbenches,"machine.generator":1},cost={};let area=0;for(const [id,n] of Object.entries(counts)){const m=machines.get(id);for(const [k,v] of Object.entries(m.cost))cost[k]=(cost[k]||0)+v*n;area+=m.dimensions_m[0]*m.dimensions_m[2]*n}return {layout:l.id,counts,direct_construction_cost:cost,bare_machine_footprint_m2:area}});
 return {rows,capital};
}
const c=read('../starter-throughput-fixture.v0.2.json'),e=read('../starter-throughput-report.v0.2.json'),args=[read('../industrial-catalog.v0.1.json'),read('../world-catalog.v0.1.json'),read('../first-playable-balance.v0.1.json'),read('../operating-cost-fixture.v0.1.json'),c];const r=run(...args),expected={rows:e.row_shards.flatMap(p=>read('../../'+p)),capital:e.capital};if(JSON.stringify(r)!==JSON.stringify(expected)||JSON.stringify(r)!==JSON.stringify(run(...args)))throw Error('report mismatch');const p=r.rows.find(x=>x.players===1&&x.session===1800&&x.coal===60&&x.layout==='single_parallel');if(!p||!p.metrics.generator_coal||!p.metrics.peak_kw||!p.delivered['component.mechanical_parts'])throw Error('positive control');console.log(JSON.stringify(e.summary,null,2));
