# Boti DUEL vo WebAssembly

Bota možno napísať v ktoromkoľvek jazyku, ktorý sa prekladá do WebAssembly. Stránka DUEL ho
načíta cez „Scrie-ți propriul bot” → „Joacă contra unui bot .wasm…”.

## Kontrakt

Modul nesmie vyžadovať žiadny import a musí exportovať:

| Export | Signatúra | Úloha |
| --- | --- | --- |
| `memory` | lineárna pamäť | stránka do nej zapisuje stav |
| `state` | `() -> i32` | adresa oblasti aspoň 1024 32-bitových celých čísel (zarovnané na 4) |
| `think` | `(n: i32, me: i32) -> i32` | dostane počet zapísaných čísel a to, ktorý hráč si (0 alebo 1); vracia klávesy |

Klávesy sú súčet bitov: hore 1, dole 2, vľavo 4, vpravo 8, streľba 16, úhyb 32.
„Hore“ znamená menšie y. Strela letí smerom, ktorým sa pozeráš, teda posledným smerom chôdze.

## Stav (32-bitové celé čísla)

| Index | Obsah |
| --- | --- |
| 0 | aktuálny snímok |
| 1 | 1, ak zápas skončil |
| 2 | víťaz (−1 v hre, 2 remíza) |
| 3–4 | skóre oboch hráčov |
| 5 | zostávajúce snímky pauzy medzi kolami (0 = hrá sa) |
| 6 | snímok kola |
| 7 | koľko kôl treba vyhrať |
| 8 | odohrané kolá |
| 9–16 | hráč 0: x, y, smer x, smer y, život, oneskorenie streľby, oneskorenie úhybu, prebiehajúci úhyb |
| 17–24 | hráč 1, rovnako |
| 25 | aktívne mutácie (bity) |
| 26 | kto vyberá mutáciu v pauze (2 = nikto) |
| 27 | udalosti snímku |
| 28 | počet prekážok, nasleduje 4 celé čísla pre každú (x0, y0, x1, y1) |
| za prekážkami | počet projektilov, potom (x, y, vlastník) pre každý |

Aréna má 16000 × 9000 jednotiek. Stav sa orezáva na 1024 celých čísel.

## Izolácia

- Bot beží v samostatnom vlákne (Web Worker), v module bez importov: nemôže volať nič z prehliadača.
- Súbor má najviac 1 MB a pamäť modulu najviac 16 MB.
- Ak `think` neodpovie do 400 ms alebo vyhodí chybu, bot sa zastaví a stojí na mieste do konca zápasu.
- Bot vidí stav s oneskorením jedného snímku (niekedy viac), pretože odpoveď prichádza z iného vlákna.

Replay zápasu s botom .wasm je obyčajný replay: uchováva klávesy, nie bota, takže sa overuje rovnako.

## V príkazovom riadku

Od 0.9 spúšťa `duel` botov .wasm vlastným interpretom: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Každé rozhodnutie má rozpočet 2 000 000 inštrukcií; bot, ktorý ho prekročí, stojí na mieste do konca zápasu. Výsledok je na každom stroji rovnaký.
- Interpreter nemá aritmetiku v pohyblivej rádovej čiarke: bot, ktorý ju používa, sa zastaví s jasnou správou.
- Tu bot vidí stav bez oneskorenia; na stránke s oneskorením jedného snímku. Ten istý bot preto môže na oboch miestach hrať trochu inak.

## Príklad

`examples/bot-wasm` obsahuje bota napísaného v Ruste (`no_std`, po preklade pod 600 bajtov). Zostaví sa pomocou `scripts/build-bot.sh`.

## Obťažnosť cez rozpočet

V príkazovom riadku dáva `bot.wasm@N` (napríklad `duel league 3 bot.wasm@4000 bot.wasm@200000`) botovi najviac N inštrukcií na snímok. Pod obvyklým rozpočtom (2.000.000) prekročenie bota už nezastaví: príde len o ten snímok a stojí na mieste. Ten istý bot tak bez zmeny jediného riadku kódu zoslabne alebo zosilnie a `duel bot-hash` vracia pre rôzne rozpočty rôzne odtlačky.
<!-- traducere: sk=automat -->
