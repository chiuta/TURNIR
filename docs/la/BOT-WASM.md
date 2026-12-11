# Bots DUEL in WebAssembly

Bot in quavis lingua scribi potest quae in WebAssembly compilatur. Pagina DUEL eum
ex «Scribe tuum bot» → «Lude contra bot .wasm…» onerat.

## Pactum

Modulus nullam importationem petere potest et haec exportare debet:

| Export | Signatura | Munus |
| --- | --- | --- |
| `memory` | memoria linearis | pagina statum in ea scribit |
| `state` | `() -> i32` | adresse zonae saltem 1024 integrorum 32 bitorum (ad 4 aptatae) |
| `think` | `(n: i32, me: i32) -> i32` | accipit quot integri scripti sint et qui lusor sis (0 vel 1); claves reddit |

Claves sunt summa bitorum: sursum 1, deorsum 2, sinistrorsum 4, dextrorsum 8, ictus 16, vitatio 32.
«Sursum» significat y minus. Ictus in partem emittitur quo spectas, id est in ultimam partem motus.

## Status (integri 32 bitorum)

| Index | Contentum |
| --- | --- |
| 0 | tabula currens |
| 1 | 1 si certamen finitum est |
| 2 | victor (−1 in ludo, 2 aequum) |
| 3–4 | numerus duorum lusorum |
| 5 | tabulae reliquae ex intervallo inter circuitus (0 = ludetur) |
| 6 | tabula circuitus |
| 7 | quot circuitus vincendi sint |
| 8 | circuitus lusi |
| 9–16 | lusor 0: x, y, pars x, pars y, vita, mora ictus, mora vitationis, vitatio in cursu |
| 17–24 | lusor 1, similiter |
| 25 | mutationes activae (bits) |
| 26 | quis in intervallo mutationem eligat (2 = nemo) |
| 27 | eventus tabulae |
| 28 | numerus obstaculorum, quem sequuntur 4 integri pro quoque (x0, y0, x1, y1) |
| post obstacula | numerus proiectorum, deinde (x, y, dominus) pro quoque |

Harena 16000 × 9000 unitates habet. Status ad 1024 integros praecciditur.

## Separatio

- Bot in filo separato (Web Worker) currit, in modulo sine importationibus: nihil ex navigatro vocare potest.
- Fasciculus maximum 1 MB habet, memoria moduli maximum 16 MB.
- Si `think` intra 400 ms non respondet aut errorem iacit, bot sistitur et usque ad finem certaminis immotus manet.
- Bot statum cum una tabula morae videt (interdum pluribus), quia responsum ex alio filo venit.

Repetitio certaminis cum bot .wasm repetitio communis est: claves servat, non bot, itaque eodem modo verificatur.

## In linea mandatorum

Ab 0.9, `duel` bots .wasm cum interprete proprio exsequitur: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Cuique decisioni praebentur 2 000 000 instructionum; bot qui id excedit usque ad finem certaminis immotus manet. Eventus in qualibet machina idem est.
- Interpres arithmeticam cum puncto mobili non habet: bot qui eam adhibet cum nuntio claro sistitur.
- Hic bot statum sine mora videt; in pagina, cum una tabula morae. Idem bot in duobus locis paulum aliter ludere potest.

## Exemplum

`examples/bot-wasm` bot in Rust scriptum continet (`no_std`, minus quam 600 octetorum compilatum). Aedificatur per `scripts/build-bot.sh`.

## Difficultas per sumptum

In linea mandatorum, `bot.wasm@N` (exempli gratia `duel league 3 bot.wasm@4000 bot.wasm@200000`) bot maximum N instructiones per tabulam dat. Infra sumptum usitatum (2.000.000), excessus bot non iam sistit: tabulam illam tantum amittit et immotus manet. Sic idem bot infirmior aut fortior fit nulla linea codicis mutata, et `duel bot-hash` pro sumptibus diversis digitos diversos dat.
<!-- traducere: la=automat -->
