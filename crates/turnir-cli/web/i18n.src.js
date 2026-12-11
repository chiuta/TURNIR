// Traduceri pentru paginile TURNIR: jucător, manetă, scanare, arbitru, overlay-uri și meniul jocului.
// Textele paginilor rămân scrise în română; acest script le înlocuiește pe loc.
// Ce nu este în tabel rămâne în română (de exemplu mesajele de eroare ale serverului).
(function () {
  "use strict";
  /*I18N_DATA*/
  let lang = "ro";
  try { lang = new URLSearchParams(location.search).get("lang") || localStorage.getItem("turnir-lang") || (navigator.language || "ro").split("-")[0].toLowerCase(); } catch (e) {}
  if (!LANGS[lang]) lang = "ro";
  const pos = Object.create(null); K.forEach((k, i) => { pos[k] = i; });
  // O traducere lipsă cade pe engleză.
  const pickD = i => (TR[lang] && TR[lang].d[i]) || TR.en.d[i];
  const pickR = i => (TR[lang] && TR[lang].r[i]) || TR.en.r[i];
  function one(s) {
    if (lang === "ro" || !s) return s;
    const lead = s.match(/^\s*/)[0], tail = s.match(/\s*$/)[0];
    if (pos[s] !== undefined) return pickD(pos[s]);
    const core = s.trim();
    if (pos[core] !== undefined) return lead + pickD(pos[core]) + tail;
    for (let i = 0; i < RX.length; i++) {
      const m = s.match(RX[i]);
      if (m) return pickR(i).replace(/T\(\$(\d)\)/g, (_, k) => one(m[Number(k)])).replace(/\$(\d)/g, (_, k) => m[Number(k)]);
    }
    return null;
  }
  // Un text poate fi alcătuit din bucăți despărțite prin „ · ”.
  function T(s) {
    if (lang === "ro") return s;
    const whole = one(s);
    if (whole != null) return whole;
    if (s.indexOf(" · ") < 0) return s;
    return s.split(" · ").map(p => { const t = one(p); return t == null ? p : t; }).join(" · ");
  }
  const src = new WeakMap();   // nodul → textul românesc din care a fost tradus
  const made = new WeakMap();  // nodul → traducerea pusă de noi
  function text(n) {
    const cur = n.nodeValue;
    if (made.get(n) !== cur) src.set(n, cur);       // pagina a scris un text nou
    const t = T(src.get(n));
    made.set(n, t);
    if (t !== cur) n.nodeValue = t;
  }
  function attrs(e) {
    for (const a of ["aria-label", "placeholder", "title"]) {
      if (!e.hasAttribute || !e.hasAttribute(a)) continue;
      const key = "i18n" + a.replace("-", ""), cur = e.getAttribute(a);
      if (e.dataset[key + "t"] !== cur) e.dataset[key] = cur;
      const t = T(e.dataset[key]);
      e.dataset[key + "t"] = t;
      if (t !== cur) e.setAttribute(a, t);
    }
  }
  function walk(root) {
    if (root.nodeType === 3) { text(root); return; }
    if (root.nodeType !== 1 || root.tagName === "SCRIPT" || root.tagName === "STYLE" || root.id === "i18n-pick") return;
    attrs(root);
    for (const c of root.childNodes) walk(c);
  }
  function start() {
    document.documentElement.lang = lang; document.documentElement.dir = RTL.includes(lang) ? "rtl" : "ltr";
    const pick = document.createElement("select");
    pick.id = "i18n-pick"; pick.setAttribute("aria-label", "Limba / Language");
    pick.style.cssText = "position:fixed;top:.4rem;right:.4rem;font:inherit;font-size:.8rem;padding:.2rem;z-index:9";
    for (const k in LANGS) { const o = document.createElement("option"); o.value = k; o.textContent = LANGS[k]; o.selected = k === lang; pick.append(o); }
    pick.onchange = () => { lang = pick.value; try { localStorage.setItem("turnir-lang", lang); } catch (e) {} document.documentElement.lang = lang; document.documentElement.dir = RTL.includes(lang) ? "rtl" : "ltr"; walk(document.body); };
    // Pe overlay-uri lista nu apare în imagine: limba se alege cu ?lang=.
    if (location.pathname !== "/overlay") document.body.append(pick);
    walk(document.body);
    new MutationObserver(list => { for (const m of list) { if (m.type === "characterData") text(m.target); else if (m.type === "attributes") attrs(m.target); else for (const n of m.addedNodes) walk(n); } })
      .observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["aria-label", "placeholder", "title"] });
  }
  window.turnirI18n = { T, lang: () => lang, say: l => SAYD[l] || null };
  if (document.body) start(); else addEventListener("DOMContentLoaded", start);
})();
