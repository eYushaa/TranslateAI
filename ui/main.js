import { T, app, boot, h, icon, invoke, on, use } from "./common.js";

const PAGES = [["home", "home"], ["dictation", "mic"], ["languages", "globe"], ["providers", "chip"], ["ocr", "scan"], ["hotkeys", "keys"], ["history", "clock"], ["general", "gear"]];
let page = "home";
let saving = 0;
let engine = { list: [], inUse: "" };
const draft = { text: "", out: "", info: "" };
const root = h("div.shell");
const toast = h("div.saved", { role: "status" });
document.body.append(root, toast);
const S = () => app.settings;

function say(text, bad = false) {
  toast.textContent = text;
  toast.className = `saved on${bad ? " bad" : ""}`;
  clearTimeout(say.t);
  say.t = setTimeout(() => toast.classList.remove("on"), bad ? 5000 : 1300);
}

/** Tek bir ayarı hemen kaydeder: save("dictation.verify", true) */
async function save(path, value, redraw = false) {
  const patch = path.split(".").reduceRight((v, k) => ({ [k]: v }), value);
  saving++;
  try {
    use(await invoke("save", { patch }));
    say(T("saved"));
  } catch (e) {
    say(String(e), true);
  } finally {
    setTimeout(() => saving--, 300);
  }
  if (redraw) draw();
  if (path.startsWith("providers")) refreshEngine();
}
const read = (path) => path.split(".").reduce((o, k) => o[k], S());

// ---- yapı taşları ------------------------------------------------------------------

const row = (label, hint, ...control) => h("div.row", h("div.t", label, hint ? h("small", hint) : null), h("div.c", control));
const toggle = (path, label, hint, redraw) =>
  h("label.row", h("div.t", label, hint ? h("small", hint) : null),
    h("input.switch", { type: "checkbox", role: "switch", checked: read(path), onchange: (e) => save(path, e.target.checked, redraw) }));
const select = (value, options, onchange, label) =>
  h("select.field", { "aria-label": label ?? "", onchange: (e) => onchange(e.target.value) }, options.map(([v, name]) => h("option", { value: v, selected: v === value }, name)));
const pickRow = (path, label, hint, options, redraw) => row(label, hint, select(read(path), options, (v) => save(path, v, redraw), label));
const segment = (path, options, after) =>
  h("div.seg", options.map(([v, name]) => h("button", { "aria-pressed": String(read(path) === v), onclick: () => save(path, v, true).then(after) }, name)));
const langs = (...first) => [...first, ...app.languages.map(([c, name]) => [c, name])];
const nameOf = (code) => app.languages.find(([c]) => c === code)?.[1] ?? code;
const input = (path, props = {}) => h("input.field", { type: "text", spellcheck: false, value: read(path), onchange: (e) => save(path, e.target.value.trim()), ...props });
const btn = (cls, ic, label, onclick) => h(`button.btn${cls}`, { onclick }, ic ? icon(ic) : null, label);
const head = (title, lead) => [h("h1", T(title)), lead ? h("p.lead", T(lead)) : null];
const size = (b) => (b > 1e9 ? `${(b / 1e9).toFixed(1)} GB` : `${Math.round(b / 1e6)} MB`);

/** Asıl işi yapıp düğmeyi bu sırada kilitler. */
async function during(button, work) {
  button.disabled = true;
  try {
    return await work();
  } finally {
    button.disabled = false;
  }
}

// ---- sayfalar ------------------------------------------------------------------------

