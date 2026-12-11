#!/usr/bin/env bash
# Reconstruiește DUEL pentru browser: compilează motorul în WebAssembly și îl
# include (base64) într-o singură pagină HTML, care merge și deschisă direct din fișier.
# Cere: rustup target add wasm32-unknown-unknown
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p duel-web --target wasm32-unknown-unknown --profile web
WASM=target/wasm32-unknown-unknown/web/duel_web.wasm
python3 - "$WASM" <<'PY'
import base64, sys
b64 = base64.b64encode(open(sys.argv[1], "rb").read()).decode()
src = open("crates/duel-web/web/duel.src.html", encoding="utf-8").read()
assert src.count("/*WASM_B64*/") == 1
html = src.replace("/*WASM_B64*/", b64)
# Traducerile se pun chiar în pagină, ca jocul să rămână un singur fișier care merge și fără server.
import subprocess, sys
subprocess.run([sys.executable, "scripts/build-i18n.py"], check=True)
i18n = open("crates/turnir-cli/web/i18n.js", encoding="utf-8").read()
assert html.count("/*I18N*/") == 1 and "</script" not in i18n
html = html.replace("/*I18N*/", i18n)
open("crates/turnir-cli/web/duel.html", "w", encoding="utf-8").write(html)
# „Turneul de buzunar”: o pagină de sine stătătoare, fără server, cu același motor pentru semnături.
pocket = open("crates/duel-web/web/buzunar.src.html", encoding="utf-8").read()
assert pocket.count("/*WASM_B64*/") == 1
open("crates/turnir-cli/web/buzunar.html", "w", encoding="utf-8").write(pocket.replace("/*WASM_B64*/", b64))
print(f"crates/turnir-cli/web/duel.html: {len(html)//1024} KB (wasm {len(b64)*3//4//1024} KB)")
PY
# Pagina de prezentare folosește aceleași două fișiere.
mkdir -p site/demo
cp crates/turnir-cli/web/duel.html site/demo/duel.html
cp crates/turnir-cli/web/buzunar.html site/demo/buzunar.html
python3 scripts/build-site.py
