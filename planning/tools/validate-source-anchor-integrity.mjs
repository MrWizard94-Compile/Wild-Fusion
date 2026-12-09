// Exact source anchor and normative-drift validator. Does not establish semantic coverage.
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
function verifyAnchors(current,previous,readSource){
 const errors=[],seen=new Set(),old=new Map(previous.requirements.map(x=>[x.id,x])),files=new Map();const norm=x=>Object.fromEntries(Object.entries(x).filter(([k])=>!["source_anchors","trace_status"].includes(k)).sort(([a],[b])=>a.localeCompare(b)));
 let count=0;
 for(const r of current.requirements){if(seen.has(r.id))errors.push("DUPLICATE_REQUIREMENT:"+r.id);seen.add(r.id);const p=old.get(r.id);if(!p||JSON.stringify(norm(p))!==JSON.stringify(norm(r)))errors.push("NORMATIVE_DRIFT:"+r.id);if(!r.source_anchors?.length){errors.push("MISSING_ANCHOR:"+r.id);continue;}
 for(const a of r.source_anchors){count++;if(!files.has(a.path)){try{files.set(a.path,readSource(a.path));}catch{files.set(a.path,null);}}const d=files.get(a.path);if(!d){errors.push("SOURCE_MISSING:"+a.path);continue;}if(d.blob!==a.blob)errors.push("SOURCE_BLOB:"+r.id+":"+a.line);if(!Number.isInteger(a.line)||a.line<1||d.lines[a.line-1]!==a.excerpt)errors.push("SOURCE_LINE:"+r.id+":"+a.line);if(a.source_id!==`SRC-${a.blob.slice(0,12)}-${a.line}`)errors.push("SOURCE_ID:"+r.id+":"+a.line);}
 }
 for(const id of old.keys())if(!seen.has(id))errors.push("REMOVED_REQUIREMENT:"+id);
 return{errors:errors.sort(),requirements:seen.size,references:count,documents:files.size};
}
const read=p=>JSON.parse(readFileSync(p,'utf8'));
const source=p=>{if(!/^docs\/[A-Za-z0-9_.-]+\.md$/.test(p))throw Error('invalid source path');const bytes=readFileSync(p);return{blob:createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),lines:bytes.toString('utf8').split(/\r?\n/)};};
const current=read('planning/requirements.v0.9.json'),previous=read('planning/requirements.v0.8.json');
const result=verifyAnchors(current,previous,source);const repeat=JSON.stringify(result)===JSON.stringify(verifyAnchors(current,previous,source));
const fixtureOld={"requirements":[{"id":"R-X","statement":"fixture","source_anchors":[]}]},fixture={"requirements":[{"id":"R-X","statement":"fixture","source_anchors":[{"path":"fixture.md","blob":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","line":1,"excerpt":"Exact line","source_id":"SRC-aaaaaaaaaaaa-1"}]}]},fixtureRead=p=>{if(p!=="fixture.md")throw Error("missing");return{blob:"a".repeat(40),lines:["Exact line"]};};
const mutants=[["wrong_line","SOURCE_LINE",x=>x.requirements[0].source_anchors[0].excerpt="wrong"],
["wrong_blob","SOURCE_BLOB",x=>x.requirements[0].source_anchors[0].blob="b".repeat(40)],
["missing_source","SOURCE_MISSING",x=>x.requirements[0].source_anchors[0].path="missing.md"],
["wrong_source_id","SOURCE_ID",x=>x.requirements[0].source_anchors[0].source_id="wrong"],
["missing_anchor","MISSING_ANCHOR",x=>x.requirements[0].source_anchors=[]],
["normative_change","NORMATIVE_DRIFT",x=>x.requirements[0].statement="changed"],
["removed_requirement","REMOVED_REQUIREMENT",x=>x.requirements=[]],
["duplicate_requirement","DUPLICATE_REQUIREMENT",x=>x.requirements.push(x.requirements[0])]];
const negative_controls=mutants.map(([id,expected,mutate])=>{const x=JSON.parse(JSON.stringify(fixture));mutate(x);return{id,expected,detected:verifyAnchors(x,fixtureOld,fixtureRead).errors.some(y=>y.startsWith(expected+':'))}});
const fixture_positive=verifyAnchors(fixture,fixtureOld,fixtureRead);const ok=!result.errors.length&&result.requirements===170&&result.references===1754&&result.documents===19&&repeat&&!fixture_positive.errors.length&&negative_controls.every(x=>x.detected);
console.log(JSON.stringify({...result,repeat_identical:repeat,fixture_positive,negative_controls,ok,freeze_authorized:false},null,2));if(!ok)process.exitCode=1;
