"use strict";

const byId = id => document.getElementById(id);
const canvas = byId("canvas"), ctx = canvas.getContext("2d");
const position = byId("position"), play = byId("play"), pen = byId("pen");
const ink = "#203e69", red = "#b23522";
let index = 0, time = 0, end = 0, strokes = [], outline, animation, previous;
const buttons = lombardes.map(({letter}, i) => {
  const button = document.createElement("button");
  button.setAttribute("aria-label", letter);
  button.title = letter;
  button.addEventListener("click", () => select(i, true));
  byId("grid").append(button);
  return button;
});

function shape(d) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 160" aria-hidden="true"><path d="${d}"/></svg>`;
}

function link(id, data, mime, filename) {
  const a = byId(id);
  if (a.href) URL.revokeObjectURL(a.href);
  a.href = URL.createObjectURL(new Blob([data], {type:mime}));
  a.download = filename;
}

function changePen() {
  const tool = pen.selectedIndex;
  buttons.forEach((b, i) => { b.innerHTML = shape(lombardes[i].paths[tool]); });
  const item = lombardes[index];
  outline = new Path2D(item.paths[tool]);
  const svg = shape(item.paths[tool]).replace('aria-hidden="true"', `width="400" height="400" fill="${ink}"`);
  link("svg", svg, "image/svg+xml", item.letter + ".svg");
  paint();
}

function select(i, start) {
  pause();
  index = (i + lombardes.length) % lombardes.length;
  const item = lombardes[index];
  const xml = new DOMParser().parseFromString(item.ink, "application/xml");
  // L’export du moteur contient les canaux X Y T F, dans cet ordre.
  strokes = [...xml.getElementsByTagNameNS("*", "trace")].map(node => {
    let last, length = 0;
    const points = node.textContent.split(",").map(row => {
      const [x,y,t,p] = row.trim().split(/\s+/).map(Number);
      if (last) length += Math.hypot(x-last.x, y-last.y);
      last = {x,y,t,p,length};
      return last;
    });
    for (const point of points) point.u = length ? point.length / length : .5;
    return points;
  });
  end = strokes.at(-1).at(-1).t;
  time = start ? 0 : end;
  position.max = end;
  buttons.forEach((b,j) => b.setAttribute("aria-pressed", j === index));
  byId("name").textContent = "Lettre " + item.letter;
  byId("number").textContent = String(index+1).padStart(2,"0") + " / 26";
  canvas.setAttribute("aria-label", "Tracé de la capitale " + item.letter);
  byId("source").textContent = item.source === "goudy-1921"
    ? "Frederic Goudy, 1921" : "Freeman Delamotte, planche 12, 1862";
  link("ink", item.ink, "application/inkml+xml", item.letter + ".inkml");
  changePen();
  if (start) run();
}

// Révélation progressive par empreintes sur le contour exact calculé en Rust.
// Les positions intermédiaires ne servent qu’à l’aperçu en cours de lecture.
function stamp({x,y,p,u}) {
  if (pen.selectedIndex === 1) {
    ctx.save();
    ctx.translate(x,y);
    ctx.rotate(-Math.PI/6);
    ctx.fillRect(-6.5,-1,13,2);
    ctx.restore();
  } else {
    const radius = pen.selectedIndex === 0 ? .7 + p*8.3 : 9.5*p*Math.min(1,u/.13,(1-u)/.13);
    ctx.beginPath();
    ctx.arc(x,y,radius,0,Math.PI*2);
    ctx.fill();
  }
}

function paint() {
  ctx.setTransform(5,0,0,5,0,0);
  ctx.clearRect(0,0,160,160);
  ctx.fillStyle = "#e1d8be";
  for (const y of [28,128]) ctx.fillRect(0,y,160,.28);
  ctx.fillStyle = time >= end ? ink : "#e4e0d6";
  ctx.fill(outline);
  let count = strokes.length, tip;
  if (time < end) {
    ctx.save();
    ctx.clip(outline);
    ctx.fillStyle = ink;
    for (const [i, stroke] of strokes.entries()) {
      if (stroke[0].t > time) break;
      count = i+1;
      let a = stroke[0];
      stamp(a);
      for (let k=1; k<stroke.length && time > a.t; k++) {
        const b = stroke[k];
        const fraction = Math.min(1, (time-a.t)/(b.t-a.t));
        const steps = Math.max(1, Math.ceil(Math.hypot(a.x-b.x, a.y-b.y)*fraction*3));
        for (let j=1; j<=steps; j++) {
          const mix = key => a[key]+(b[key]-a[key])*fraction*j/steps;
          tip = {x:mix("x"), y:mix("y"), p:mix("p"), u:mix("u")};
          stamp(tip);
        }
        a = b;
      }
      if (time === stroke[0].t) tip = stroke[0];
      if (time > stroke.at(-1).t) tip = null;
    }
    ctx.restore();
    if (tip) {
      ctx.fillStyle = red;
      ctx.strokeStyle = "#fffbef";
      ctx.lineWidth = .8;
      ctx.beginPath();
      ctx.arc(tip.x,tip.y,2.4,0,Math.PI*2);
      ctx.fill();
      ctx.stroke();
    }
  }
  position.value = time;
  byId("status").textContent = time >= end ? `${count} traits · terminé` :
    tip ? `Trait ${count} sur ${strokes.length}` : "Plume levée";
  const seconds = ms => (ms/1000).toFixed(2).replace(".",",");
  byId("clock").textContent = seconds(time) + " / " + seconds(end) + " s";
  play.textContent = animation ? "Pause" : time >= end ? "Rejouer" : "Lire";
}

function pause() {
  cancelAnimationFrame(animation);
  animation = null;
}

function frame(now) {
  time = Math.min(end, time + Math.max(0, now-previous)*Number(byId("speed").value));
  previous = now;
  if (time >= end) {
    pause();
    if (byId("auto").checked && index < 25) return select(index+1, true);
  } else animation = requestAnimationFrame(frame);
  paint();
}

function run() {
  if (time >= end) time = 0;
  previous = performance.now();
  animation = requestAnimationFrame(frame);
  paint();
}

play.onclick = () => {
  if (animation) { pause(); paint(); } else run();
};
position.oninput = () => { pause(); time = Number(position.value); paint(); };
pen.onchange = changePen;
byId("prev").onclick = () => select(index-1,true);
byId("next").onclick = () => select(index+1,true);
document.addEventListener("keydown", event => {
  if (event.ctrlKey || event.altKey || event.metaKey || event.target.matches("input,select")) return;
  if (/^[a-z]$/i.test(event.key)) select(event.key.toUpperCase().charCodeAt(0)-65,true);
  if (event.key === "ArrowRight") select(index+1,true);
  if (event.key === "ArrowLeft") select(index-1,true);
});
select(0,false);
