#!/usr/bin/env python3
"""Ține la zi, în toate README-urile, bara de limbi, legătura spre ghidul în limba respectivă și marcajul de traducere.
Rulează din rădăcina proiectului: python3 scripts/sync-readmes.py"""
import json, os, re
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
langs = json.load(open(os.path.join(ROOT, "i18n", "langs.json"), encoding="utf-8"))
have = [c for c in langs["order"] if os.path.exists(os.path.join(ROOT, "README.md" if c == "ro" else f"README.{c}.md"))]
bar = " · ".join(f"[{langs['names'][c]}]({'README.md' if c == 'ro' else f'README.{c}.md'})" for c in have)
for c in have:
    path = os.path.join(ROOT, "README.md" if c == "ro" else f"README.{c}.md")
    t = open(path, encoding="utf-8").read()
    lines = t.split("\n")
    i = next(k for k, l in enumerate(lines[:6]) if l.startswith("[Română](README.md)"))
    lines[i] = bar
    t = "\n".join(lines)
    if c != "ro":
        if os.path.exists(os.path.join(ROOT, "docs", c, "GHID.md")):
            t = t.replace("(docs/GHID.md)", f"(docs/{c}/GHID.md)")
        if f"<!-- traducere: {c}=" not in t:
            t = t.rstrip("\n") + f"\n\n<!-- traducere: {c}=automat -->\n"
    open(path, "w", encoding="utf-8").write(t)
print(f"{len(have)} README-uri aduse la zi")
