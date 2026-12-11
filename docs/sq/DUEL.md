# DUEL

Një duel 1 me 1 në një arenë me pengesa. Çdo lojtar ka tri jetë për raund, një zjarr dhe një shmangie. Simulimi përdor vetëm numra të plotë, ndaj të njëjtat hyrje japin të njëjtën ndeshje në çdo pajisje. Prej kësaj vijnë riprodhimet e verifikueshme.

## Komandat

| | Lojtari A | Lojtari B |
|---|---|---|
| Lëvizja | W A S D | shigjetat |
| Zjarr | F | K |
| Shmangie | G | L |

Në telefon shfaqen një kryq drejtimesh dhe dy butona. Vetëm para kompjuterit, punojnë të dyja grupet e tasteve.

## Mënyrat

- **Kundër botit**, **dy lojtarë në të njëjtën tastierë**, **bot kundër bot**.
- **Në rrjet:** njëri pret dhe merr një kod dhome, tjetri hyn me të. Lidhja është e drejtpërdrejtë mes shfletuesve (WebRTC); nëse nuk arrin, ndeshja kalon përmes relesë së serverit TURNIR. Netcode-i është rollback: loja jote nuk pret rrjetin.
- **Dueli me hijen:** secili regjistron një shirit, pastaj luan një pjesë kundër shiritit të tjetrit. Nuk është e nevojshme të jeni në linjë në të njëjtën kohë.
- **Ekran i madh:** loja ekzekutohet në projektor, telefonat janë komanda.

## Riprodhimet

Pas çdo ndeshjeje mund të shkarkosh një skedar `.tdr` ose ta shfaqësh si varg kodesh QR. Kur hapet sërish, riprodhimi risimulohet dhe refuzohet nëse nuk jep rezultatin që pretendon. Nga një riprodhim mund të:

- shohësh momentet kryesore të gjetura automatikisht;
- **marrësh kontrollin:** vendos pauzë dhe luan ti njërën palë nga ai kuadër, kundër hyrjeve të regjistruara të palës tjetër;
- luash gjithë ndeshjen kundër shiritit të njërit nga lojtarët;
- stërvitësh një **hije** (tabelë ose rrjet i vogël) që imiton stilin e një lojtari.

## Rregulla opsionale

Handikap (më pak jetë për njërën palë), draft rregullash (humbësi i raundit zgjedh një mutacion), katër mutacione (predha të shpejta, shmangie e shpejtë, arenë e ndryshuar, zjarr i shpejtë) dhe avantazhi i barazisë, përdorur nga ankandi i handikapit.

## Aksesueshmëria

- **Zëri:** kundërshtari dhe predhat dëgjohen në stereo; lartësia e tingullit tregon pozicionin vertikal.
- **Në errësirë:** pa pamje, vetëm me dëgjim.
- **Komentatori:** komentim i folur i ndeshjes (rumanisht, anglisht, hungarisht), me zërin e shfletuesit.
- **Prekës:** një puls për një predhë nga e majta, dy për të djathtën, më të gjatë kur është afër.

Asnjëra prej tyre nuk është provuar ende nga lojtarë të verbër ose me shurdhverbëri; janë një propozim i parë.

## Bote

- **Skript:** një listë rregullash të formës `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` përshkruan gjuhën; faqja ka një editor.
- **WebAssembly:** çdo gjuhë që kompilohet në WASM. Kontrata është te [../BOT-WASM.md](../BOT-WASM.md).

## Vija e komandës

```sh
duel demo --a 3 --b 1 --replay meci.tdr       # meci printr-o rețea simulată
duel host / duel join <adresă:port>           # meci prin UDP
duel verify meci.tdr                          # resimulare
duel highlights meci.tdr                      # momente-cheie
duel league 1 3 bot1.bot bot2.wasm           # ligă de boți, cu amprentă reproductibilă
duel ghost train --player Ana -o ana.ghost meci1.tdr meci2.tdr
duel branch bază.tdr ramură.tdr               # verifică o ramură „preia controlul”
duel style --player Ana --candidate nou.tdr vechi1.tdr vechi2.tdr
duel anthem meci.tdr -o imn.mid               # imnul meciului, fișier MIDI
duel help                                     # lista completă
```

UDP-ja nuk është e enkriptuar dhe nuk vërteton kundërshtarin: përdore në një rrjet të besuar.
<!-- traducere: sq=automat -->
