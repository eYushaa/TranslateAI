import { T, app, autoFit, h, hide, icon, invoke, on, onData } from "./common.js";

const bars = [0.55, 0.85, 1, 0.8, 0.5].map(() => h("i"));
const wave = h("div.wave", bars);
const state = h("span.state");
const langs = h("span");
const place = h("span.tag");
const heard = h("div.heard");
const live = h("div.live");
const warn = h("div.warn", { hidden: true });
const act = (name, ic, key) => h("button.ib", { title: T(key), "aria-label": T(key), onclick: () => invoke("dictation_command", { name }) }, icon(ic));
const buttons = h("div", { style: "display:flex" });
const card = h("div.card.hud", h("header", wave, state, langs, h("span.grow"), place, buttons), heard, live, warn);
document.body.append(card);

let intro = {};
let closing = 0;
const WEIGHT = [0.55, 0.85, 1, 0.8, 0.5];

function open(data) {
  clearTimeout(closing);
  intro = data;
  langs.textContent = data.translate ? `${data.source} → ${data.target}` : data.source;
  live.dir = data.rtl ? "rtl" : "ltr";
  buttons.replaceChildren(act("undo", "undo", "cmd_undo"), act("delete", "trash", "cmd_delete_sentence"), act("copy", "copy", "cmd_copy"), act("stop", "stop", "cmd_stop"));
  if (data.view) view(data.view);
  else {
    state.textContent = T("dict_phase_loading");
    place.hidden = warn.hidden = true;
    heard.replaceChildren();
    live.replaceChildren();
  }
}

function view(v) {
  state.textContent = v.command ? `✓ ${T(`dict_did_${v.command}`)}` : T(`dict_phase_${v.phase}`);
  wave.classList.toggle("idle", v.phase !== "hearing");
  place.hidden = false;
  place.className = v.attached ? "tag" : "tag warn";
  place.textContent = v.attached ? v.app : T("dict_panel_only");
  heard.replaceChildren(h("span", h("bdi", v.heard || (v.pieces.length ? "" : T("dict_hint", { hotkey: app.settings.hotkeys.alt_d })))));
  heard.hidden = !intro.translate && v.pieces.length > 0;
  const text = h("div", v.pieces.map((p) => (p.changed ? [h("mark", p.text.trim()), p.text.endsWith(" ") ? " " : ""] : p.text)));
  if (v.phase === "hearing") text.append(h("span.caret"));
  live.replaceChildren(text);
  warn.hidden = !v.message;
  warn.textContent = v.message ?? "";
}

on("view", view);
on("level", (level) => bars.forEach((b, i) => (b.style.transform = `scaleY(${Math.max(0.16, level * WEIGHT[i] * (0.8 + Math.random() * 0.2))})`)));
on("closed", () => {
  bars.forEach((b) => (b.style.transform = ""));
  closing = setTimeout(hide, 1100);
});
autoFit(card, 6);
onData(open);