const views = {
  home() {
    const { languages: l, hotkeys: k } = S();
    const target = l.alt_b_target || l.preferred_target;
    const out = h("div.out", { "data-empty": T("home_out"), dir: "auto" }, draft.out);
    const info = h("span", draft.info);
    const area = h("textarea", { placeholder: T("home_in"), dir: "auto", value: draft.text, oninput: (e) => (draft.text = e.target.value) });
    const go = btn(".primary", null, T("translate"), () => during(go, async () => {
      if (!area.value.trim()) return area.focus();
      info.textContent = T("notify_translating_title");
      try {
        const r = await invoke("translate", { text: area.value, target: S().languages.alt_b_target || S().languages.preferred_target });
        [draft.out, draft.info] = [r.text, `${r.provider}${r.cached ? T("notify_from_cache") : ""}`];
      } catch (e) {
        [draft.out, draft.info] = ["", ""];
        say(String(e), true);
      }
      out.textContent = draft.out;
      info.textContent = draft.info;
    }));
    area.onkeydown = (e) => e.key === "Enter" && e.ctrlKey && go.click();
    const copy = h("button.ib", { title: T("copy"), "aria-label": T("copy"), onclick: () => draft.out && invoke("copy_text", { text: draft.out }).then(() => say(T("copied"))) }, icon("copy"));
    const act = (name, ic, label) => h("button", { onclick: () => invoke("perform", { action: name }) }, icon(ic), h("span", T(label)), h("kbd", k[name]));
    const tip = (name, ic, label) => h("div", icon(ic), h("span", T(label)), h("kbd", k[name]));
    return h("div.page.wide",
      h("h1", T("home_title")),
      h("div.desk",
        h("div", h("header", T("auto_detect")), area, h("footer", h("kbd", "Ctrl+Enter"), go)),
        h("div", h("header", select(target, langs(), (v) => save("languages.alt_b_target", v), T("target_language")), copy), out, h("footer", info))),
      h("button.speak", { onclick: () => invoke("perform", { action: "alt_d" }) },
        h("div.mark", h("i"), h("i"), h("i"), h("i")), h("div", h("strong", T("home_speak")), h("span", T("home_speak_hint"))), h("span.grow"), h("kbd", k.alt_d)),
      h("h2", T("home_anywhere")),
      h("p.note", T("home_anywhere_hint")),
      h("div.acts", tip("alt_b", "globe", "hk_alt_b"), tip("alt_n", "info", "hk_alt_n"), tip("alt_v", "pen", "hk_alt_v"), tip("alt_c", "check", "hk_alt_c"),
        act("alt_o", "scan", "hk_alt_o"), act("alt_m", "globe", "hk_alt_m")));
  },

  dictation() {
    const d = S().dictation;
    const models = h("div");
    const mic = h("div.c");
    const commands = h("div.cmds");
    const spoken = d.source === "auto" || !d.source ? app.lang : d.source;
    drawModels(models, "whisper");
    invoke("microphones").then((list) => {
      const names = [["", T("mic_default")], ...list.map((n) => [n, n])];
      if (d.microphone && !list.includes(d.microphone)) names.push([d.microphone, d.microphone]);
      mic.replaceChildren(select(d.microphone, names, (v) => save("dictation.microphone", v), T("mic")));
    });
    invoke("voice_commands", { lang: spoken }).then((list) =>
      commands.replaceChildren(...list.map(([name, words]) => h("div", h("span", T(`cmd_${name}`)), h("b", words.map((w) => `“${w}”`).join("  "))))));
    const pause = h("span.note", T("seconds", { n: (d.pause_ms / 1000).toFixed(1) }));
    return h("div.page",
      head("page_dictation", "dict_lead"),
      h("div.tools", btn(".primary", "mic", T("home_speak"), () => invoke("perform", { action: "alt_d" })), h("kbd", { style: "align-self:center" }, S().hotkeys.alt_d)),
      h("h2", T("dict_model")), h("p.note", T("dict_model_hint")), models,
      h("h2", T("page_languages")),
      h("div.rows",
        toggle("dictation.translate", T("dict_translate"), T("dict_translate_hint"), true),
        pickRow("dictation.source", T("dict_source"), null, langs(["", T("dict_source_ui", { name: nameOf(app.lang) })], ["auto", T("auto_detect")]), true),
        d.translate ? pickRow("dictation.target", T("dict_target"), null, langs(["", T("same_as_alt_b")])) : null,
        d.translate ? toggle("dictation.verify", T("dict_verify"), T("dict_verify_hint")) : null),
      h("h2", T("dict_writing")),
      h("div.rows",
        toggle("dictation.type_live", T("dict_live"), T("dict_live_hint")),
        row(T("dict_pause"), T("dict_pause_hint"), h("input", { type: "range", min: 400, max: 1600, step: 100, value: d.pause_ms, "aria-label": T("dict_pause"),
          oninput: (e) => (pause.textContent = T("seconds", { n: (e.target.value / 1000).toFixed(1) })), onchange: (e) => save("dictation.pause_ms", Number(e.target.value)) }), pause),
        h("div.row", h("div.t", T("mic")), mic),
        toggle("dictation.use_gpu", T("dict_gpu"), T("dict_gpu_hint"))),
      h("h2", T("dict_commands")),
      h("div.rows",
        toggle("dictation.voice_commands", T("dict_commands_on"), T("dict_commands_hint"), true),
        d.voice_commands ? row(T("dict_send_key"), null, segment("dictation.send_key", [["enter", "Enter"], ["ctrl_enter", "Ctrl+Enter"]])) : null),
      d.voice_commands ? commands : null);
  },

  languages() {
    const l = S().languages;
    const area = h("textarea.field", { value: l.prompt || app.presets[0], "aria-label": T("prompt_title"), onchange: (e) => save("languages.prompt", e.target.value.trim() === app.presets[0].trim() ? "" : e.target.value.trim()) });
    const preset = app.presets.findIndex((p) => p === (l.prompt || app.presets[0]));
    const presets = select(String(preset), [["-1", T("preset_custom")], ...app.presets.slice(0, 5).map((_, i) => [String(i), T(`preset_${i}`)])], (v) => {
      if (v !== "-1") save("languages.prompt", v === "0" ? "" : app.presets[v], true);
    }, T("prompt_title"));
    const same = ["", T("use_primary_lang")];
    return h("div.page",
      head("page_languages", "languages_lead"),
      h("div.rows", { style: "margin-top:14px" },
        pickRow("languages.preferred_target", T("lbl_pref_lang"), T("lbl_pref_lang_tip"), langs()),
        pickRow("languages.alt_b_target", `${T("hk_alt_b")} (${S().hotkeys.alt_b})`, null, langs(same)),
        pickRow("languages.alt_n_target", `${T("hk_alt_n")} (${S().hotkeys.alt_n})`, null, langs(same)),
        toggle("general.auto_detect_source", T("chk_autodetect"), null, true),
        S().general.auto_detect_source ? null : pickRow("languages.source", T("lbl_src_lang"), null, langs(["auto", T("auto_detect")]))),
      h("h2", T("ctx_title")),
      h("div.rows",
        toggle("languages.context_enabled", T("ctx_on"), T("ctx_hint"), true),
        l.context_enabled ? row(T("ctx_count"), null,
          select(String(l.context_max_messages), [1, 2, 3, 5, 8, 10].map((n) => [String(n), String(n)]), (v) => save("languages.context_max_messages", Number(v))),
          btn("", null, T("ctx_clear"), () => invoke("context_clear").then(() => say(T("ctx_cleared"))))) : null),
      h("h2", T("prompt_title")), h("p.note", T("prompt_hint")),
      h("div.tools", { style: "margin-bottom:10px" }, presets), area);
  },

  providers() {
    const box = h("div");
    const paint = () => box.replaceChildren(...engine.list.map(providerCard));
    paint();
    refreshEngine().then(paint);
    const local = S().providers.active === "translateai";
    const models = h("div");
    if (local) drawModels(models, "llm");
    return h("div.page", head("page_providers", "providers_subtitle"), h("div", { style: "height:10px" }), box,
      h("div.rows", { style: "margin-top:18px" }, toggle("providers.auto_fallback", T("chk_fallback"), T("fallback_hint"))),
      local ? [h("h2", T("llm_title")), h("p.note", T("llm_hint")), models] : null);
  },

  ocr() {
    const packs = h("p.note");
    invoke("ocr_languages").then((l) => (packs.textContent = l.length ? T("ocr_installed_langs_detected", { langs: l.join(", ") }) : T("ocr_no_installed_langs")));
    const reader = h("div.rows");
    drawReader(reader);
    return h("div.page", head("page_ocr", "ocr_lead"),
      h("div.tools", btn(".primary", "scan", T("ocr_start"), () => invoke("perform", { action: "alt_o" })), h("kbd", { style: "align-self:center" }, S().hotkeys.alt_o)),
      h("div.rows", { style: "margin-top:14px" },
        pickRow("ocr.target_language", T("target_language"), null, langs(["", T("use_primary_lang")])),
        pickRow("ocr.engine", T("ocr_engine"), null, [["auto", T("ocr_auto")], ["windows", T("ocr_windows")], ["local", T("ocr_local")], ["gemini", "Gemini Vision"]], true),
        S().ocr.engine === "auto" ? toggle("ocr.fallback_to_ai", T("ocr_chk_fallback"), T("ocr_fallback_hint")) : null,
        toggle("ocr.copy_to_clipboard", T("ocr_chk_clipboard"))),
      h("h2", T("ocr_reader_title")), h("p.note", T("ocr_reader_hint")), reader,
      h("h2", T("ocr_installed_langs_title")), packs);
  },

  hotkeys() {
    const names = ["alt_b", "alt_n", "alt_d", "alt_o", "alt_m", "alt_v", "alt_c"];
    return h("div.page", head("page_hotkeys", "hotkeys_subtitle"),
      h("div.rows", { style: "margin-top:14px" },
        toggle("hotkeys.enabled", T("chk_hk_enabled")),
        names.map((n) => {
          const problem = app.hotkeys[n];
          return h("div.row", h("div.t", T(`hk_${n}`), problem ? h("small", { style: "color:var(--bad)" }, problem) : null), hotkeyBox(n));
        })),
      h("div.tools", btn("", "undo", T("reset"), () => save("hotkeys", Object.fromEntries(names.map((n) => [n, `Alt+${n.slice(-1).toUpperCase()}`])), true))));
  },

  history() {
    const list = h("div");
    let entries = [];
    const paint = (q = "") => {
      const f = q.toLocaleLowerCase();
      const hits = entries.filter((e) => !f || `${e.src}\n${e.dst}`.toLocaleLowerCase().includes(f));
      list.replaceChildren(...(hits.length ? hits.slice(0, 200).map(historyRow) : [h("div.empty", T(S().privacy.history_enabled ? "history_empty" : "history_off"))]));
    };
    invoke("history_list").then((e) => { entries = e; paint(); });
    return h("div.page", head("page_history"),
      h("div.rows", { style: "margin-top:8px" }, toggle("privacy.history_enabled", T("history_on"), T("history_hint"), true)),
      h("div.tools", h("input.field", { type: "search", placeholder: T("history_search"), oninput: (e) => paint(e.target.value) }),
        btn(".danger", "trash", T("btn_clear_history"), () => confirm(T("confirm_clear_msg")) && invoke("history_clear").then(draw, (e) => say(String(e), true)))),
      list);
  },

  general() {
    return h("div.page", head("page_general"),
      h("div.rows", { style: "margin-top:14px" },
        pickRow("general.ui_language", T("lbl_ui_language"), null, app.uiLanguages, true),
        row(T("theme"), null, segment("general.theme", ["system", "light", "dark"].map((v) => [v, T(`theme_${v}`)]))),
        toggle("general.start_with_windows", T("chk_autostart")),
        toggle("general.minimize_to_tray", T("chk_tray")),
        toggle("general.notify_on_done", T("chk_notify"))),
      h("h2", T("page_privacy")), h("p.note", T("privacy_subtitle")),
      h("div.rows",
        toggle("privacy.history_enabled", T("history_on"), T("history_hint")),
        toggle("privacy.cache_enabled", T("chk_cache")),
        row(T("data_folder"), T("data_folder_hint"), btn("", null, T("btn_open_models_dir"), () => invoke("open_dir", { which: "data" })))),
      h("p.msg", { style: "margin-top:24px" }, `TranslateAI ${app.version}`));
  },
};

