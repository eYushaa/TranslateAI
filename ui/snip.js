import { T, boot, h, invoke } from "./common.js";

const box = h("div.sel-box", { hidden: true });
const tip = h("div.snip-tip");
document.body.append(box, tip);
let from = null;
const rect = (e) => ({ x: Math.min(from.x, e.clientX), y: Math.min(from.y, e.clientY), w: Math.abs(e.clientX - from.x), h: Math.abs(e.clientY - from.y) });

document.addEventListener("pointerdown", (e) => {
  if (e.button !== 0) return invoke("snip_cancel");
  document.body.setPointerCapture(e.pointerId);
  from = { x: e.clientX, y: e.clientY };
  tip.hidden = true;
});
document.addEventListener("pointermove", (e) => {
  if (!from) return;
  const r = rect(e);
  document.body.classList.add("sel");
  box.hidden = false;
  Object.assign(box.style, { left: `${r.x}px`, top: `${r.y}px`, width: `${r.w}px`, height: `${r.h}px` });
});
document.addEventListener("pointerup", (e) => {
  if (!from) return;
  const r = rect(e);
  if (r.w < 6 || r.h < 6) return invoke("snip_cancel");
  const k = devicePixelRatio;
  invoke("snip_done", { x: r.x * k, y: r.y * k, w: r.w * k, h: r.h * k });
});
document.addEventListener("contextmenu", (e) => e.preventDefault());
document.addEventListener("keydown", (e) => e.key === "Escape" && invoke("snip_cancel"));
boot().then(() => (tip.textContent = T("snip_tip")));
