# DUEL

Súboj jeden na jedného v aréne s prekážkami. Každý hráč má v kole tri životy, jednu paľbu a jeden úskok. Simulácia používa iba celé čísla, takže rovnaké vstupy dajú rovnaký zápas na ľubovoľnom zariadení. Odtiaľ pochádzajú overiteľné záznamy.

## Ovládanie

| | Hráč A | Hráč B |
|---|---|---|
| Pohyb | W A S D | šípky |
| Paľba | F | K |
| Úskok | G | L |

Na telefóne sa zobrazí smerový kríž a dve tlačidlá. Keď sedíš sám pri počítači, fungujú obe sady klávesov.

## Režimy

- **Proti botovi**, **dvaja hráči na jednej klávesnici**, **bot proti botovi**.
- **Cez sieť:** jeden hostí a dostane kód miestnosti, druhý vstúpi s ním. Spojenie je priame medzi prehliadačmi (WebRTC); ak sa nepodarí, zápas ide cez relé servera TURNIR. Netcode je rollback: tvoja hra nečaká na sieť.
- **Súboj s tieňom:** každý si nahrá záznam, potom odohrá polovicu proti záznamu toho druhého. Nemusíte byť online naraz.
- **Veľká obrazovka:** hra beží na projektore, telefóny sú ovládače.

## Záznamy

Po každom zápase si môžeš stiahnuť súbor `.tdr` alebo ho ukázať ako rad QR kódov. Po opätovnom otvorení sa záznam znova simuluje a zamietne sa, ak nedá výsledok, ktorý tvrdí. Zo záznamu môžeš:

- vidieť automaticky nájdené kľúčové momenty;
- **prevziať kontrolu:** dáš pauzu a od toho snímku hráš za jednu zo strán proti zaznamenaným vstupom tej druhej;
- hrať celý zápas proti záznamu jedného z hráčov;
- trénovať **ducha** (tabuľkového alebo malú sieť), ktorý napodobňuje štýl hráča.

## Voliteľné pravidlá

Hendikep (menej životov pre jednu stranu), draft pravidiel (porazený v kole si vyberie mutáciu), štyri mutácie (rýchle projektily, rýchly úskok, zmenená aréna, rýchla paľba) a výhoda rovnosti, ktorú používa hendikepová aukcia.

## Prístupnosť

- **Zvuk:** súpera a projektily počuješ stereo; výška tónu ukazuje polohu vo vertikále.
- **Poslepiačky:** bez obrazu, len podľa sluchu.
- **Hlásateľ:** hovorený komentár k zápasu (rumunčina, angličtina, maďarčina), hlasom prehliadača.
- **Hmatový režim:** jeden pulz pre projektil zľava, dva sprava, dlhšie, keď je blízko.

Nič z toho zatiaľ neskúšali nevidiaci hráči ani hráči s hluchoslepotou; ide o prvý návrh.

## Boti

- **Skript:** zoznam pravidiel v tvare `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` opisuje jazyk; stránka má editor.
- **WebAssembly:** ľubovoľný jazyk, ktorý sa kompiluje do WASM. Zmluva je v [BOT-WASM.md](../BOT-WASM.md).

## Príkazový riadok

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

UDP nie je šifrované a neoveruje súpera: používaj ho v dôveryhodnej sieti.
<!-- traducere: sk=automat -->