// ---- parçalar ---------------------------------------------------------------------------

function historyRow(e) {
  const what = { improve: T("hk_alt_v"), grammar: T("hk_alt_c") }[e.target] ?? nameOf(e.target);
  const by = e.provider === "dictation" ? T("page_dictation") : engine.list.find((p) => p.id === e.provider)?.label ?? e.provider;
  const when = new Date(e.t * 1000).toLocaleString(app.lang, { dateStyle: "medium", timeStyle: "short" });
  return h("div.hist", h("p.src", { dir: "auto" }, e.src), h("p", { dir: "auto" }, e.dst), h("small", `${when} · ${what} · ${by}`),
    btn("", "copy", T("copy"), () => invoke("copy_text", { text: e.dst }).then(() => say(T("copied")))));
}

let downloading = null;
/** Model listesi: Whisper ve çeviri modelleri aynı satırı kullanır. */
const MODELS = {
  whisper: { list: "whisper_models", add: "whisper_download", del: "whisper_delete", path: "dictation.model", page: "dictation", dir: "whisper" },
  llm: { list: "llm_models", add: "llm_add", boost: "llm_boost", del: "llm_delete", path: "providers.translateai.model", page: "providers", dir: "models" },
};
async function drawModels(box, kind) {
  const K = MODELS[kind];
  const list = await invoke(K.list);
  const installed = list.filter((m) => m.installed);
  const active = installed.find((m) => m.file === read(K.path)) ?? installed[0];
  const run = async (cmd, m) => {
    if (downloading) return say(T("e_download_busy"), true);
    downloading = { file: m.file, part: 0 };
    drawModels(box, kind);
    try {
      await invoke(cmd, { file: m.file });
    } catch (e) {
      if (e) say(String(e), true);
    }
    downloading = null;
    if (page === K.page) draw();
  };
  const remove = async (e, m) => {
    e.stopPropagation();
    if (!confirm(T("model_delete", { name: m.name, size: size(m.bytes) }))) return;
    await invoke(K.del, { file: m.file }).catch((x) => say(String(x), true));
    drawModels(box, kind);
  };
  box.replaceChildren(...list.map((m) => {
    const side = downloading?.file === m.file
      ? [h("div.meter", h("i", { id: "dl", style: `width:${downloading.part * 100}%` })), btn("", null, T("cancel"), () => invoke("download_cancel"))]
      : m.installed
        ? [m.booster ? h("button.btn", { title: T("boost_hint"), onclick: () => run(K.boost, m) }, T("boost", { size: size(m.booster) })) : null,
          h("span.note", size(m.bytes)), h("button.ib", { title: T("delete"), "aria-label": T("delete"), onclick: (e) => remove(e, m) }, icon("trash"))]
        : [h("span.note", size(m.bytes)), btn(m.recommended && !installed.length ? ".primary" : "", null, T(m.local ? "add" : "download"), () => run(K.add, m))];
    return h(`div.pick${m === active ? ".on" : ""}`, h("div.row.model",
      h("button", { disabled: !m.installed, "aria-pressed": String(m === active), onclick: () => save(K.path, m.file, true) },
        h("span.dot"), h("div", h("strong", m.name), " ", m.recommended ? h("span.tag", T("recommended")) : null, " ", m.local ? h("span.tag", "LM Studio") : null,
          m.note ? h("div.note", T(m.note)) : null)),
      h("div.c", side)));
  }), h("p.msg", h("button.btn.quiet", { style: "margin-inline-start:-15px", onclick: () => invoke("open_dir", { which: K.dir }) }, T("btn_open_models_dir"))));
}
/** Ekrandan okuma: yerel modelin görüntü dosyası kurulu mu, eklenebilir mi? */
async function drawReader(box) {
  const r = await invoke("ocr_reader");
  const add = async () => {
    if (downloading) return say(T("e_download_busy"), true);
    downloading = { file: "ocr", part: 0 };
    drawReader(box);
    await invoke("ocr_reader_add", { file: r.file }).catch((e) => e && say(String(e), true));
    downloading = null;
    if (page === "ocr") draw();
  };
  box.replaceChildren(
    r.ready ? row(T("ocr_reader_ready"), r.ready, icon("check"))
    : downloading?.file === "ocr" ? row(r.file, null, h("div.meter", h("i", { id: "dl", style: `width:${downloading.part * 100}%` })), btn("", null, T("cancel"), () => invoke("download_cancel")))
    : r.file ? row(r.file.replace(/\.gguf$/, ""), r.local ? "LM Studio" : size(r.bytes), btn(".primary", null, T(r.local ? "add" : "download"), add))
    : row(T("ocr_reader_none"), null, btn("", null, T("page_providers"), () => go("providers"))));
}
on("model-progress", (p) => {
  if (downloading) downloading.part = p.done / p.total;
  const bar = document.getElementById("dl");
  if (bar) bar.style.width = `${(p.done / p.total) * 100}%`;
});

