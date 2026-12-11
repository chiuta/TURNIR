# DUEL botok WebAssemblyben

Bot bármilyen, WebAssemblyre fordítható nyelven írható. A DUEL oldal a „Írd meg a saját botodat” → „Játssz egy .wasm bot ellen…” menüpontból tölti be.

## A szerződés

A modul nem kérhet semmilyen importot, és exportálnia kell:

| Export | Szignatúra | Szerep |
| --- | --- | --- |
| `memory` | lineáris memória | az oldal ebbe írja az állapotot |
| `state` | `() -> i32` | legalább 1024 darab 32 bites egész szám területének címe (4 bájtra igazítva) |
| `think` | `(n: i32, me: i32) -> i32` | megkapja, hány egész szám lett beírva, és melyik játékos vagy (0 vagy 1); a billentyűket adja vissza |

A billentyűk bitek összege: fel 1, le 2, balra 4, jobbra 8, tűz 16, kitérés 32.
A „fel” kisebb y-t jelent. A lövés abba az irányba megy, amerre nézel, vagyis az utolsó mozgásirányba.

## Az állapot (32 bites egészek)

| Index | Tartalom |
| --- | --- |
| 0 | az aktuális képkocka |
| 1 | 1, ha a meccs véget ért |
| 2 | a győztes (−1 játék közben, 2 döntetlen) |
| 3–4 | a két játékos pontszáma |
| 5 | a körök közti szünetből hátralévő képkockák (0 = játék folyik) |
| 6 | a kör képkockája |
| 7 | hány kört kell nyerni |
| 8 | lejátszott körök |
| 9–16 | 0. játékos: x, y, x irány, y irány, élet, tűz várakozás, kitérés várakozás, kitérés folyamatban |
| 17–24 | 1. játékos, ugyanígy |
| 25 | aktív mutációk (bitek) |
| 26 | ki választ mutációt a szünetben (2 = senki) |
| 27 | a képkocka eseményei |
| 28 | az akadályok száma, utána mindegyikhez 4 egész (x0, y0, x1, y1) |
| az akadályok után | a lövedékek száma, majd mindegyikhez (x, y, tulajdonos) |

Az aréna 16000 × 9000 egység. Az állapotot 1024 egésznél levágjuk.

## Elszigetelés

- A bot külön szálon (Web Worker) fut, import nélküli modulban: a böngészőből semmit nem hívhat meg.
- A fájl legfeljebb 1 MB, a modul memóriája legfeljebb 16 MB lehet.
- Ha a `think` 400 ms-on belül nem válaszol, vagy hibát dob, a bot leáll, és a meccs végéig egy helyben áll.
- A bot az állapotot egy képkockányi késéssel látja (néha többel), mert a válasz másik szálról érkezik.

A .wasm botos meccs visszajátszása közönséges visszajátszás: a billentyűket őrzi meg, nem a botot, ezért ugyanúgy ellenőrizhető.

## Parancssorban

A 0.9 óta a `duel` saját értelmezővel futtat .wasm botokat: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Minden döntésre 2 000 000 utasítás jut; az a bot, amelyik túllépi, a meccs végéig egy helyben áll. Az eredmény minden gépen ugyanaz.
- Az értelmezőben nincs lebegőpontos aritmetika: az ilyet használó botot érthető üzenettel leállítja.
- Itt a bot késés nélkül látja az állapotot; az oldalon egy képkockányi késéssel. Ugyanaz a bot a két helyen kicsit másképp játszhat.

## Példa

Az `examples/bot-wasm` egy Rustban írt botot tartalmaz (`no_std`, lefordítva 600 bájt alatt). A `scripts/build-bot.sh` építi.

## Nehézség a költségkereten át

Parancssorban a `bot.wasm@N` (például `duel league 3 bot.wasm@4000 bot.wasm@200000`) legfeljebb N utasítást ad a botnak képkockánként. A szokásos keret (2 000 000) alatt a túllépés már nem állítja le a botot: csak azt a képkockát veszíti el, és egy helyben marad. Így ugyanaz a bot gyengébb vagy erősebb lesz egyetlen kódsor módosítása nélkül, a `duel bot-hash` pedig különböző keretekhez különböző ujjlenyomatot ad.
<!-- traducere: hu=automat -->
