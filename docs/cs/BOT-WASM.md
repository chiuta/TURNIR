# Boti DUEL ve WebAssembly

Bota lze napsat v jakémkoli jazyce, který se překládá do WebAssembly. Stránka DUEL ho
načte přes „Scrie-ți propriul bot” → „Joacă contra unui bot .wasm…”.

## Kontrakt

Modul nesmí vyžadovat žádný import a musí exportovat:

| Export | Signatura | Účel |
| --- | --- | --- |
| `memory` | lineární paměť | stránka do ní zapisuje stav |
| `state` | `() -> i32` | adresa oblasti nejméně 1024 32bitových celých čísel (zarovnané na 4) |
| `think` | `(n: i32, me: i32) -> i32` | dostane počet zapsaných čísel a to, který hráč jsi (0 nebo 1); vrací klávesy |

Klávesy jsou součet bitů: nahoru 1, dolů 2, vlevo 4, vpravo 8, střelba 16, úhyb 32.
„Nahoru“ znamená menší y. Střela letí směrem, kterým se díváš, tedy posledním směrem chůze.

## Stav (32bitová celá čísla)

| Index | Obsah |
| --- | --- |
| 0 | aktuální snímek |
| 1 | 1, pokud zápas skončil |
| 2 | vítěz (−1 ve hře, 2 remíza) |
| 3–4 | skóre obou hráčů |
| 5 | zbývající snímky pauzy mezi koly (0 = hraje se) |
| 6 | snímek kola |
| 7 | kolik kol je třeba vyhrát |
| 8 | odehraná kola |
| 9–16 | hráč 0: x, y, směr x, směr y, život, prodleva střelby, prodleva úhybu, probíhající úhyb |
| 17–24 | hráč 1, stejně |
| 25 | aktivní mutace (bity) |
| 26 | kdo vybírá mutaci v pauze (2 = nikdo) |
| 27 | události snímku |
| 28 | počet překážek, následuje 4 celá čísla pro každou (x0, y0, x1, y1) |
| za překážkami | počet projektilů, pak (x, y, vlastník) pro každý |

Aréna má 16000 × 9000 jednotek. Stav se ořezává na 1024 celých čísel.

## Izolace

- Bot běží v samostatném vlákně (Web Worker), v modulu bez importů: nemůže volat nic z prohlížeče.
- Soubor má nejvýše 1 MB a paměť modulu nejvýše 16 MB.
- Pokud `think` neodpoví do 400 ms nebo vyhodí chybu, bot se zastaví a stojí na místě do konce zápasu.
- Bot vidí stav se zpožděním jednoho snímku (někdy víc), protože odpověď přichází z jiného vlákna.

Replay zápasu s botem .wasm je obyčejný replay: uchovává klávesy, ne bota, takže se ověřuje stejně.

## V příkazové řádce

Od 0.9 spouští `duel` boty .wasm vlastním interpretem: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Každé rozhodnutí má rozpočet 2 000 000 instrukcí; bot, který ho překročí, stojí na místě do konce zápasu. Výsledek je na každém stroji stejný.
- Interpret nemá aritmetiku v plovoucí řádové čárce: bot, který ji používá, se zastaví s jasnou zprávou.
- Tady bot vidí stav bez zpoždění; na stránce se zpožděním jednoho snímku. Stejný bot proto může na obou místech hrát trochu jinak.

## Příklad

`examples/bot-wasm` obsahuje bota napsaného v Rustu (`no_std`, po překladu pod 600 bajtů). Sestaví se pomocí `scripts/build-bot.sh`.

## Obtížnost přes rozpočet

V příkazové řádce dává `bot.wasm@N` (například `duel league 3 bot.wasm@4000 bot.wasm@200000`) botovi nejvýše N instrukcí na snímek. Pod obvyklým rozpočtem (2.000.000) překročení bota už nezastaví: přijde jen o ten snímek a stojí na místě. Stejný bot tak bez změny jediného řádku kódu zeslábne nebo zesílí a `duel bot-hash` vrací pro různé rozpočty různé otisky.
<!-- traducere: cs=automat -->