function providerCard(p) {
  const on = S().providers.active === p.id;
  const msg = h("p.msg");
  const show = (cls, text) => ((msg.className = `msg ${cls}`), (msg.textContent = text));
  const base = `providers.${p.id}`;
  const config = () => {
    if (p.id === "google") return [
      toggle("providers.google.use_cloud_api", T("google_cloud"), null, true),
      S().providers.google.use_cloud_api ? keyRow(p) : null];
    if (p.id === "translateai") {
      const e = S().providers.translateai;
      return [row(T("lbl_models_dir"), engine.modelsDir, btn("", null, T("btn_open_models_dir"), () => invoke("open_dir", { which: "models" }))),
        row(T("max_ctx"), T("max_ctx_hint"), select(String(e.max_n_ctx), [...new Set([4096, 8192, 10000, 16384, 32768, 50000, e.max_n_ctx])].sort((a, b) => a - b).map((n) => [String(n), n.toLocaleString(app.lang)]), (v) => save(`${base}.max_n_ctx`, Number(v)))),
        toggle(`${base}.auto_expand_ctx`, T("auto_ctx")), toggle(`${base}.dynamic_context_trim`, T("trim_ctx"))];
    }
    const field = h("div.c", { style: "max-width:none" });
    const current = read(`${base}.model`);
    const plain = () => input(`${base}.model`, { placeholder: T("lbl_model_name") });
    const load = btn("", null, T("btn_list_models"), () => during(load, async () => {
      show("", T("status_loading_models"));
      try {
        const names = await invoke("list_models", { id: p.id });
        show("ok", "");
        const now = current || p.model;
        field.replaceChildren(select(now, [...(names.includes(now) ? [] : [[now, now]]), ...names.map((n) => [n, n])], (v) => save(`${base}.model`, v), T("lbl_model")), load);
      } catch (e) {
        show("bad", String(e));
      }
    }));
    field.append(plain(), load);
    const model = h("div.row", h("div.t", T("lbl_model")), field);
    return [model, row(T("lbl_api_url"), null, input(`${base}.base_url`, { dir: "ltr" })), keyRow(p)];
  };
  const test = btn("", null, T("btn_test_conn"), () => during(test, async () => {
    show("", T("status_testing"));
    try { show("ok", await invoke("test_provider", { id: p.id })); } catch (e) { show("bad", String(e)); }
  }));
  return h(`div.pick${on ? ".on" : ""}`,
    h("button", { "aria-pressed": String(on), onclick: () => on || save("providers.active", p.id, true) },
      h("span.dot"), h("div", h("strong", p.label), h("div.note", T(`prov_${p.id}`))), h("span.grow"),
      h(`span.tag${p.offsite ? ".warn" : ""}`, T(p.offsite ? "online" : "on_device"))),
    on ? h("div.body.rows", config(), h("div.row", h("div.t", msg), h("div.c", test))) : null);
}

