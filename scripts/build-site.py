#!/usr/bin/env python3
"""Construiește index.html (rădăcina depozitului, servită de GitHub Pages la turnir.chiuta.ro) din i18n/site/<limbă>.json (textele paginii) și șablonul de mai jos.
Rulează din rădăcina proiectului: python3 scripts/build-site.py"""
import json, os, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
J = lambda *p: json.load(open(os.path.join(ROOT, *p), encoding="utf-8"))
_langs = J("i18n", "langs.json")
LANGS = [c for c in _langs["order"] if os.path.exists(os.path.join(ROOT, "i18n", "site", c + ".json"))]
NAMES = [_langs["names"][c] for c in LANGS]
_tr = {c: J("i18n", "site", c + ".json") for c in LANGS}
for c in LANGS:
    assert set(_tr[c]) == set(_tr["ro"]), (c, set(_tr[c]) ^ set(_tr["ro"]))
# S[cheie] = lista traducerilor, în ordinea LANGS (româna prima).
S = {k: [_tr[c][k] for c in LANGS] for k in _tr["ro"]}
REPO = "https://github.com/chiuta/TURNIR"
t = lambda k: f'data-t="{k}">{S[k][0]}'

rows = "".join(f'''
    <div class="bout">
      <h3 {t(f"r{i}t")}</h3>
      <p class="claim" {t(f"r{i}a")}</p>
      <p class="proof" {t(f"r{i}b")}</p>
    </div>''' for i in range(1, 9))
chips = "".join(f'<li {t(f"d{i}")}</li>' for i in range(1, 9))
steps = "".join(f'<li><p {t(f"s{i}")}</p>{"<pre><code>turnir serve cupa.json --token &lt;cod-de-arbitru&gt;</code></pre>" if i == 1 else ""}</li>' for i in range(1, 6))
shots = [("duel", "wide"), ("arbitru", "wide"), ("participant", "tall"), ("tabela", "wide"), ("sanse", "wide"), ("pronostic", "tall"), ("clasament", "wide"), ("buzunar", "tall"), ("arhiva", "wide")]
gallery = "".join(f'<button class="shot {kind}" data-i="{i}"><img src="site/img/{name}.png" alt="" loading="lazy"><span {t("c_" + name)}</span></button>' for i, (name, kind) in enumerate(shots))

LD = json.dumps({
    "@context": "https://schema.org", "@type": "SoftwareApplication", "name": "TURNIR",
    "description": S["lead"][0], "url": "https://turnir.chiuta.ro/",
    "applicationCategory": "GameApplication", "operatingSystem": "Linux, Windows, macOS, Web",
    "inLanguage": LANGS, "isAccessibleForFree": True,
    "offers": {"@type": "Offer", "price": "0", "priceCurrency": "EUR"},
    "license": REPO + "/blob/main/LICENSE", "image": "https://turnir.chiuta.ro/site/img/duel.png",
    "author": {"@type": "Person", "name": "Alexandru-Ionuț Chiuță", "alternateName": "Alexio", "url": "https://chiuta.ro/"},
}, ensure_ascii=False).replace("<", "\\u003c")

