# Translating TURNIR into one language

You translate TURNIR (an e-sports tournament platform with its own 1v1 game, DUEL) into ONE target language, given to you as a language code. Work only inside `/home/claude/turnir`. Write files with your file tools; never print translations in your answer.

## Rules for every file

- Translate from the Romanian source; use the English text as a second reference where one is given.
- Write as a native speaker would: natural, plain, concise. Not word for word. Informal "you" where the language has a natural informal register for software (as English/Romanian do here).
- NEVER translate or alter: product names (TURNIR, DUEL, OBS, GitHub, Rust, WebAssembly, Ed25519, Brier, Elo, Glicko-2, QR, MIDI, HTTPS, UDP, WebRTC), the series name „fără frontiere”, commands, flags, file names, paths, URLs, code in backticks, fenced code blocks (copy them byte for byte, including the Romanian words and comments inside them), numbers, the tokens `$1` `$2` `$3` and `T($1)`.
- Script: uk, ru, bg, mk, rue use Cyrillic; sr uses Serbian Cyrillic; el Greek; hy Armenian; yi Yiddish in Hebrew script (right-to-left); crh Crimean Tatar in Latin script; rmy Vlax Romani in Latin script; la Latin; eo Esperanto.
- For a technical term with no settled word in the target language (common for rmy, crh, rue, yi, la), keep the international/English term rather than inventing one.
- Portuguese is European Portuguese.

## The files (your task message says which of these apply to your language `<c>`)

1. **App interface** — source `i18n/app/_source.json`: `d` is a list of 201 `{ro, en}` strings, `r` a list of 36 `{ro_pattern, en}` templates. Write `i18n/app/<c>.json` as `{"d": [201 strings], "r": [36 strings]}` in the SAME ORDER. A `d` string that starts or ends with a space in `ro` must start/end with a space too. Each `r` template must contain exactly the same `$n` / `T($n)` tokens as its `en` template (you may reorder them). Short UI labels must stay short.
2. **Presentation page** — sources `i18n/site/ro.json` and `i18n/site/en.json` (91 keys). Write `i18n/site/<c>.json` with the same keys.
3. **README** — source `README.en.md`. Write `README.<c>.md`. Keep line 3 (the language bar), the image line, all links and the code block unchanged. Change the last list item (“Full README (Romanian)”) only by translating its label. Append as the very last line: `<!-- traducere: <c>=automat -->`.
4. **Docs** — sources `docs/GHID.md`, `docs/DUEL.md`, `docs/VERIFICARE.md` (Romanian). Write `docs/<c>/GHID.md`, `docs/<c>/DUEL.md`, `docs/<c>/VERIFICARE.md`. Keep headings, lists and tables in the same shape (same number of headings, list items and table rows), and every inline code fragment in backticks byte-identical (do not translate words inside backticks, do not add or remove backticks). Button labels in **bold** (e.g. **Închide depunerile**) are the Romanian UI labels: translate them as you translated the same label in the app interface (if you did part 1), otherwise translate naturally. Links between these three docs stay as they are (`VERIFICARE.md`); links to `BOT-WASM.md` and `ISSUES.md` become `../BOT-WASM.md` and `../ISSUES.md` (those two exist only in Romanian). Append as the very last line of each: `<!-- traducere: <c>=automat -->`.

## Finish

Run `python3 scripts/check-translations.py <c>` from `/home/claude/turnir` and fix every problem it reports that concerns the parts you were asked to do (problems about parts you were not asked to do can be ignored). Do not edit any file other than the ones listed above for your language. Do not run git.

Final answer: the list of files written, the last output of the check, and at most 5 lines of doubts (terms you kept in English, things a native speaker should look at). Nothing else.