function keyRow(p) {
  const box = h("input.field", { type: "password", autocomplete: "off", dir: "ltr", placeholder: T(p.hasKey ? "key_placeholder_set" : "key_placeholder_empty"),
    onchange: (e) => e.target.value.trim() && store(e.target.value) });
  const store = async (value) => {
    try {
      await invoke("set_key", { id: p.id, value });
      say(T("saved"));
    } catch {
      say(T("err_key_save_msg"), true);
    }
    draw();
  };
  return row(T("lbl_api_key"), T("key_hint"), box, p.hasKey ? h("button.ib", { title: T("btn_delete_key"), "aria-label": T("btn_delete_key"), onclick: () => store("") }, icon("trash")) : null);
}

function hotkeyBox(name) {
  const box = h("button.btn", { style: "min-width:150px" }, S().hotkeys[name]);
  const end = () => {
    box.onkeydown = box.onblur = null;
    box.textContent = S().hotkeys[name];
    box.classList.remove("primary");
  };
  box.onclick = async () => {
    if (box.onkeydown) return;
    await invoke("pause_hotkeys", { paused: true });
    box.focus();
    box.textContent = T("press_keys");
    box.classList.add("primary");
    box.onblur = () => { end(); invoke("pause_hotkeys", { paused: false }); };
    box.onkeydown = async (e) => {
      e.preventDefault();
      if (e.key === "Escape") return box.blur();
      if (["Control", "Alt", "Shift", "Meta", "AltGraph"].includes(e.key)) return;
      const key = e.code.replace(/^(Key|Digit)/, "").replace("Numpad", "Num").replace("Arrow", "");
      const combo = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win", key].filter(Boolean).join("+");
      end();
      await save(`hotkeys.${name}`, combo);
      await invoke("pause_hotkeys", { paused: false });
      await boot();
      draw();
    };
  };
  return box;
}

