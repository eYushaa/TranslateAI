// Tüm pencerelerin ortak yardımcıları.
export const invoke = window.__TAURI__.core.invoke;
const self = window.__TAURI__.webviewWindow.getCurrentWebviewWindow();
/** Yalnızca bu pencereye (ve herkese) gönderilen olaylar. */
export const on = (name, fn) => self.listen(name, (e) => fn(e.payload));

export let app = {};
export const T = (key, vars = {}) =>
  Object.entries(vars).reduce((s, [k, v]) => s.replaceAll(`{${k}}`, v), app.text?.[key] ?? key);

export function use(data) {
  app = data;
  const root = document.documentElement;
  root.lang = data.lang;
  root.dir = ["ar", "he"].includes(data.lang) ? "rtl" : "ltr";
  theme();
}
const dark = matchMedia("(prefers-color-scheme: dark)");
function theme() {
  const t = app.settings?.general.theme;
  document.documentElement.dataset.theme = t === "light" || t === "dark" ? t : dark.matches ? "dark" : "light";
}
dark.addEventListener("change", theme);
export const boot = async () => use(await invoke("boot"));
// Dil veya tema ana pencerede değişince diğer pencereler de uyar.
on("settings", boot);

/** h("div.cls", {onclick}, ...çocuklar) — metin her zaman düz metin olarak eklenir. */
export function h(spec, props, ...kids) {
  if (props == null || typeof props !== "object" || props instanceof Node || Array.isArray(props)) [kids, props] = [[props, ...kids], {}];
  const [tag, ...cls] = spec.split(".");
  const el = document.createElement(tag || "div");
  if (cls.length) el.className = cls.join(" ");
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    if (k.startsWith("on") || k in el && k !== "list") el[k] = v;
    else el.setAttribute(k, v === true ? "" : v);
  }
  el.append(...kids.flat(3).filter((x) => x != null && x !== false));
  return el;
}

const ICONS = {
  home: "M4 5h9M8.5 3v2c0 4-2 7-5 8.5M5.5 8.5C6.5 11 9 13 11.5 13.8M12 21l4.5-10L21 21M13.6 17.5h5.8",
  mic: "M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3",
  globe: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3.6 6 3.6 9s-.6 6-3.6 9c-3-3-3.6-6-3.6-9S9 6 12 3z",
  chip: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
  scan: "M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M8 10h8M8 14h5",
  keys: "M3 7a1 1 0 0 1 1-1h16a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1zM7 10h.01M11 10h.01M15 10h.01M7 14h10",
  clock: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3.5 2",
  gear: "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4zM9 14.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4z",
  pen: "M4 20l1-4L16 5l3 3L8 19zM14 7l3 3", check: "M5 12.5l4.5 4.5L19 7.5", copy: "M9 9h10v11H9zM5 15V4h10",
  close: "M6 6l12 12M18 6L6 18", min: "M5 12h14", max: "M6 6h12v12H6z", alert: "M12 4l9 16H3zM12 10v4M12 17h.01",
  info: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 11v5M12 8h.01", undo: "M9 7L4 12l5 5M4 12h10a6 6 0 0 1 6 6",
  trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13", send: "M4 12l16-8-6 16-3-7z", stop: "M7 7h10v10H7z",
};
export function icon(name) {
  const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  s.setAttribute("viewBox", "0 0 24 24");
  s.setAttribute("class", "i");
  s.setAttribute("aria-hidden", "true");
  const p = document.createElementNS(s.namespaceURI, "path");
  p.setAttribute("d", ICONS[name]);
  s.append(p);
  return s;
}

/** Pencereyi içeriğin yüksekliğine uydurur. */
export function autoFit(el, margin) {
  new ResizeObserver(() => invoke("fit", { height: el.offsetHeight + margin * 2 })).observe(el);
}
export const hide = () => invoke("window_do", { action: "hide" });

/** İlk içeriği alır, sonrakileri dinler. */
export async function onData(fn) {
  await on("data", fn);
  await boot();
  const first = await invoke("payload");
  if (first != null) fn(first);
}
