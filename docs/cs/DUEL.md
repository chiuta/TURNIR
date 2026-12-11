# DUEL

Souboj jeden na jednoho v aréně s překážkami. Každý hráč má tři životy na kolo, jednu střelu a jeden úhyb. Simulace používá jen celá čísla, takže stejné vstupy dají stejný zápas na jakémkoli zařízení. Odtud pocházejí ověřitelné záznamy.

## Ovládání

| | Hráč A | Hráč B |
|---|---|---|
| Pohyb | W A S D | šipky |
| Střelba | F | K |
| Úhyb | G | L |

Na telefonu se objeví kříž směrů a dvě tlačítka. Když sedíš u počítače sám, fungují obě sady kláves.

## Režimy

- **Proti botovi**, **dva hráči na jedné klávesnici**, **bot proti botovi**.
- **Po síti:** jeden hostí a dostane kód místnosti, druhý s ním vstoupí. Spojení vede přímo mezi prohlížeči (WebRTC); pokud se nepodaří, zápas jde přes relay serveru TURNIR. Netcode je rollback: tvá hra nečeká na síť.
- **Souboj se stínem:** každý si nahraje pásku a pak odehraje jedno kolo proti pásce druhého. Nemusíte být online ve stejnou dobu.
- **Velká obrazovka:** hra běží na projektoru, telefony jsou ovladače.

## Záznamy

Po každém zápase si můžeš stáhnout soubor `.tdr` nebo ho ukázat jako řadu QR kódů. Po opětovném otevření se záznam znovu odsimuluje a je odmítnut, pokud nedá výsledek, který tvrdí. Ze záznamu můžeš:

- vidět automaticky nalezené klíčové okamžiky;
- **převzít řízení:** zapauzuješ a od toho snímku hraješ jednu ze stran sám, proti zaznamenaným vstupům té druhé;
- odehrát celý zápas proti pásce jednoho z hráčů;
- natrénovat **ducha** (tabulku nebo malou síť), který napodobuje styl hráče.

## Volitelná pravidla

Handicap (méně životů pro jednu stranu), výběr pravidel (poražený v kole si vybere mutaci), čtyři mutace (rychlé střely, rychlý úhyb, změněná aréna, rychlá střelba) a výhoda rovného, kterou využívá handicapová aukce.

## Přístupnost

- **Zvuk:** soupeř a střely jsou slyšet ve stereu; výška tónu ukazuje polohu ve svislé ose.
- **Naslepo:** bez obrazu, jen podle sluchu.
- **Hlasatel:** mluvený komentář zápasu (rumunsky, anglicky, maďarsky), hlasem prohlížeče.
- **Hmatový režim:** jeden pulz pro střelu zleva, dva pro střelu zprava, delší, když je blízko.

Nic z toho dosud nevyzkoušeli nevidomí hráči ani hráči s hluchoslepotou; je to první návrh.

## Boti

- **Skript:** seznam pravidel ve tvaru `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` popisuje jazyk; stránka má editor.
- **WebAssembly:** libovolný jazyk, který se kompiluje do WASM. Smlouva je v [BOT-WASM.md](../BOT-WASM.md).

## Příkazová řádka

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

UDP není šifrované a neověřuje soupeře: používej ho v důvěryhodné síti.

<!-- traducere: cs=automat -->