async function refreshEngine() {
  engine = await invoke("providers");
  const p = engine.list.find((x) => x.id === engine.inUse);
  const box = document.querySelector("nav .engine");
  if (box && p) box.replaceChildren(h("strong", p.label), T(p.offsite ? "online" : "on_device"));
}

// ---- çerçeve ----------------------------------------------------------------------------------

function draw() {
  const scroll = root.querySelector("main")?.scrollTop ?? 0;
  const same = root.dataset.page === page;
  root.dataset.page = page;
  const win = (action, ic, cls = "") => h(`button${cls}`, { tabIndex: -1, "aria-label": T(`win_${action}`), onclick: () => invoke("window_do", { action }) }, icon(ic));
  const main = h("main", views[page]());
  root.replaceChildren(
    h("div.bar", { "data-tauri-drag-region": "" }, h("img", { src: "icon.png", alt: "" }), h("b", "TranslateAI"), h("div.grow", { "data-tauri-drag-region": "" }),
      win("minimize", "min"), win("maximize", "max"), win("close", "close", ".x")),
    h("nav", PAGES.flatMap(([id, ic]) => {
      const b = h("button", { "aria-current": id === page ? "page" : null, onclick: () => go(id) }, icon(ic), T(`page_${id}`));
      return id === "general" ? [h("span.gap"), h("div.engine"), b] : [b];
    })), main);
  if (same) main.scrollTop = scroll;
  if (page !== "providers") refreshEngine();
}
function go(id) {
  page = views[id] ? id : "home";
  draw();
}

on("page", go);
on("settings", () => saving || boot().then(draw));
on("dictation", (active) => root.classList.toggle("dictating", active));
document.addEventListener("contextmenu", (e) => e.target.closest("input, textarea, .out, p") || e.preventDefault());
boot().then(() => {
  go(location.hash.slice(1));
  invoke("window_do", { action: "show" });
});
