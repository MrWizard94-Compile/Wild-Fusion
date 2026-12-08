// Planning arithmetic only, not game runtime.
import fs from 'node:fs';
const f=JSON.parse(fs.readFileSync(new URL('../resource-sustainability-fixture.v0.1.json',import.meta.url),'utf8'));
function model(f,resource,players,sites,renew=true,blocked=0){
 if(!Number.isInteger(sites)||sites<blocked||blocked<0)throw Error("invalid sites");
 const arr=Array.from({length:sites},(_,i)=>({id:i,stock:resource.capacity,instance:0,reopen:null,blocked:i<blocked}));
 let source=0,harvested=0,shortfall=0,events=0,firstShortfall=null;const daily=[];const initial=arr.reduce((n,s)=>n+s.stock,0);
 for(let day=1;day<=f.days;day++){
  for(const s of arr){if(s.blocked||!renew)continue;if(resource.renewal==="finite"){if(s.reopen!==null&&day>=s.reopen){if(s.stock!==0)throw Error("nonempty seam");s.instance++;s.stock=resource.capacity;source+=s.stock;events++;s.reopen=null;}}else{let q=Math.min(resource.daily_regrowth,resource.capacity-s.stock);s.stock+=q;source+=q;}}
  const progression=Math.floor(resource.progression_quantity*players*day/f.days)-Math.floor(resource.progression_quantity*players*(day-1)/f.days),need=progression+(f.extra_daily_per_player[resource.item]||0)*players;
  let remaining=need;for(const s of arr){if(s.blocked||remaining===0)continue;const q=Math.min(s.stock,remaining);s.stock-=q;remaining-=q;harvested+=q;if(s.stock===0&&q>0&&resource.renewal==="finite"&&renew)s.reopen=day+f.reserve_delay_days;}
  if(remaining>0&&firstShortfall===null)firstShortfall=day;shortfall+=remaining;
  if(arr.some(s=>s.stock<0||s.stock>resource.capacity))throw Error("invalid balance");
  daily.push({day,demand:need,served:need-remaining,shortfall:remaining,accessible_stock:arr.filter(s=>!s.blocked).reduce((n,s)=>n+s.stock,0)});
 }
 const end=arr.reduce((n,s)=>n+s.stock,0);if(initial+source-harvested!==end)throw Error("unreconciled stock");
 return {item:resource.item,unit:resource.unit,players,sites,blocked,renew,demand:harvested+shortfall,harvested,shortfall,first_shortfall_day:firstShortfall,initial,source,remaining:end,new_seams:events,daily};
}
function run(f){
 const reports=f.cohorts.map(players=>{const resources=f.deposits.map(d=>{const finite=model(f,d,players,f.initial_sites_per_resource,false,0),fixed=model(f,d,players,f.initial_sites_per_resource,true,0),blocked=model(f,d,players,f.initial_sites_per_resource,true,1);let sized=null;for(let n=2;n<=128;n++){let r=model(f,d,players,n,true,1);if(r.shortfall===0){sized=r;break}}return {item:d.item,unit:d.unit,finite_only:finite,fixed_reserves:fixed,one_site_unavailable:blocked,minimum_resilient_sites:sized?.sites??null,sized_run:sized};});return {players,resources,finite_shortfall_resources:resources.filter(r=>r.finite_only.shortfall>0).map(r=>r.item),two_site_shortfall_resources:resources.filter(r=>r.fixed_reserves.shortfall>0).map(r=>r.item),one_site_unavailable_shortfall_resources:resources.filter(r=>r.one_site_unavailable.shortfall>0).map(r=>r.item),sized_all_served:resources.every(r=>r.sized_run&&r.sized_run.shortfall===0)};});
 const neg=model(f,f.deposits.find(d=>d.item==="resource.iron_ore"),1,0,true,0);if(neg.shortfall!==neg.demand)throw Error("zero-source negative fixture accepted");
 return {status:"arithmetic_fixture_only",cohorts:reports,negative_fixture:{name:"zero available iron sources",demand:neg.demand,shortfall:neg.shortfall,result:"shortfall_detected"}};
}
const result=run(f),report=JSON.parse(fs.readFileSync(new URL('../resource-sustainability-report.v0.1.json',import.meta.url),'utf8'));if(JSON.stringify(result)!==JSON.stringify(report.result)||JSON.stringify(result)!==JSON.stringify(run(f)))throw Error('report mismatch');console.log(JSON.stringify(result.cohorts.map(c=>({players:c.players,finite_shortfall:c.finite_shortfall_resources,two_site_shortfall:c.two_site_shortfall_resources,minimum_resilient_sites:Object.fromEntries(c.resources.map(r=>[r.item,r.minimum_resilient_sites]))})),null,2));
