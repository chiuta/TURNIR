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
if problems:
    print("\n".join(problems)); sys.exit(1)
names = {c: langs["names"][c] for c in langs["order"] if c == "ro" or c in TR}
data = ("const LANGS = " + json.dumps(names, ensure_ascii=False) + ";\n  const RTL = " + json.dumps(langs["rtl"]) + ";\n  const K = " + json.dumps(keys["d"], ensure_ascii=False)
        + ";\n  const RX = [" + ", ".join("/" + src + "/" + fl for src, fl in keys["r"]) + "];\n  const TR = " + json.dumps(TR, ensure_ascii=False, separators=(",", ":")) + ";")
src = open(os.path.join(ROOT, "crates", "turnir-cli", "web", "i18n.src.js"), encoding="utf-8").read()
assert src.count("/*I18N_DATA*/") == 1 and "</script" not in data
out = src.replace("/*I18N_DATA*/", data)
dst = os.path.join(ROOT, "crates", "turnir-cli", "web", "i18n.js")
if "--check" in sys.argv:
    sys.exit(0 if open(dst, encoding="utf-8").read() == out else print("i18n.js nu este la zi: rulează scripts/build-i18n.py") or 1)
open(dst, "w", encoding="utf-8").write(out)
print(f"i18n.js: {len(names)} limbi, {len(keys['d'])} texte, {len(keys['r'])} tipare, {len(out) // 1024} KB" + (f"; fără traducere: {', '.join(missing)}" if missing else ""))
