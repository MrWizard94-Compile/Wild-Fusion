// Planning-only deterministic replay; no game runtime or dependency.
import fs from 'node:fs';
const read=p=>JSON.parse(fs.readFileSync(new URL(p,import.meta.url),'utf8'));
function evaluate(f,prior,c){
 const check=(x,m)=>{if(!x)throw Error(m)};
 check(f.days===c.days&&f.stages===undefined,"fixture duration");
 const out=[];
 for(const s of f.scenarios){
  const ref=prior.find(x=>x.players===s.players);check(!!ref,"prior cohort");
  const demands=f.resources.map(d=>{let a=Array(f.days+1).fill(0);for(let i=0;i<f.stage_days.length;i++)a[f.stage_days[i]]+=s.stages[i].raw_increment[d.id]||0;const total=s.stages[7].raw_increment[d.id]||0,n=f.operating_last_day-f.operating_first_day+1;for(let i=1;i<=n;i++)a[f.operating_first_day+i-1]+=Math.floor(total*i/n)-Math.floor(total*(i-1)/n);check(a.reduce((x,y)=>x+y,0)===s.stages.reduce((x,y)=>x+(y.raw_increment[d.id]||0),0),"demand conservation");return a});
  for(const sizing of c.site_sizing)for(const p of c.policies)for(const pct of c.delivery_percent)for(const delay of c.cooldown_days){
   const records=f.resources.map((d,i)=>{
    const n=sizing==="smoothed"?s.smoothed_counts[d.id]:ref.resources.find(r=>r.id===d.id).minimum_staged_sites;
    check(Number.isInteger(n)&&n>c.blocked_sites,"invalid site count");
    const sites=Array.from({length:n-c.blocked_sites},()=>({stock:d.capacity,reopen:0}));
    const a=demands[i],limit=Math.floor(sites.length*d.capacity*pct/100),cap=p.storage_site_equivalents*d.capacity;
    let inv=0,renewed=0,delivered=0,consumed=0,requested=0,missed=0,missDays=0,first=null,peak=0,peakInv=0,maxAge=0,prefetched=0,queue=[];
    for(let day=1;day<=f.days;day++){
      for(const site of sites){if(d.renewal==="finite"){if(site.reopen===day){check(site.stock===0,"nonempty reserve reopen");site.stock=d.capacity;site.reopen=0;renewed+=d.capacity}}else{const gain=Math.min(d.regrowth,d.capacity-site.stock);site.stock+=gain;renewed+=gain}}
      let budget=limit;
      function transfer(need){let moved=0;for(const site of sites){const q=Math.min(need-moved,budget,site.stock);check(q>=0,"negative transfer");site.stock-=q;budget-=q;moved+=q;if(q&&d.renewal==="finite"&&site.stock===0){check(site.reopen===0,"double reopen");site.reopen=day+delay}if(moved===need||budget===0)break}delivered+=moved;return moved}
      if(a[day])queue.push({day,left:a[day]});requested+=a[day];
      for(const order of queue){const fromInv=Math.min(inv,order.left);inv-=fromInv;order.left-=fromInv;consumed+=fromInv;if(fromInv)maxAge=Math.max(maxAge,day-order.day);const q=transfer(order.left);order.left-=q;consumed+=q;if(q)maxAge=Math.max(maxAge,day-order.day)}
      const due=queue.filter(o=>o.day===day).reduce((x,y)=>x+y.left,0);if(due){missed+=due;missDays++;first??=day}
      queue=queue.filter(o=>o.left>0);const backlog=queue.reduce((x,y)=>x+y.left,0);peak=Math.max(peak,backlog);
      const future=a.slice(day+1,Math.min(f.days,day+p.lookahead)+1).reduce((x,y)=>x+y,0);
      if(!backlog){const want=Math.max(0,Math.min(cap,future)-inv);const q=transfer(want);inv+=q;prefetched+=q}
      peakInv=Math.max(peakInv,inv);
      check(inv>=0&&inv<=cap&&budget>=0,"storage/delivery cap");
      check(sites.every(t=>t.stock>=0&&t.stock<=d.capacity),"site stock cap");
      check(sites.length*d.capacity+renewed-delivered===sites.reduce((x,y)=>x+y.stock,0),"source conservation");
      check(delivered-consumed===inv&&requested-consumed===backlog,"warehouse/order conservation");
      for(const o of queue)maxAge=Math.max(maxAge,day-o.day);
    }
    return {id:d.id,unit:d.unit,sites:n,delivery_limit:limit,storage_limit:cap,requested,on_time_missed:missed,miss_days:missDays,first_miss_day:first,closing_backlog:requested-consumed,peak_backlog:peak,max_wait_days_lower_bound:maxAge,peak_stock:peakInv,closing_stock:inv,prefetched,delivered,renewed};
   });
   const result={players:s.players,sizing,policy:p.id,delivery_percent:pct,cooldown_days:delay,site_count:records.reduce((x,y)=>x+y.sites,0),missed_resources:records.filter(x=>x.on_time_missed).map(x=>x.id),unfinished_resources:records.filter(x=>x.closing_backlog).map(x=>x.id),pass:records.every(x=>!x.on_time_missed&& !x.closing_backlog)};
   result.details=records.filter(x=>x.on_time_missed||x.closing_backlog||x.prefetched).map(x=>[x.id,x.unit,x.on_time_missed,x.first_miss_day,x.closing_backlog,x.peak_backlog,x.max_wait_days_lower_bound,x.peak_stock,x.prefetched]);
   if(p.id==="JIT"&&pct===100&&delay===1&&sizing==="staged")check(result.pass,"historical staged sizing must pass");
   out.push(result);
  }
 }
 return out;
}
const f=read('../staged-demand-fixture.v0.1.json'),prior=read('../staged-demand-report.v0.1.json').result,c=read('../stage-inventory-fixture.v0.1.json'),expected=read('../stage-inventory-report.v0.1.json');
const r=evaluate(f,prior,c);if(JSON.stringify(r)!==JSON.stringify(expected.cases)||JSON.stringify(r)!==JSON.stringify(evaluate(f,prior,c)))throw Error('report mismatch');console.log(JSON.stringify({cases:r.length,passing:r.filter(x=>x.pass).length,summary:expected.summary},null,2));