HTML = f'''<!DOCTYPE html>
<html lang="ro">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{S["title"][0]}</title>
<meta name="description" content="{S["lead"][0]}">
<meta property="og:title" content="{S["title"][0]}">
<meta property="og:description" content="{S["lead"][0]}">
<meta property="og:image" content="https://turnir.chiuta.ro/site/img/duel.png">
<meta property="og:image:width" content="1000">
<meta property="og:image:height" content="700">
<meta property="og:type" content="website">
<meta property="og:url" content="https://turnir.chiuta.ro/">
<meta property="og:site_name" content="TURNIR">
<meta property="og:locale" content="ro_RO">
<meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="https://turnir.chiuta.ro/">
<meta name="referrer" content="strict-origin-when-cross-origin">
<!--CSP-->
<script type="application/ld+json">{LD}</script>
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='6' fill='%230e1116'/%3E%3Ccircle cx='10' cy='16' r='5' fill='%234fd1b0'/%3E%3Ccircle cx='22' cy='16' r='5' fill='%23ffb454'/%3E%3C/svg%3E">
<style>
:root{{--paper:#efede6;--sheet:#f8f7f2;--ink:#14171c;--mute:#5b6068;--rule:#cfccc2;--arena:#0e1116;--a:#0a6b55;--b:#9a5300;--a-lit:#4fd1b0;--b-lit:#ffb454;
  --disp:Bahnschrift,"DIN Alternate","Roboto Condensed","Arial Narrow","Helvetica Neue",Arial,sans-serif;--body:system-ui,-apple-system,"Segoe UI",Roboto,sans-serif}}
@media(prefers-color-scheme:dark){{:root{{--paper:#12151a;--sheet:#191d24;--ink:#ecebe6;--mute:#9ca3ad;--rule:#2f3540;--a:#4fd1b0;--b:#ffb454}}}}
*{{box-sizing:border-box}}
html{{scroll-behavior:smooth}}
@media(prefers-reduced-motion:reduce){{html{{scroll-behavior:auto}}}}
body{{margin:0;background:var(--paper);color:var(--ink);font:17px/1.55 var(--body);
  background-image:linear-gradient(var(--rule) 1px,transparent 1px),linear-gradient(90deg,var(--rule) 1px,transparent 1px);background-size:64px 64px;background-attachment:fixed}}
body::before{{content:"";position:fixed;inset:0;background:var(--paper);opacity:.9;z-index:-1}}
a{{color:inherit}}
:focus-visible{{outline:3px solid var(--b-lit);outline-offset:3px}}
.wrap{{max-width:72rem;margin:0 auto;padding:0 1.25rem}}
header.top{{display:flex;align-items:center;gap:1.25rem;padding:1rem 0;flex-wrap:wrap}}
.mark{{font:700 1.5rem/1 var(--disp);letter-spacing:.04em;text-decoration:none;display:flex;align-items:center;gap:.55rem;margin-right:auto}}
.mark i{{display:inline-flex;gap:.2rem}}.mark i::before,.mark i::after{{content:"";width:.8rem;height:.8rem;border-radius:50%;background:var(--a-lit)}}.mark i::after{{background:var(--b-lit)}}
header.top a.nav{{text-decoration:none;font-weight:600}}header.top a.nav:hover{{text-decoration:underline}}
select{{font:inherit;padding:.35rem .5rem;border:1px solid var(--rule);border-radius:.4rem;background:var(--sheet);color:var(--ink)}}
.hero{{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:2.5rem;align-items:center;padding:2.5rem 0 3.5rem}}
h1{{font:700 clamp(2.7rem,6.4vw,5.4rem)/.94 var(--disp);letter-spacing:-.01em;margin:0 0 1.4rem;text-wrap:balance}}
.lead{{font-size:1.2rem;max-width:34rem;margin:0 0 1.8rem;color:var(--ink)}}
.btns{{display:flex;gap:.75rem;flex-wrap:wrap}}
.btn{{display:inline-block;padding:.8rem 1.25rem;border-radius:.5rem;font-weight:700;text-decoration:none;border:2px solid var(--ink)}}
.btn.go{{background:var(--ink);color:var(--paper)}}.btn:hover{{transform:translateY(-1px)}}
.stage{{background:var(--arena);border-radius:.9rem;overflow:hidden;box-shadow:0 1.2rem 3rem -1rem rgba(14,17,22,.55)}}
.stage iframe{{display:block;width:100%;aspect-ratio:16/9;border:0;background:var(--arena)}}
.tick{{display:flex;justify-content:space-between;gap:1rem;flex-wrap:wrap;padding:.7rem 1rem;color:#c9ced6;font-size:.9rem;font-variant-numeric:tabular-nums}}
.tick b{{color:#fff;font-weight:600}}.tick .sc{{font:700 1.15rem/1 var(--disp)}}.tick .sc .x{{color:var(--a-lit)}}.tick .sc .y{{color:var(--b-lit)}}
.live{{color:var(--mute);font-size:.95rem;margin:.9rem 0 0;max-width:36rem}}
section{{padding:3.5rem 0;border-top:2px solid var(--ink)}}
h2{{font:700 clamp(1.9rem,3.6vw,2.9rem)/1 var(--disp);margin:0 0 1.8rem;max-width:22ch;text-wrap:balance}}
h3{{font:700 1.3rem/1.15 var(--disp);margin:0}}
/* Fiecare rând este un „meci”: ce face (partea A) contra cum verifici (partea B). */
.cols{{display:grid;grid-template-columns:14rem 1fr 1fr;gap:1.5rem;font-weight:700;font-size:.95rem;padding-bottom:.6rem}}
.cols span:nth-child(2){{color:var(--a)}}.cols span:nth-child(3){{color:var(--b)}}
.bout{{display:grid;grid-template-columns:14rem 1fr 1fr;gap:1.5rem;padding:1.15rem 0;border-top:1px solid var(--rule);align-items:start}}
.bout p{{margin:0;padding-left:.9rem;border-left:4px solid var(--a-lit)}}.bout p.proof{{border-left-color:var(--b-lit)}}
.duel{{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:2.5rem}}
.duel>p{{margin:0;font-size:1.1rem}}
.chips{{list-style:none;margin:0;padding:0;display:grid;gap:0}}
.chips li{{padding:.7rem 0 .7rem 1.6rem;border-top:1px solid var(--rule);position:relative}}
.chips li::before{{content:"";position:absolute;left:0;top:1.15rem;width:.7rem;height:.7rem;border-radius:50%;background:var(--a-lit)}}.chips li:nth-child(even)::before{{background:var(--b-lit)}}
ol.night{{list-style:none;counter-reset:n;margin:0;padding:0;display:grid;grid-template-columns:repeat(5,1fr);gap:1.25rem}}
ol.night li{{counter-increment:n;border-top:4px solid var(--ink);padding-top:.6rem}}
ol.night li::before{{content:counter(n);font:700 3rem/1 var(--disp);display:block;margin-bottom:.4rem}}
ol.night p{{margin:0}}
pre{{background:var(--arena);color:#e8eaee;padding:.8rem 1rem;border-radius:.5rem;overflow-x:auto;font:14px/1.5 ui-monospace,"Cascadia Mono",Consolas,monospace;margin:.7rem 0 0}}
ol.night pre{{font-size:12px;white-space:pre-wrap;word-break:break-all}}
.gallery{{display:grid;grid-template-columns:repeat(12,1fr);gap:1rem}}
.shot{{all:unset;cursor:zoom-in;display:block;grid-column:span 5;background:var(--sheet);border:1px solid var(--rule);border-radius:.6rem;overflow:hidden}}
.shot.tall{{grid-column:span 2}}
.shot img{{display:block;width:100%;height:15rem;object-fit:cover;object-position:top;background:var(--arena)}}
.shot span{{display:block;padding:.55rem .7rem;font-size:.9rem;font-weight:600}}
.shot:focus-visible{{outline:3px solid var(--b-lit);outline-offset:3px}}
.try{{display:grid;grid-template-columns:repeat(3,1fr);gap:1.5rem}}
.try div{{border-left:4px solid var(--ink);padding-left:1rem;display:flex;flex-direction:column;gap:.8rem;align-items:flex-start}}
.try p{{margin:0}}
.two{{display:grid;grid-template-columns:1fr 1fr;gap:2.5rem}}
.two h3{{margin-bottom:.8rem}}.two ul{{margin:0;padding-left:1.1rem}}.two li{{margin:.5rem 0}}
.two .ok h3{{color:var(--a)}}.two .no h3{{color:var(--b)}}
.start{{display:grid;grid-template-columns:minmax(0,6fr) minmax(0,5fr);gap:2.5rem;align-items:start}}
.start pre{{margin:0}}.start p{{margin:0 0 1rem}}.start p.big{{font-size:1.1rem}}
.links{{display:flex;flex-direction:column;gap:.5rem;font-weight:600}}
footer{{border-top:2px solid var(--ink);padding:1.5rem 0 3rem;color:var(--mute);font-size:.95rem;display:flex;justify-content:space-between;gap:1rem;flex-wrap:wrap}}
dialog{{border:0;padding:0;background:transparent;max-width:96vw;max-height:96vh}}
dialog::backdrop{{background:rgba(8,10,14,.9)}}
dialog figure{{margin:0;display:grid;gap:.6rem;justify-items:center}}
dialog img{{max-width:94vw;max-height:80vh;border-radius:.5rem;background:var(--arena)}}
dialog figcaption{{color:#fff;font-weight:600}}
dialog .ctl{{display:flex;gap:.6rem}}
dialog button{{font:inherit;font-weight:700;padding:.55rem 1rem;border-radius:.4rem;border:2px solid #fff;background:transparent;color:#fff;cursor:pointer}}
@media(max-width:900px){{
  .hero,.duel,.two,.start{{grid-template-columns:1fr}}
  .cols{{display:none}}.bout{{grid-template-columns:1fr;gap:.6rem}}
  ol.night{{grid-template-columns:1fr 1fr}}.try{{grid-template-columns:1fr}}
  .shot,.shot.tall{{grid-column:span 6}}.shot img{{height:11rem}}
}}
@media(max-width:520px){{ol.night{{grid-template-columns:1fr}}.shot,.shot.tall{{grid-column:span 12}}section{{padding:2.5rem 0}}}}
</style>
</head>
<body>
<div class="wrap">
<header class="top">
  <a class="mark" href="./"><i></i>TURNIR</a>
  <a class="nav" href="site/demo/duel.html" {t("nav_play")}</a>
  <a class="nav" href="{REPO}/blob/main/docs/GHID.md" data-doc="GHID.md" {t("nav_docs")}</a>
  <a class="nav" href="{REPO}" {t("nav_src")}</a>
  <select id="lang" aria-label="Limba / Language">{"".join(f'<option value="{c}">{n}</option>' for c, n in zip(LANGS, NAMES))}</select>
</header>

<div class="hero">
  <div>
    <h1 {t("h1")}</h1>
    <p class="lead" {t("lead")}</p>
    <div class="btns"><a class="btn go" href="site/demo/duel.html" {t("cta_play")}</a><a class="btn" href="{REPO}/releases" {t("cta_get")}</a></div>
  </div>
  <div>
    <div class="stage">
      <iframe src="site/demo/duel.html?embed=1" title="DUEL" loading="eager" tabindex="-1" aria-hidden="true"></iframe>
      <div class="tick"><span class="sc"><span class="x" id="sx">0</span> – <span class="y" id="sy">0</span></span><span><span {t("frame")}</span> <b id="fr">0</b></span><span><span {t("sum")}</span> <b id="cs">················</b></span></div>
    </div>
    <p class="live"><span {t("live1")}</span> <span {t("live2")}</span></p>
  </div>
</div>

<section id="dovezi">
  <h2 {t("h_proof")}</h2>
  <div class="cols"><span></span><span {t("col_a")}</span><span {t("col_b")}</span></div>{rows}
</section>

<section id="duel">
  <h2 {t("h_duel")}</h2>
  <div class="duel"><p {t("duel_p")}</p><ul class="chips">{chips}</ul></div>
</section>

<section id="seara">
  <h2 {t("h_night")}</h2>
  <ol class="night">{steps}</ol>
</section>

<section id="imagini">
  <h2 {t("h_look")}</h2>
  <div class="gallery">{gallery}</div>
</section>

<section id="incearca">
  <h2 {t("h_try")}</h2>
  <div class="try">
    <div><h3>DUEL</h3><p {t("t1")}</p><a class="btn go" href="site/demo/duel.html" {t("t1b")}</a></div>
    <div><h3 {t("r8t")}</h3><p {t("t2")}</p><a class="btn" href="site/demo/buzunar.html" {t("t2b")}</a></div>
    <div><h3 {t("c_arhiva")}</h3><p {t("t3")}</p><a class="btn" href="site/demo/arhiva.html" {t("t3b")}</a></div>
  </div>
</section>

<section id="masurat">
  <h2 {t("h_meas")}</h2>
  <div class="two">
    <div class="ok"><h3 {t("m_ok")}</h3><ul><li {t("m1")}</li><li {t("m2")}</li><li {t("m3")}</li></ul></div>
    <div class="no"><h3 {t("m_no")}</h3><ul><li {t("n1")}</li><li {t("n2")}</li><li {t("n3")}</li></ul></div>
  </div>
</section>

<section id="start">
  <h2 {t("h_start")}</h2>
  <div class="start">
    <pre tabindex="0"><code>turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"      # … și ceilalți
turnir serve cupa.json --bind 0.0.0.0 --token &lt;cod-de-arbitru&gt;
turnir verify cupa.json</code></pre>
    <div><p {t("start_p")}</p>
      <div class="links"><a href="{REPO}/blob/main/docs/GHID.md" data-doc="GHID.md" {t("guide")}</a><a href="{REPO}/blob/main/docs/DUEL.md" data-doc="DUEL.md">DUEL</a><a href="{REPO}/blob/main/docs/BOT-WASM.md">WebAssembly</a><a href="{REPO}/releases" {t("cta_get")}</a></div></div>
  </div>
</section>

<section id="curat">
  <h2 {t("h_clean")}</h2>
  <div class="start"><p class="big" {t("clean_p")}</p>
    <div class="links"><a href="{REPO}/blob/main/PROVENANCE.md" {t("prov")}</a><a href="{REPO}/blob/main/LICENSE">Apache-2.0</a><a href="{REPO}" {t("nav_src")}</a></div></div>
</section>

<footer><span {t("foot")}</span><span><a href="https://chiuta.ro">chiuta.ro</a> · v0.10.0</span></footer>
</div>

<dialog id="lb" aria-label="">
  <figure><img id="lbi" alt=""><figcaption id="lbc"></figcaption>
  <div class="ctl"><button id="lbp" aria-label="" data-ta="lb_prev">‹</button><button id="lbx" {t("lb_close")}</button><button id="lbn" aria-label="" data-ta="lb_next">›</button></div></figure>
</dialog>

<script>
"use strict";
const LANGS = {json.dumps(LANGS)};
const RTL = {json.dumps(_langs["rtl"])};
const REPO = {json.dumps(REPO)};
const S = {json.dumps(S, ensure_ascii=False)};
let lang = "ro";
try {{ lang = new URLSearchParams(location.search).get("lang") || localStorage.getItem("turnir-site-lang") || (navigator.language || "ro").split("-")[0].toLowerCase(); }} catch (e) {{}}
if (!LANGS.includes(lang)) lang = "ro";
function apply() {{
  const i = LANGS.indexOf(lang);
  document.documentElement.lang = lang; document.documentElement.dir = RTL.includes(lang) ? "rtl" : "ltr"; document.title = S.title[i];
  for (const n of document.querySelectorAll("[data-t]")) n.textContent = S[n.dataset.t][i];
  for (const n of document.querySelectorAll("[data-doc]")) n.href = REPO + "/blob/main/docs/" + (lang === "ro" ? "" : lang + "/") + n.dataset.doc;
  for (const n of document.querySelectorAll("[data-ta]")) n.setAttribute("aria-label", S[n.dataset.ta][i]);
  for (const n of document.querySelectorAll(".shot img")) n.alt = n.nextElementSibling.textContent;
  document.querySelector('meta[name="description"]').content = S.lead[i];
}}
const pick = document.getElementById("lang"); pick.value = lang;
pick.onchange = () => {{ lang = pick.value; try {{ localStorage.setItem("turnir-site-lang", lang); }} catch (e) {{}} apply(); }};
apply();
// Arena din capul paginii este jocul adevărat; el trimite cadrul, scorul și suma de control a stării.
const arena = document.querySelector(".arena iframe, iframe");
addEventListener("message", e => {{
  // Doar jocul din cadrul paginii poate schimba cifrele afișate, nu o altă fereastră care a deschis pagina.
  if (!arena || e.source !== arena.contentWindow) return;
  const d = e.data; if (!d || !d.duel || !d.sum || !Array.isArray(d.score)) return;
  document.getElementById("fr").textContent = d.frames; document.getElementById("cs").textContent = d.sum;
  document.getElementById("sx").textContent = d.score[0]; document.getElementById("sy").textContent = d.score[1];
}});
// Galeria: mărire, săgeți, Escape.
const shots = [...document.querySelectorAll(".shot")], lb = document.getElementById("lb"); let cur = 0;
function showShot(i) {{ cur = (i + shots.length) % shots.length; const s = shots[cur]; document.getElementById("lbi").src = s.querySelector("img").src; document.getElementById("lbi").alt = document.getElementById("lbc").textContent = s.querySelector("span").textContent; }}
shots.forEach((s, i) => s.addEventListener("click", () => {{ showShot(i); lb.showModal(); }}));
shots.forEach(s => {{ s.setAttribute("role", "button"); s.tabIndex = 0; s.addEventListener("keydown", e => {{ if (e.key === "Enter" || e.key === " ") {{ e.preventDefault(); s.click(); }} }}); }});
document.getElementById("lbp").onclick = () => showShot(cur - 1);
document.getElementById("lbn").onclick = () => showShot(cur + 1);
document.getElementById("lbx").onclick = () => lb.close();
lb.addEventListener("click", e => {{ if (e.target === lb) lb.close(); }});
lb.addEventListener("keydown", e => {{ if (e.key === "ArrowLeft") showShot(cur - 1); if (e.key === "ArrowRight") showShot(cur + 1); }});
</script>
</body>
</html>
'''
# Politica de conținut: doar stilul și scriptul din pagină (după amprentă), imagini proprii și cadrul cu jocul.
import base64, hashlib, re
def _h(block):
    return "'sha256-" + base64.b64encode(hashlib.sha256(block.encode("utf-8")).digest()).decode() + "'"
