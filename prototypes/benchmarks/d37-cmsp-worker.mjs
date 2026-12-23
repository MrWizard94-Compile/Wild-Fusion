// D-37 CMSP direct component and real composed host observer service.
// Only these bounded read-only observer paths are exercised; not game authority.
import readline from 'node:readline';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
const [mode,root]=process.argv.slice(2);
const fn=await import(pathToFileURL(path.join(root,'src/foundations/event-replay.ts')).href);
function decode(s){if(!/^(?:[0-9a-fA-F]{2})*$/.test(s)||s.length>1030)throw Error('wire');return Uint8Array.from(Buffer.from(s,'hex'));}
function run(line){const p=line.split('|');if(p.length!==3)throw Error('wire');return fn.replayOrdered(...p.map(decode));}
let live,dispatch;
if(mode==='host'){
  const api=await import(pathToFileURL(path.join(root,'src/foundations/index.ts')).href);
  const manifest=(moduleId,extra={})=>({moduleId,name:moduleId.split('.').at(-1),version:'1.0.0',moduleApi:'>=1.0.0 <2.0.0',...extra});
  live=await api.compose([
    {manifest:manifest('org.wpaistudio.observer',{exposesSlots:[{slotId:'wildfusion.observer',contract:'wildfusion.observer',contractVersion:'1.0.0',kind:'service',required:true,mutates:false}]})},
    {manifest:manifest('org.wpaistudio.replay',{connectsTo:[{slot:'wildfusion.observer',contract:'wildfusion.observer/1'}]}),implementation:{register(ctx){ctx.contribute('wildfusion.observer',{id:'replay',payload:{handle:run}})}}}
  ],{policy:api.IN_PROCESS_POLICY});
  if(!live.runtimeActive)throw Error(JSON.stringify(live.diagnostics));
  dispatch=async line=>{const r=await api.callService(live,'wildfusion.observer',line);if(!r.ok)throw Error(r.message??r.reason??'service refused');return r.output;};
}else if(mode==='direct'){dispatch=run;}else throw Error('unknown mode');
const rl=readline.createInterface({input:process.stdin,crlfDelay:Infinity});
for await(const l of rl){
  try{const r=await dispatch(l);const body=r.map(x=>[x.index,x.key,x.previous??'-',x.value].join(',')).join(';');console.log('ok|'+body);}catch{console.log('err');}
}
if(live)await live.shutdown();
