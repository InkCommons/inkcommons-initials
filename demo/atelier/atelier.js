"use strict";

const byId=id=>document.getElementById(id);
const bytes=enc=>Uint8Array.from(atob(enc),c=>c.charCodeAt(0));
const utf8=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
wasm_bindgen.initSync({module:bytes(binaire)});
const sampleXml=utf8.decode(bytes(exemple));
const sheet=byId("sheet"), ctx=sheet.getContext("2d");
const strokes=[];
let mode="sample", imported="", filename="", active=null, origin, pending=0;

function captured(){
  if(!strokes.length) return "";
  const channels=["X","Y","T","F","OTx","OTy"].map(key=>{
    const unit=key==="T"?' units="ms"':key.startsWith("OT")?' units="deg"':"";
    return '<channel name="'+key+'" type="decimal"'+unit+'/>';
  });
  const traces=strokes.map((s,i)=>'<trace xml:id="t'+i+'">'+s.map(p=>p.join(" ")).join(", ")+"</trace>");
  return ['<?xml version="1.0" encoding="UTF-8"?>','<ink xmlns="http://www.w3.org/2003/InkML">',
    "<traceFormat>",...channels,"</traceFormat>",...traces,"</ink>",""].join("\n");
}

function url(id,data,type,name){
  const node=byId(id), attr=name?"href":"src";
  if(node.hasAttribute(attr))URL.revokeObjectURL(node.getAttribute(attr));
  if(!data){node.removeAttribute(attr);return;}
  node.setAttribute(attr,URL.createObjectURL(new Blob([data],{type})));
  if(name)node.download=name;
}

function status(text,error=false){
  byId("status").classList.toggle("error",error);
  byId("status").textContent=text;
}

function render(){
  const width=+byId("width").value, radius=+byId("radius").value, tolerance=+byId("tolerance").value;
  for(const [id,value] of [["w",width],["r",radius],["t",tolerance]])byId(id).value=value.toLocaleString("fr");
  const drawing=mode==="draw";
  const xml=drawing?captured():mode==="sample"?sampleXml:imported;
  const name=drawing?"ornement":mode==="sample"?"volute":filename;
  byId("hint").hidden=!drawing||!!xml;
  byId("undo").disabled=!drawing||!strokes.length||!!active;
  byId("count").textContent="";
  url("ink",xml,"application/inkml+xml",name+".inkml");
  for(const id of ["raw","clean"])url(id,null);
  url("svg",null,null,"vide");
  if(!xml){status("Un levé termine le trait. Chaque nouveau trait reste indépendant.");return;}
  const Nib=wasm_bindgen.Nib;
  const pen=[()=>Nib.pointed(width/10,width),()=>Nib.broad(width,width/8,30),()=>Nib.brush(width,0.12)][byId("tool").selectedIndex]();
  try{
    const raw=pen.regularized(xml,radius,0);
    const clean=tolerance?pen.regularized(xml,radius,tolerance):raw;
    // Le même repère sert aux deux aperçus. Les fichiers téléchargés restent intacts.
    const box=mode==="import"?raw.match(/viewBox="([^"]+)"/)[1]:"0 0 640 420";
    const preview=svg=>svg.replace(/width="512" height="512" viewBox="[^"]+"/,
      'width="640" height="420" viewBox="'+box+'"');
    url("raw",preview(raw),"image/svg+xml");
    url("clean",preview(clean),"image/svg+xml");
    url("svg",clean,"image/svg+xml",name+".svg");
    const count=clean.match(/data-traces="([^"]+)"/)[1].split(" ").length;
    byId("count").textContent=count+" trait"+(count>1?"s":"");
    status(mode==="sample"?"Volute simulée · Choisissez Dessiner pour essayer votre geste.":
      drawing?"Levez la plume pour comparer les deux tracés.":name+".inkml · Fichier original conservé.");
  }catch(error){status(String(error),true);}
  finally{pen.free();}
}

function choose(id){
  mode=id;
  for(const key of ["sample","draw","import"])byId(key).setAttribute("aria-pressed",id===key);
  sheet.hidden=id!=="draw";
  render();
}

function point(e){
  const rect=sheet.getBoundingClientRect();
  const x=(e.clientX-rect.left)*640/rect.width,y=(e.clientY-rect.top)*420/rect.height;
  const p=[x,y,e.timeStamp-origin,e.pressure,e.tiltX||0,e.tiltY||0];
  const last=strokes.at(-1).at(-1);
  if(last && last.every((v,i)=>v===p[i]))return;
  strokes.at(-1).push(p);
  ctx.strokeStyle="#a83221";
  ctx.lineWidth=4;
  ctx.lineCap="round";
  ctx.beginPath();
  ctx.moveTo(last?last[0]*2:x*2,last?last[1]*2:y*2);
  ctx.lineTo(x*2,y*2);
  ctx.stroke();
}

sheet.onpointerdown=e=>{
  if(active!==null||e.button!==0)return;
  sheet.setPointerCapture(e.pointerId);
  active=e.pointerId;
  if(!strokes.length)origin=e.timeStamp;
  strokes.push([]);
  byId("hint").hidden=true;
  byId("undo").disabled=true;
  point(e);
};
sheet.onpointermove=e=>{
  if(e.pointerId!==active)return;
  const events=e.getCoalescedEvents?.();
  for(const event of events?.length?events:[e])point(event);
};
function finish(e){
  if(e.pointerId!==active)return;
  // La pression nulle du pointerup ne correspond plus à un contact.
  active=null;
  ctx.clearRect(0,0,sheet.width,sheet.height);
  render();
}
sheet.onlostpointercapture=sheet.onpointercancel=sheet.onpointerup=finish;
byId("undo").onclick=()=>{if(mode==="draw"&&active===null){strokes.pop();render();}};
byId("draw").onclick=()=>choose("draw");
byId("sample").onclick=()=>choose("sample");
byId("import").onclick=()=>byId("file").click();
byId("file").onchange=async e=>{
  const file=e.target.files[0];
  if(!file)return;
  e.target.value="";
  try{
    imported=utf8.decode(await file.arrayBuffer());
    filename=file.name.replace(/\.(inkml|xml)$/i,"")||"ornement";
    choose("import");
  }catch{status("Lecture impossible. Fournissez un fichier InkML en UTF-8.",true);}
};
for(const id of ["radius","width","tolerance","tool"])byId(id).oninput=()=>{
  cancelAnimationFrame(pending);
  pending=requestAnimationFrame(render);
};
choose("sample");
