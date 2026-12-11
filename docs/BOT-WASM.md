# Boți DUEL în WebAssembly

Un bot poate fi scris în orice limbaj care compilează în WebAssembly. Pagina DUEL îl
încarcă din „Scrie-ți propriul bot” → „Joacă contra unui bot .wasm…”.

## Contractul

Modulul nu are voie să ceară niciun import și trebuie să exporte:

| Export | Semnătură | Rol |
| --- | --- | --- |
| `memory` | memorie liniară | pagina scrie starea în ea |
| `state` | `() -> i32` | adresa unei zone de cel puțin 1024 de întregi pe 32 de biți (aliniată la 4) |
| `think` | `(n: i32, me: i32) -> i32` | primește câți întregi au fost scriși și ce jucător ești (0 sau 1); întoarce tastele |

Tastele sunt o sumă de biți: sus 1, jos 2, stânga 4, dreapta 8, foc 16, eschivă 32.
„Sus” înseamnă y mai mic. Focul pleacă în direcția în care privești, adică ultima direcție de mers.

## Starea (întregi pe 32 de biți)

| Indice | Conținut |
| --- | --- |
| 0 | cadrul curent |
| 1 | 1 dacă meciul s-a încheiat |
| 2 | câștigătorul (−1 în joc, 2 egal) |
| 3–4 | scorul celor doi jucători |
| 5 | cadre rămase din pauza dintre runde (0 = se joacă) |
| 6 | cadrul rundei |
| 7 | câte runde trebuie câștigate |
| 8 | runde jucate |
| 9–16 | jucătorul 0: x, y, direcția x, direcția y, viață, răgaz foc, răgaz eschivă, eschivă în curs |
| 17–24 | jucătorul 1, la fel |
| 25 | mutațiile active (biți) |
| 26 | cine alege mutația în pauză (2 = nimeni) |
| 27 | evenimentele cadrului |
| 28 | numărul de obstacole, urmat de câte 4 întregi pentru fiecare (x0, y0, x1, y1) |
| după obstacole | numărul de proiectile, apoi (x, y, proprietar) pentru fiecare |

Arena are 16000 × 9000 de unități. Starea se taie la 1024 de întregi.

## Izolarea

- Botul rulează într-un fir separat (Web Worker), într-un modul fără importuri: nu poate chema nimic din browser.
- Fișierul are cel mult 1 MB, iar memoria modulului cel mult 16 MB.
- Dacă `think` nu răspunde în 400 ms sau aruncă o eroare, botul este oprit și stă pe loc până la finalul meciului.
- Botul vede starea cu un cadru întârziere (uneori mai mult), fiindcă răspunsul vine din alt fir.

Replay-ul unui meci cu bot .wasm este un replay obișnuit: păstrează tastele, nu botul, deci se verifică la fel.

## În linia de comandă

Din 0.9, `duel` rulează boți .wasm cu un interpretor propriu: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Fiecare decizie are un buget de 2 000 000 de instrucțiuni; botul care îl depășește stă pe loc până la finalul meciului. Rezultatul este același pe orice mașină.
- Interpretorul nu are aritmetică în virgulă mobilă: un bot care o folosește este oprit cu un mesaj clar.
- Aici botul vede starea fără întârziere; în pagină, cu un cadru întârziere. Același bot poate juca puțin diferit în cele două locuri.

## Exemplu

`examples/bot-wasm` conține un bot scris în Rust (`no_std`, sub 600 de octeți compilat). Se construiește cu `scripts/build-bot.sh`.

## Dificultate prin buget

În linia de comandă, `bot.wasm@N` (de exemplu `duel league 3 bot.wasm@4000 bot.wasm@200000`) îi dă botului cel mult N instrucțiuni pe cadru. Sub bugetul obișnuit (2.000.000), o depășire nu mai oprește botul: pierde doar cadrul acela și stă pe loc. Același bot devine astfel mai slab sau mai tare fără nicio linie de cod schimbată, iar `duel bot-hash` dă amprente diferite pentru bugete diferite.
