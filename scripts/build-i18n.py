#!/usr/bin/env python3
"""Generează crates/turnir-cli/web/i18n.js din i18n.src.js și din traducerile din i18n/app/<limbă>.json.
Verifică totodată că fiecare traducere are numărul corect de texte și aceleași locuri variabile ($1, T($1)).
Rulează din rădăcina proiectului: python3 scripts/build-i18n.py [--check]"""
import json, os, re, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
J = lambda *p: json.load(open(os.path.join(ROOT, *p), encoding="utf-8"))
langs, keys = J("i18n", "langs.json"), J("i18n", "app", "keys.json")
slots = lambda s: sorted(re.findall(r"T\(\$\d\)|\$\d", s))
TR, problems, missing = {}, [], {}
en = J("i18n", "app", "en.json")
for code in langs["order"]:
    if code == "ro":
        continue
    path = os.path.join(ROOT, "i18n", "app", code + ".json")
    if not os.path.exists(path):
        missing[code] = "lipsește"
        continue
    t = json.load(open(path, encoding="utf-8"))
    if len(t.get("d", [])) != len(keys["d"]) or len(t.get("r", [])) != len(keys["r"]):
        problems.append(f"{code}: {len(t.get('d', []))}/{len(keys['d'])} texte, {len(t.get('r', []))}/{len(keys['r'])} tipare")
        continue
    for i, (a, b) in enumerate(zip(en["r"], t["r"])):
        if slots(a) != slots(b):
            problems.append(f"{code}: tiparul {i} are alte locuri variabile decât cel englezesc: {b!r}")
    for i, (k, b) in enumerate(zip(keys["d"], t["d"])):
        if not isinstance(b, str) or (k.strip() and not b.strip()):
            problems.append(f"{code}: textul {i} este gol")
        elif (k[:1] == " ") != (b[:1] == " ") or (k[-1:] == " ") != (b[-1:] == " "):
            problems.append(f"{code}: textul {i} nu păstrează spațiul de la margine: {b!r}")
    TR[code] = t
# Mesajele de eroare ale serverului (i18n/err) și replicile crainicului (i18n/say) se adaugă la cele ale interfeței.
ek = J("i18n", "err", "keys.json"); ek2 = J("i18n", "err", "keys2.json"); ek3 = J("i18n", "err", "keys3.json")
SAYD, slot = {}, lambda s: sorted(re.findall(r"\$\d", s))
for code in list(TR):
    ep = os.path.join(ROOT, "i18n", "err", code + ".json")
    e = json.load(open(ep, encoding="utf-8")) if os.path.exists(ep) else None
    if e is not None:
        if len(e["d"]) != len(ek["d"]) or len(e["r"]) != len(ek["r_ro"]):
            problems.append(f"{code}: erori {len(e['d'])}/{len(ek['d'])} texte, {len(e['r'])}/{len(ek['r_ro'])} tipare"); continue
        for i, (a, b) in enumerate(zip(ek["r_ro"], e["r"])):
            if slot(a) != slot(b): problems.append(f"{code}: eroarea-tipar {i} are alte locuri variabile: {b!r}")
    extra_d, extra_r = [], []
    for part, kx in (("2", ek2), ("3", ek3)):
        xp = os.path.join(ROOT, "i18n", "err", code + "." + part + ".json")
        x = json.load(open(xp, encoding="utf-8")) if os.path.exists(xp) else None
        if x is not None:
            if len(x["d"]) != len(kx["d"]) or len(x["r"]) != len(kx["r"]):
                problems.append(f"{code}: partea {part}: {len(x['d'])}/{len(kx['d'])} texte, {len(x['r'])}/{len(kx['r'])} tipare"); continue
            for i, (a_, b_) in enumerate(zip(kx["r"], x["r"])):
                if slot(a_) != slot(b_): problems.append(f"{code}: partea {part}, tiparul {i} are alte locuri variabile: {b_!r}")
        extra_d += x["d"] if x else [""] * len(kx["d"])
        extra_r += x["r"] if x else [""] * len(kx["r"])
    TR[code]["d"] = TR[code]["d"] + (e["d"] if e else [""] * len(ek["d"])) + extra_d
    TR[code]["r"] = TR[code]["r"] + (e["r"] if e else [""] * len(ek["r_ro"])) + extra_r
for code in langs["order"]:
    sp = os.path.join(ROOT, "i18n", "say", code + ".json")
    if os.path.exists(sp):
        sj = json.load(open(sp, encoding="utf-8"))
        if sorted(sj) != sorted(J("i18n", "say", "en.json")): problems.append(f"{code}: replicile crainicului nu au aceleași chei")
        SAYD[code] = sj
if problems:
    print("\n".join(problems)); sys.exit(1)
names = {c: langs["names"][c] for c in langs["order"] if c == "ro" or c in TR}
data = ("const LANGS = " + json.dumps(names, ensure_ascii=False) + ";\n  const RTL = " + json.dumps(langs["rtl"]) + ";\n  const K = " + json.dumps(keys["d"] + ek["d"] + ek2["d"] + ek3["d"], ensure_ascii=False)
        + ";\n  const RX = [" + ", ".join("/" + src + "/" + fl for src, fl in keys["r"] + ek["r"] + ek2["rx"] + ek3["rx"]) + "];\n  const SAYD = " + json.dumps(SAYD, ensure_ascii=False, separators=(",", ":")) + ";\n  const TR = " + json.dumps(TR, ensure_ascii=False, separators=(",", ":")) + ";")
src = open(os.path.join(ROOT, "crates", "turnir-cli", "web", "i18n.src.js"), encoding="utf-8").read()
assert src.count("/*I18N_DATA*/") == 1 and "</script" not in data
out = src.replace("/*I18N_DATA*/", data)
dst = os.path.join(ROOT, "crates", "turnir-cli", "web", "i18n.js")
if "--check" in sys.argv:
    sys.exit(0 if open(dst, encoding="utf-8").read() == out else print("i18n.js nu este la zi: rulează scripts/build-i18n.py") or 1)
open(dst, "w", encoding="utf-8").write(out)
print(f"i18n.js: {len(names)} limbi, {len(keys['d'])} texte, {len(keys['r'])} tipare, {len(out) // 1024} KB" + (f"; fără traducere: {', '.join(missing)}" if missing else ""))
