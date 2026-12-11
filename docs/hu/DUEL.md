# DUEL

Egy az egy elleni párbaj akadályos arénában. Minden játékosnak három élete van körönként, egy lövése és egy kitérése. A szimuláció csak egész számokat használ, ezért ugyanazok a bemenetek bármelyik eszközön ugyanazt a mérkőzést adják. Ebből jönnek az ellenőrizhető visszajátszások.

## Irányítás

| | A játékos | B játékos |
|---|---|---|
| Mozgás | W A S D | nyilak |
| Lövés | F | K |
| Kitérés | G | L |

Telefonon egy iránykereszt és két gomb jelenik meg. Egyedül a számítógép előtt mindkét billentyűkészlet működik.

## Módok

- **A bot ellen**, **két játékos egy billentyűzeten**, **bot a bot ellen**.
- **Hálózaton:** az egyik házigazda, és szobakódot kap, a másik azzal csatlakozik. A kapcsolat közvetlen a böngészők között (WebRTC); ha nem sikerül, a mérkőzés a TURNIR szerverének relén megy át. A netcode rollback: a saját játékod nem vár a hálózatra.
- **Árnyékpárbaj:** mindenki felvesz egy szalagot, aztán egy menetet játszik a másik szalagja ellen. Nem kell egyszerre kapcsolódva lennetek.
- **Nagy képernyő:** a játék a kivetítőn fut, a telefonok a kontrollerek.

## Visszajátszások

Bármelyik mérkőzés után letölthetsz egy `.tdr` fájlt, vagy megmutathatod QR-kódok sorozataként. Újra megnyitva a visszajátszást újraszimulálja a rendszer, és elutasítja, ha nem azt az eredményt adja, amit állít. Egy visszajátszásból:

- megnézheted az automatikusan megtalált kulcspillanatokat;
- **átveheted az irányítást:** szünetet kérsz, és te játszod az egyik felet attól a képkockától, a másik felének rögzített bemenetei ellen;
- végigjátszhatod az egész mérkőzést az egyik játékos szalagja ellen;
- taníthatsz egy **szellemet** (táblázat vagy kis hálózat), amely egy játékos stílusát utánozza.

## Opcionális szabályok

Hendikep (az egyik félnek kevesebb élet), szabályválasztás (a kör vesztese mutációt választ), négy mutáció (gyors lövedékek, gyors kitérés, megváltozott aréna, gyorstüzelés) és a páros előnye, amelyet a hendikeplicit használ.

## Hozzáférhetőség

- **Hang:** az ellenfél és a lövedékek sztereóban hallhatók; a hang magassága a függőleges helyzetet mutatja.
- **Vakon:** kép nélkül, csak hallás alapján.
- **Kommentátor:** felolvasott mérkőzéskommentár (román, angol, magyar) a böngésző hangjával.
- **Tapintható:** egy impulzus a balról jövő lövedékre, kettő a jobbról jövőre, közelben hosszabbak.

Ezeket még nem próbálták ki látássérült vagy siketvak játékosok; ez egy első javaslat.

## Botok

- **Szkript:** szabályok listája `când pericol și eschiva == 0 : lateral eschiva` alakban. A `duel script-help` leírja a nyelvet; az oldalon van szerkesztő.
- **WebAssembly:** bármely nyelv, amely WASM-ra fordít. A szerződés a [../BOT-WASM.md](../BOT-WASM.md) fájlban van.

## Parancssor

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

Az UDP nincs titkosítva, és nem hitelesíti az ellenfelet: megbízható hálózaton használd.

<!-- traducere: hu=automat -->