_styles = re.findall(r"<style>(.*?)</style>", HTML, re.S)
_scripts = re.findall(r"<script>(.*?)</script>", HTML, re.S)
assert len(_styles) == 1 and len(_scripts) == 1 and 'style="' not in HTML and "<!--CSP-->" in HTML
CSP = ("default-src 'none'; script-src " + " ".join(map(_h, _scripts)) + "; style-src " + " ".join(map(_h, _styles))
       + "; img-src 'self' data:; frame-src 'self'; base-uri 'none'; form-action 'none'")
HTML = HTML.replace("<!--CSP-->", f'<meta http-equiv="Content-Security-Policy" content="{CSP}">')
open(os.path.join(ROOT, "index.html"), "w", encoding="utf-8").write(HTML)
for name, text in (("robots.txt", "User-agent: *\nAllow: /\nSitemap: https://turnir.chiuta.ro/sitemap.xml\n"),
                   ("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n  <url><loc>https://turnir.chiuta.ro/</loc></url>\n</urlset>\n')):
    open(os.path.join(ROOT, name), "w", encoding="utf-8").write(text)
# Adresa veche a paginii trimite la rădăcină.
open(os.path.join(ROOT, "site", "index.html"), "w", encoding="utf-8").write('<!DOCTYPE html><meta charset="utf-8"><title>TURNIR</title><link rel="canonical" href="../"><meta http-equiv="refresh" content="0;url=../"><a href="../">TURNIR</a>\n')
print("index.html:", len(HTML) // 1024, "KB,", len(S), "texte ×", len(LANGS), "limbi")
