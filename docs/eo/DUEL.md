# DUEL

Duelo unu kontraŭ unu en areno kun malhelpoj. Ĉiu ludanto havas tri vivojn por raŭndo, unu pafon kaj unu evitadon. La simulado uzas nur entjerojn, do la samaj enigoj donas la saman matĉon sur iu ajn aparato. El tio venas la kontroleblaj reludoj.

## Regiloj

| | Ludanto A | Ludanto B |
|---|---|---|
| Movo | W A S D | sagoj |
| Pafo | F | K |
| Evito | G | L |

Sur telefono aperas kruco de direktoj kaj du butonoj. Sola antaŭ la komputilo, ambaŭ aroj de klavoj funkcias.

## Reĝimoj

- **Kontraŭ la roboto**, **du ludantoj ĉe la sama klavaro**, **roboto kontraŭ roboto**.
- **En la reto:** unu gastigas kaj ricevas ĉambran kodon, la alia eniras per ĝi. La ligo estas rekta inter la retumiloj (WebRTC); se ĝi malsukcesas, la matĉo pasas tra la relajso de la servilo de TURNIR. La netcode estas rollback: via ludo ne atendas la reton.
- **Duelo kun la ombro:** ĉiu registras bendon, poste ludas unu parton kontraŭ la bendo de la alia. Vi ne devas esti konektitaj samtempe.
- **Granda ekrano:** la ludo funkcias sur projekciilo, la telefonoj estas stiriloj.

## Reludoj

Post ĉiu matĉo vi povas elŝuti dosieron `.tdr` aŭ montri ĝin kiel vicon de QR-kodoj. Remalfermita, la reludo estas resimulata kaj malakceptata, se ĝi ne donas la rezulton, kiun ĝi asertas. El reludo vi povas:

- vidi la ŝlosilajn momentojn trovitajn aŭtomate;
- **transpreni la stiron:** vi paŭzigas kaj ludas mem unu el la flankoj ekde tiu kadro, kontraŭ la registritaj enigoj de la alia;
- ludi la tutan matĉon kontraŭ la bendo de unu el la ludantoj;
- trejni **fantomon** (tabelo aŭ malgranda reto), kiu imitas la stilon de ludanto.

## Laŭvolaj reguloj

Handikapo (malpli da vivoj por unu flanko), regula skizo (la perdinto de la raŭndo elektas mutacion), kvar mutacioj (rapidaj kugloj, rapida evito, ŝanĝita areno, rapida pafo) kaj avantaĝo de la egaleco, uzata de la handikapa aŭkcio.

## Alirebleco

- **Sono:** la kontraŭulo kaj la kugloj aŭdiĝas stereofone; la tonalto montras la pozicion vertikale.
- **Blinde:** sen bildo, nur laŭ aŭdo.
- **Rakontanto:** parola komentario de la matĉo (rumana, angla, hungara), per la voĉo de la retumilo.
- **Tuŝa:** unu pulso por kuglo de maldekstre, du por dekstre, pli longaj kiam ĝi estas proksima.

Neniu el ĉi tiuj ankoraŭ estis provita de blindaj aŭ surdblindaj ludantoj; ili estas unua propono.

## Robotoj

- **Skripto:** listo de reguloj de la formo `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` priskribas la lingvon; la paĝo havas redaktilon.
- **WebAssembly:** ajna lingvo, kiu kompilas al WASM. La kontrakto estas en [BOT-WASM.md](../BOT-WASM.md).

## Komandlinio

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

UDP ne estas ĉifrita kaj ne aŭtentikigas la kontraŭulon: uzu ĝin en fidinda reto.
<!-- traducere: eo=automat -->
