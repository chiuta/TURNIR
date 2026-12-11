#!/usr/bin/env python3
"""Verifică mecanic traducerile unei limbi (sau ale tuturor): python3 scripts/check-translations.py [cod…]
Nu judecă limba, doar forma: numărul de texte, locurile variabile, blocurile de cod, tabelele, titlurile, legăturile."""
import json, os, re, sys
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
P = lambda *p: os.path.join(ROOT, *p)
R = lambda *p: open(P(*p), encoding="utf-8").read()
langs = json.loads(R("i18n", "langs.json"))
slots = lambda s: sorted(re.findall(r"T\(\$\d\)|\$\d", s))
fences = lambda t: re.findall(r"```.*?```", t, re.S)
DOCS = ["GHID.md", "DUEL.md", "VERIFICARE.md"]
CORE = ["ro", "en", "fr", "it", "es", "pt", "de", "hu"]

def md(problems, name, src, dst, code_same=True):
    if code_same and fences(src) != fences(dst):
        problems.append(f"{name}: blocurile de cod diferă de original (trebuie copiate neschimbate)")
    for what, rx in (("titluri", r"^#{1,4} "), ("rânduri de tabel", r"^\|"), ("puncte de listă", r"^\s*(?:[-*]|\d+\.) ")):
        a, b = len(re.findall(rx, src, re.M)), len(re.findall(rx, dst, re.M))
        if a != b:
            problems.append(f"{name}: {b} {what}, originalul are {a}")
    a, b = sorted(re.findall(r"`[^`\n]+`", src)), sorted(re.findall(r"`[^`\n]+`", dst))
    if a != b:
        lost = [x for x in set(a) if a.count(x) > b.count(x)][:4]
        problems.append(f"{name}: fragmentele de cod din text diferă de original (lipsesc sau au fost schimbate: {lost})")
    if not 0.45 < len(dst) / max(1, len(src)) < 2.2:
        problems.append(f"{name}: lungime suspectă ({len(dst)} față de {len(src)} caractere)")

def check(code):
    problems = []
    if code not in ("ro", "en", "hu") or os.path.exists(P("i18n", "app", code + ".json")):
        try:
            keys, en, t = json.loads(R("i18n", "app", "keys.json")), json.loads(R("i18n", "app", "en.json")), json.loads(R("i18n", "app", code + ".json"))
            if len(t["d"]) != len(keys["d"]) or len(t["r"]) != len(keys["r"]):
                problems.append(f"app: {len(t['d'])}/{len(keys['d'])} texte, {len(t['r'])}/{len(keys['r'])} tipare")
            else:
                for i, (a, b) in enumerate(zip(en["r"], t["r"])):
                    if slots(a) != slots(b):
                        problems.append(f"app: tiparul r[{i}] trebuie să conțină exact {slots(a)}: {b!r}")
                for i, (k, b) in enumerate(zip(keys["d"], t["d"])):
                    if not isinstance(b, str) or (k.strip() and not b.strip()):
                        problems.append(f"app: d[{i}] este gol")
                    elif (k[:1] == " ") != (b[:1] == " ") or (k[-1:] == " ") != (b[-1:] == " "):
                        problems.append(f"app: d[{i}] nu păstrează spațiul de la margine ca în {k!r}: {b!r}")
        except Exception as e:
            problems.append(f"app: {e}")
    try:
        ro, t = json.loads(R("i18n", "site", "ro.json")), json.loads(R("i18n", "site", code + ".json"))
        if set(ro) != set(t):
            problems.append(f"site: chei diferite: {sorted(set(ro) ^ set(t))[:6]}")
        problems += [f"site: {k} este gol" for k in ro if k in t and not str(t[k]).strip()]
    except Exception as e:
        problems.append(f"site: {e}")
    if code != "ro":
        try:
            md(problems, f"README.{code}.md", R("README.en.md"), R(f"README.{code}.md"))
            if f"<!-- traducere: {code}=" not in R(f"README.{code}.md"):
                problems.append(f"README.{code}.md: lipsește marcajul <!-- traducere: {code}=automat -->")
        except Exception as e:
            problems.append(f"README: {e}")
        for d in DOCS:
            try:
                dst = R("docs", code, d)
                md(problems, f"docs/{code}/{d}", R("docs", d), dst)
                for target in re.findall(r"\]\(([^)#]+\.md)\)", dst):
                    if not os.path.exists(os.path.normpath(P("docs", code, target))):
                        problems.append(f"docs/{code}/{d}: legătura {target} nu duce nicăieri")
            except Exception as e:
                problems.append(f"docs/{code}/{d}: {e}")
    return problems

codes = [a for a in sys.argv[1:] if not a.startswith("-")] or [c for c in langs["order"] if c != "ro"]
bad = 0
for c in codes:
    pr = check(c)
    bad += bool(pr)
    print(f"{c}: " + ("în regulă" if not pr else f"{len(pr)} probleme"))
    for p in pr[:40]:
        print("   " + p)
sys.exit(1 if bad else 0)
