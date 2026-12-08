// Necessary-condition cross-check for corrected starter throughput results.
import fs from 'node:fs';
const read=p=>JSON.parse(fs.readFileSync(new URL(p,import.meta.url),'utf8'));
function bounds(c,rows){
return rows.map(x=>{const l=c.layouts.find(l=>l.id===x.layout),p=x.players,d=c.days;
 // All total requirements divisible by four over 30 days for current targets.
 const parts=c.targets_per_player_day["component.mechanical_parts"]*p*d,circuits=c.targets_per_player_day["component.basic_circuit"]*p*d,ingots=c.targets_per_player_day["material.iron_ingot"]*p*d,iron=2*parts+circuits+ingots,copper=circuits,ironBatches=Math.ceil(iron/4),copperBatches=Math.ceil(copper/4);
 const ext=ironBatches*4*3,asm=parts*6+circuits*8,smelt=(ironBatches+copperBatches)*20,wire=copper*3;
 const powered=l.parallel?Math.ceil(Math.max(ext/l.extractors,asm/l.assemblers,(ext*2+asm*4)/10)):ext+asm;
 const minimumCoal=ironBatches+copperBatches+Math.ceil(powered/60),minimumElapsed=l.parallel?Math.ceil(Math.max(ext/l.extractors,asm/l.assemblers,smelt/l.smelters,wire/l.workbenches,powered)):ext+asm+smelt+wire;
 const availableCoal=x.coal*p*d,availableElapsed=x.session*d;
 return {players:p,session:x.session,coal:x.coal,layout:x.layout,observed_pass:x.pass,minimum_coal:minimumCoal,available_coal:availableCoal,minimum_elapsed_seconds:minimumElapsed,available_elapsed_seconds:availableElapsed,coal_impossible:minimumCoal>availableCoal,time_impossible:minimumElapsed>availableElapsed,storage_rejections:x.metrics.storage_rejections,closing_slots:Object.entries(x.closing_stock).reduce((a,[k,v])=>a+Math.ceil(v/(k==="component.mechanical_parts"||k==="component.basic_circuit"||k==="resource.scrap"?50:100)),0)};
})}
const c=read('../starter-throughput-fixture.v0.2.json'),e=read('../starter-throughput-report.v0.2.json'),b=read('../starter-throughput-bounds.v0.1.json'),rows=e.row_shards.flatMap(p=>read('../../'+p));const r=bounds(c,rows);if(JSON.stringify(r)!==JSON.stringify(b.rows)||r.some(x=>x.observed_pass&&(x.coal_impossible||x.time_impossible)))throw Error('bounds mismatch');console.log(JSON.stringify(b.counts,null,2));
