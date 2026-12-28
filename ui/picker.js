import { T, app, h, hide, invoke, onData } from "./common.js";

const list = h("ul", { role: "listbox" });
const input = h("input", { type: "text", spellcheck: false, oninput: () => render(0) });
const foot = h("footer");
document.body.append(h("div.card.picker", input, list, foot));
let shown = [];
let at = 0;

const fold = (s) => s.toLocaleLowerCase("tr").normalize("NFKD").replace(/\p{M}/gu, "").replaceAll("ı", "i");

function render(select = at) {
  const { alt_b_target, preferred_target, recent_targets } = app.settings.languages;
  const current = alt_b_target || preferred_target;
  const q = fold(input.value.trim());
  const rank = (code) => (recent_targets.includes(code) ? recent_targets.indexOf(code) : 99);
  shown = app.languages
    .filter(([code, , , words]) => !q || code.toLowerCase().startsWith(q) || fold(words).split(/[\s()]+/).some((w) => w.startsWith(q)))
    .sort((a, b) => rank(a[0]) - rank(b[0]));
  at = Math.max(0, Math.min(select, shown.length - 1));
  list.replaceChildren(...shown.map(([code, name], i) =>
    h("li", { role: "option", "aria-selected": String(i === at), onclick: () => choose(code) }, h("span", name),
      code === current ? h("i.tag", { style: "font-style:normal" }, T("picker_active")) : null, h("kbd", code))));
  list.children[at]?.scrollIntoView({ block: "nearest" });
}
const choose = (code) => code && invoke("pick_language", { code });

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") hide();
  else if (e.key === "Enter") choose(shown[at]?.[0]);
  else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    render(at + (e.key === "ArrowDown" ? 1 : -1));
  }
});
window.addEventListener("blur", hide);
function open() {
  input.value = "";
  input.placeholder = T("picker_search");
  foot.textContent = T("picker_hint");
  render(0);
  input.focus();
}
window.addEventListener("focus", () => app.languages && open());
onData(open).then(open);
