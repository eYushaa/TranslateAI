import { T, autoFit, h, hide, icon, invoke, onData } from "./common.js";

const card = h("div.card.popup");
document.body.append(card);
let timer = 0, seq = 0;

onData((p) => {
  if (!p || p.seq <= seq) return;
  seq = p.seq;
  clearInterval(timer);
  const copy = h("button.btn.primary", { onclick: async () => {
    await invoke("copy_text", { text: p.text });
    copy.replaceChildren(icon("check"), T("copied"));
  } }, icon("copy"), T("copy"));
  card.replaceChildren(
    h("header", h("strong", p.target), h("span", p.provider), h("button.ib", { onclick: hide, "aria-label": T("popup_btn_dismiss") }, icon("close"))),
    h("div.out", { dir: p.rtl ? "rtl" : "ltr" }, p.text, p.live ? h("i.caret") : null),
    h("footer", h("div.src", { dir: "auto" }, p.original), p.live ? null : copy),
  );
  if (p.live) return; // yazılırken kapanma süresi başlamaz
  // Okunmadıysa 20 saniye, üzerinden ayrılınca 8 saniye sonra kapanır.
  let left = 20;
  timer = setInterval(async () => {
    if (await invoke("hovered")) left = 8;
    else if (--left <= 0) {
      clearInterval(timer);
      hide();
    }
  }, 1000);
});
document.addEventListener("keydown", (e) => e.key === "Escape" && hide());
autoFit(card, 6);
