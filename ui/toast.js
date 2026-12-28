import { autoFit, h, hide, icon, invoke, onData } from "./common.js";

const card = h("div.card.toast", { role: "status" });
document.body.append(card);
let timer = 0;

onData(({ tone, title, body }) => {
  card.className = `card toast ${tone}`;
  const sign = tone === "busy" ? h("span.spin") : icon({ done: "check", error: "alert", info: "info" }[tone]);
  card.replaceChildren(sign, h("div", h("strong", title), h("p", body)), h("button.ib", { onclick: hide }, icon("close")));
  clearInterval(timer);
  let left = { busy: 90, error: 8, info: 4, done: 3 }[tone];
  timer = setInterval(async () => {
    if (await invoke("hovered")) return;
    if (--left <= 0) {
      clearInterval(timer);
      hide();
    }
  }, 1000);
});
autoFit(card, 8);
