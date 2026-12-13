// Original authoring source for matched creative concept studies, not a planning framework.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const variants=[
  {
    "id": "A",
    "name": "Abandoned industrial frontier",
    "dark": "#263238",
    "mid": "#78836A",
    "accent": "#C6A56D",
    "light": "#C9C5B8",
    "sky": "#D8D3B9",
    "far": "#8D9A88",
    "cloth": "#9D9275",
    "motif": "Canvas · salvaged steel · amber enamel",
    "poi": "Silent relay",
    "machine": "Refractory / exposed service frame",
    "detail": "Patched workwear, tool belt, steel toe",
    "seed": 1739
  },
  {
    "id": "B",
    "name": "Fractured expedition",
    "dark": "#29323C",
    "mid": "#55778C",
    "accent": "#D7B34B",
    "light": "#ACAD9F",
    "sky": "#D0D8D8",
    "far": "#91A8AA",
    "cloth": "#8096A0",
    "motif": "Utility polymer · cargo modules · safety yellow",
    "poi": "Fractured terminal",
    "machine": "Recombined cargo / standardized cell",
    "detail": "Utility harness, safety patch, boots",
    "seed": 1739
  },
  {
    "id": "C",
    "name": "Reclaiming wild",
    "dark": "#263C37",
    "mid": "#72856D",
    "accent": "#B3A184",
    "light": "#D9D2B8",
    "sky": "#D3DCC9",
    "far": "#98AA8D",
    "cloth": "#899681",
    "motif": "Weatherproof composite · moss green · stone",
    "poi": "Elevated waterworks",
    "machine": "Raised sealed frame / protected service ports",
    "detail": "Field suit, survey rig, sealed boots",
    "seed": 1739
  }
];
function board(v){
 const {id,dark,mid,accent,light,sky,far,cloth}=v;
 const text=(x,y,s,size=18,fill="#e7e8dd",weight="400")=>`<text x="${x}" y="${y}" font-family="DejaVu Sans, sans-serif" font-size="${size}" font-weight="${weight}" fill="${fill}">${s.replace(/&/g,"&amp;")}</text>`;
 const p=(points,fill,extra="")=>`<polygon points="${points}" fill="${fill}" ${extra}/>`;
 const rect=(x,y,w,h,fill,extra="")=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${fill}" ${extra}/>`;
 const line=(x1,y1,x2,y2,color,w=2,extra="")=>`<path d="M${x1} ${y1}L${x2} ${y2}" stroke="${color}" stroke-width="${w}" fill="none" ${extra}/>`;
 const tree=(x,y,h,c)=>`<g opacity=".94">${rect(x-2,y-h*.55,4,h*.55,c)}${p(`${x},${y-h} ${x-h*.23},${y-h*.36} ${x+h*.23},${y-h*.36}`,c)}${p(`${x},${y-h*.76} ${x-h*.33},${y-h*.14} ${x+h*.33},${y-h*.14}`,c)}</g>`;
 const landmark=(x,y,k)=>`<g transform="translate(${x} ${y}) scale(${k})" stroke-linejoin="round">${id==="A"?`${p("0,0 76,0 68,-82 10,-82",dark)}${rect(14,-108,48,28,mid)}${line(17,-82,0,0,light,3)}${line(62,-82,76,0,light,3)}${line(7,-38,70,-38,accent,4)}${line(40,-108,65,-143,dark,7)}${line(61,-143,89,-132,dark,5)}${rect(27,-70,23,32,accent)}${line(9,-10,66,-10,mid,6)}`:id==="B"?`${rect(0,-38,76,38,dark)}${p("0,-38 16,-53 91,-53 76,-38",light)}${p("76,-38 91,-53 91,-15 76,0",mid)}${rect(16,-91,48,53,mid)}${p("16,-91 30,-106 78,-106 64,-91",light)}${rect(25,-82,27,21,dark)}${line(40,-106,40,-140,dark,5)}${line(24,-132,56,-132,accent,5)}${line(6,-26,69,-26,accent,3)}`:`${line(4,0,14,-74,dark,9)}${line(74,0,64,-74,dark,9)}${line(12,-74,65,-74,light,6)}${rect(8,-108,61,34,mid,'rx="15"')}${rect(19,-125,39,18,dark,'rx="5"')}${line(65,-91,89,-91,accent,8)}${line(89,-91,89,-18,accent,8)}${line(5,-16,74,-16,mid,6)}<path d="M0 0 Q30 -31 21 -72 M75 0 Q52 -27 62 -73" stroke="${mid}" stroke-width="7" fill="none"/>`}</g>`;
 const machine=(x,y,k,advanced=false,night=false)=>`<g transform="translate(${x} ${y}) scale(${k})" stroke-linejoin="round">${p("0,0 145,0 170,-16 25,-16",dark,'opacity=".30"')}${rect(13,-10,12,10,dark)}${rect(120,-10,12,10,dark)}${p("0,-84 145,-84 169,-100 24,-100",light)}${p("145,-84 169,-100 169,-26 145,-10",mid)}${rect(0,-84,145,74,id==="A"?dark:mid,'rx="3" stroke="'+dark+'" stroke-width="3"')}${advanced?`${rect(19,-71,107,48,dark,'rx="3"')}${rect(31,-60,42,26,light,'rx="2"')}${rect(81,-61,35,4,accent)}${rect(81,-51,35,4,accent)}${rect(81,-41,35,4,accent)}`:`${rect(45,-70,55,46,dark,'rx="5" stroke="'+light+'" stroke-width="3"')}<path d="M55 -32 L63 -52 L72 -38 L80 -60 L92 -32Z" fill="${accent}"/>${rect(54,-115,22,15,dark)}${p("54,-115 76,-115 88,-123 66,-123",mid)}`}${id==="A"?line(8,-19,136,-19,accent,4):id==="B"?`${line(0,-79,145,-79,accent,5)}${line(35,-80,35,-14,light,2)}${line(110,-80,110,-14,light,2)}`:`${line(5,-88,141,-88,accent,6)}${rect(6,-14,133,7,light,'rx="3"')}`}<circle cx="14" cy="-38" r="9" fill="${light}" stroke="${dark}" stroke-width="3"/><path d="M9 -38H19M16 -41L19 -38L16 -35" stroke="${dark}" stroke-width="2" fill="none"/><circle cx="131" cy="-38" r="9" fill="${light}" stroke="${dark}" stroke-width="3"/><path d="M126 -38H136M133 -41L136 -38L133 -35" stroke="${dark}" stroke-width="2" fill="none"/><path d="M105 -76l7 -12 7 12z" fill="${night?"#ffdf84":accent}" stroke="${dark}" stroke-width="1.5"/><path d="M112 -84v4m0 2v1" stroke="${dark}" stroke-width="1.5"/></g>`;
 const player=(x,y,k)=>`<g transform="translate(${x} ${y}) scale(${k})" stroke-linejoin="round"><ellipse cx="0" cy="0" rx="42" ry="7" fill="#101618" opacity=".4"/>${p("-18,-81 -1,-79 -3,-35 -10,-8 -27,-8 -24,-39",dark)}${p("1,-79 18,-81 24,-39 27,-8 10,-8 3,-35",dark)}${rect(-30,-9,26,9,mid,'rx="3"')}${rect(5,-9,26,9,mid,'rx="3"')}${p("-24,-139 -12,-151 12,-151 24,-139 20,-82 -20,-82",cloth,'stroke="'+dark+'" stroke-width="2"')}${p("-24,-137 -40,-123 -47,-91 -34,-87 -22,-114",cloth,'stroke="'+dark+'" stroke-width="2"')}${p("24,-137 39,-122 46,-92 34,-87 22,-114",cloth,'stroke="'+dark+'" stroke-width="2"')}${rect(-48,-92,13,13,dark,'rx="4"')}${rect(35,-92,13,13,dark,'rx="4"')}${rect(-22,-96,44,10,dark)}${rect(-7,-98,14,14,accent,'rx="2"')}<circle cx="0" cy="-169" r="19" fill="${light}" stroke="${dark}" stroke-width="3"/>${p("-20,-175 -12,-191 13,-191 21,-175 16,-168 -16,-168",dark)}${rect(-13,-176,26,6,accent,'rx="2"')}${id==="A"?`${line(-18,-140,18,-104,dark,6)}${rect(-27,-104,13,19,accent,'rx="2"')}`:id==="B"?`${line(-15,-145,15,-102,dark,6)}${line(15,-145,-15,-102,dark,6)}${rect(9,-132,10,10,accent)}`:`${rect(-16,-165,32,12,mid,'rx="6"')}${rect(-29,-134,10,35,dark,'rx="3"')}${line(0,-145,0,-101,accent,3)}`}${line(41,-85,57,-50,light,6)}${p("51,-59 69,-66 74,-57 56,-50",dark)}</g>`;
 const skyTrees=Array.from({length:24},(_,i)=>tree(75+i*39,270+(i%4)*6,48+(i*29%51),i%3?far:mid)).join("");
 const frontTrees=Array.from({length:10},(_,i)=>tree(63+(i<5?i*29:740+(i-5)*31),480+(i%3)*8,110+(i*37%80),dark)).join("");
 const ore=`${p("240,423 252,392 282,382 307,404 301,426",dark)}${p("252,392 282,382 275,409 240,423",light)}${p("275,409 282,382 307,404 301,426",mid)}${line(249,411,272,401,accent,4)}${line(282,417,296,406,accent,4)}`;
 return `<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1000" viewBox="0 0 1600 1000" role="img" aria-label="Wild Fusion concept study ${id}"><title>Wild Fusion — matched study ${id}</title><defs><linearGradient id="sky" x2="0" y2="1"><stop stop-color="${sky}"/><stop offset="1" stop-color="${light}"/></linearGradient><linearGradient id="ground" x2="0" y2="1"><stop stop-color="${mid}"/><stop offset="1" stop-color="${dark}"/></linearGradient><clipPath id="scene"><rect x="48" y="120" width="976" height="436" rx="7"/></clipPath></defs>${rect(0,0,1600,1000,"#111a1b")}${rect(48,36,8,57,accent)}${text(70,60,"WILD FUSION  /  CREATIVE STUDY "+id,26,"#f1f0e7","700")}${text(70,87,"QSC-01 / QSC-02  •  MATCHED CONCEPT  •  NOT RUNTIME",15,"#9daaa6")}${text(1080,60,"INDUSTRIAL SURVIVAL",18,light,"700")}${text(1080,87,"SAME ROUTE · SCALE · INTERFACES",13,"#9daaa6")}<g clip-path="url(#scene)">${rect(48,120,976,436,"url(#sky)")}<circle cx="225" cy="191" r="38" fill="#faf1cd" opacity=".7"/>${p("48,258 188,173 295,226 404,154 557,246 692,178 830,246 1024,169 1024,330 48,330",far)}${p("48,292 185,235 322,272 449,220 622,280 802,220 1024,279 1024,350 48,350",mid)}${skyTrees}${p("48,350 245,302 445,323 647,295 812,315 1024,301 1024,556 48,556","url(#ground)")}${landmark(825,323,.8)}${p("470,556 675,556 535,415 542,369 614,337 567,330 484,367 467,419",light)}${p("494,556 621,556 511,419 514,377 582,336 568,333 496,374 488,419",accent,'opacity=".35"')}${p("395,360 504,349 577,378 466,394",dark,'opacity=".25"')}${p("374,350 448,309 516,338 441,379",dark)}${p("374,350 441,379 441,431 374,402",mid)}${p("441,379 516,338 516,390 441,431",dark)}${p("366,349 448,301 525,337 441,386",light)}${rect(398,366,20,40,dark)}${machine(665,446,.82,false)}${ore}${frontTrees}${p("48,536 200,515 359,537 501,521 674,542 820,519 1024,541 1024,556 48,556",dark,'opacity=".45"')}${text(72,150,"01 / STARTER TERRACE",17,dark,"700")}${text(72,174,"Same camera • ore left • shelter center • smelter right",12,dark)}<g fill="#111a1b" opacity=".88">${rect(64,495,262,46,"#111a1b",'rx="4"')}${rect(731,495,270,46,"#111a1b",'rx="4"')}</g>${text(76,514,"01  DEPOSIT / OPEN PATH",13,"#f6f1df","700")}${text(76,532,"No contested source required",12,"#aebcb4")}${text(743,514,"02  WORKSHOP / SERVICE SIDE",13,"#f6f1df","700")}${text(743,532,"Landmark is optional",12,"#aebcb4")}</g>${rect(1044,120,508,436,"#1e292a",'rx="7"')}${text(1068,153,"02 / PLAYER &amp; LANDMARK",18,light,"700").replace("&amp;amp;","&amp;")}${line(1071,474,1290,474,"#758681",1)}${player(1175,474,1.43)}${line(1084,202,1084,474,"#a0aaa0",1)}${line(1076,202,1092,202,"#a0aaa0",2)}${line(1076,474,1092,474,"#a0aaa0",2)}${text(1092,219,"1.75 m",12,light)}${landmark(1357,456,1.45)}${text(1068,509,v.detail,14,"#d3d8ce")}${text(1308,533,v.poi,14,accent,"700")}${rect(48,576,976,314,"#1e292a",'rx="7"')}${text(72,609,"03 / MACHINE LANGUAGE",18,light,"700")}${text(72,634,v.machine,14,"#aebcb4")}${machine(129,799,1.48,false)}${machine(613,799,1.48,true)}${line(102,813,396,813,"#758681",1)}${line(586,813,880,813,"#758681",1)}${text(101,840,"STARTER SMELTER",17,"#e8eadf","700")}${text(585,840,"ADVANCED PRECISION CELL",17,"#e8eadf","700")}${text(101,863,"Left input · right output · heat state",13,"#aebcb4")}${text(585,863,"Same ports · enclosed service panel",13,"#aebcb4")}${rect(1044,576,508,314,"#172024",'rx="7"')}${text(1068,609,"04 / NIGHT &amp; FAULT READABILITY",18,light,"700").replace("&amp;amp;","&amp;")}<circle cx="1311" cy="735" r="110" fill="${accent}" opacity=".08"/><circle cx="1311" cy="735" r="75" fill="${accent}" opacity=".09"/>${machine(1115,793,1.25,true,true)}<path d="M1440 676l32 56h-64z" fill="${accent}" stroke="#f4ebd5" stroke-width="2"/>${text(1435,716,"!",26,dark,"700")}${text(1380,761,"BLOCKED",14,"#f6f1df","700")}${text(1068,852,"Shape + label + port cue; not color alone",14,"#c8d0c4")}${text(48,930,v.motif,17,light,"700")}${[dark,mid,accent,light].map((c,i)=>rect(48+i*64,944,58,22,c,'rx="2" stroke="#70807a"')).join("")}${text(320,961,"Original editable vector study / common geometry / no faction gate",13,"#9daaa6")}${text(1257,961,"WF · PF-03 · "+id+" / v0.1",15,accent,"700")}</svg>\n`;
}
function wav(v){
 const rate=22050,n=rate*10,pcm=new Float64Array(n);let seed=v.seed>>>0,low=0,slow=0;const tau=2*Math.PI;
 const rand=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296*2-1};
 for(let i=0;i<n;i++){
  const t=i/rate,r=rand();low+=.026*(r-low);slow+=.0007*(r-slow);
  const fade=Math.min(1,t/.35,(10-t)/.45),pulse=(start,len)=>{const u=t-start;return u<0||u>len?0:Math.min(1,u/.025)*Math.exp(-u/(len*.23))};
  let a=0;
  if(v.id==="A"){a=.22*low*(.65+.35*Math.sin(tau*.17*t))+.14*slow;for(const start of [1.25,3.5,5.5,7.25,8.5]){let e=pulse(start,1.0),u=t-start;a+=e*(.10*Math.sin(tau*117*u)+.045*Math.sin(tau*271*u)+.024*Math.sin(tau*(530*u+5*u*u)))}}
  if(v.id==="B"){a=.10*low+.04*Math.sin(tau*55*t)*(.6+.4*Math.sin(tau*.36*t));for(const [start,f] of [[.9,330],[2.1,495],[3.5,330],[4.1,412.5],[5.9,495],[7.25,330],[8.15,412.5]]){let e=pulse(start,.48);a+=e*(.09*Math.sin(tau*f*(t-start))+.035*Math.sin(tau*(f*2.01)*(t-start)))}}
  if(v.id==="C"){a=.23*low*(.8+.2*Math.sin(tau*.29*t))+.17*slow+.038*Math.sin(tau*49*t)*(.7+.3*Math.sin(tau*.25*t));for(const start of [1.4,2.8,4.9,7.1,8.6]){let u=t-start,e=pulse(start,.52);a+=e*(.06*Math.sin(tau*(650*u+230*u*u))+.025*Math.sin(tau*(980*u-200*u*u)))}}
  pcm[i]=a*fade;
 }
 let energy=0;for(const x of pcm)energy+=x*x;const scale=.064/Math.sqrt(energy/n);
 const bytes=new Uint8Array(44+n*2),dv=new DataView(bytes.buffer);const str=(at,s)=>{for(let i=0;i<s.length;i++)bytes[at+i]=s.charCodeAt(i)};
 str(0,"RIFF");dv.setUint32(4,36+n*2,true);str(8,"WAVE");str(12,"fmt ");dv.setUint32(16,16,true);dv.setUint16(20,1,true);dv.setUint16(22,1,true);dv.setUint32(24,rate,true);dv.setUint32(28,rate*2,true);dv.setUint16(32,2,true);dv.setUint16(34,16,true);str(36,"data");dv.setUint32(40,n*2,true);
 let peak=0,sum=0,clips=0;for(let i=0;i<n;i++){let t=i/rate,u=t-6.25,env=u>=0&&u<.45?Math.sin(Math.PI*u/.45)**2:0;const x=pcm[i]*scale+.18*env*(Math.sin(tau*880*u)+.35*Math.sin(tau*1320*u));peak=Math.max(peak,Math.abs(x));if(Math.abs(x)>=1)clips++;const q=Math.round(Math.max(-1,Math.min(1,x))*32767);dv.setInt16(44+2*i,q,true);sum+=(q/32767)**2;}
 if(clips||peak>.708||dv.getUint32(40,true)!==n*2||bytes.length!==44+n*2)throw Error("audio verification failed");
 return {bytes,metrics:{rate,channels:1,bits:16,samples:n,seconds:n/rate,bytes:bytes.length,peak_dbfs:Number((20*Math.log10(peak)).toFixed(2)),rms_dbfs:Number((10*Math.log10(sum/n)).toFixed(2)),clips,warning_start:6.25}};
}
const dest=process.argv[2]??path.dirname(fileURLToPath(import.meta.url));
fs.mkdirSync(dest,{recursive:true});
for(const v of variants){const audio=wav(v);fs.writeFileSync(path.join(dest,v.id+'.svg'),board(v));fs.writeFileSync(path.join(dest,v.id+'.wav'),audio.bytes);console.log(v.id,JSON.stringify(audio.metrics));}
