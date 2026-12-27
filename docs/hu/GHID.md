# A szervező útmutatója

Az üres laptoptól a torna archívumáig. Minden, ami következik, internet nélkül, helyi hálózaton is működik.

## 1. Telepítés

Töltsd le a rendszeredhez való binárisokat a tároló kiadási oldaláról, vagy fordítsd le magad:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. A torna létrehozása

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formátumok: `single`, `double`, `rr` (mindenki mindenkivel), `swiss`, `groups` (csoportok, utána kieséses szakasz). A DUEL-től eltérő játéknál az eredményeket a résztvevők jelentik; DUEL esetén az eredmény a visszajátszásból származik.

Opcionálisan egy aláírókulcs a bírói naplóhoz:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. A szerver indítása

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Cím | Kinek szól |
|---|---|
| `/?token=…` | bíró: mérkőzések, résztvevők, menetrend, közvetítés, napló |
| `/joc` | résztvevők, a személyes kódjukkal (a bíró oldalán látod) |
| `/pronostic` | nézők: elköteleződéses tippek |
| `/pagina` | a torna nyilvános oldala |
| `/overlay?view=…` | OBS-források: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | a játék |
| `/buzunar` | a zsebtorna (nincs kapcsolata a szerveren futó tornával) |
| `/arhiva` | a torna egyetlen HTML-fájlban |

A szerver nem használ HTTPS-t. A terem hálózatán használd, ne az interneten.

## 4. A sorsolás

Amikor egy résztvevő a személyes kódjával megnyitja a `/joc` oldalt, a telefonja magától leadja egy titkos szót ujjlenyomatként. Ha mindenki belépett:

1. A bíró oldalán a **Résztvevők** résznél nyomd meg a **Leadás lezárása** gombot. A telefonok maguktól felfedik a szavaikat.
2. Nyomd meg a **Sorsolás alkalmazása** gombot. A kiemeltek az összes szóból adódnak; a sorrendet te sem választhatod meg.
3. Nyomd meg a **Torna indítása** gombot.

Ha valaki már nem nyitja meg az oldalt, az **Alkalmazás a hiányzók nélkül** a felfedett szavakból végzi a sorsolást. Ha nem kell sorsolás, a leadások lezárása előtt indítsd el közvetlenül a tornát.

## 5. A mérkőzések

- **DUEL:** minden résztvevő a saját oldalán a mérkőzés hivatkozására kattint. Az egyik házigazda, a másik a szobakóddal csatlakozik. A végén a visszajátszás magától elmegy a tornának; a szerver újraszimulálja, és kiszámolja az eredményt.
- **Másik játék:** mindkét fél beírja az eredményt. Hivatalossá akkor válik, ha a jelentések egyeznek; ha eltérnek, a mérkőzés vitába kerül, és te döntesz.
- **Valaki hiányzik** (csoportok vagy svájci rendszer, DUEL): nyomd meg az **X hiányzik** gombot a mérkőzés kártyáján. Az ellenfél X szelleme ellen játszik. Csak akkor működik, ha X-nek már van legalább egy lejátszott mérkőzése a tornán.
- **Hendikeplicit:** a két játékos bármelyike javasolhatja a saját oldaláról. Miután mindketten leadták, a mérkőzés szabályai az ajánlatokból adódnak, és a szerver már nem fogad el másképp játszott visszajátszást. A **Licit törlése** törli.
- **Zsűri:** ha a torna létrehozásakor megadod a `--jury N` kapcsolót, a visszajátszás csak azután lesz eredmény, hogy N másik résztvevő újraszimulálta a telefonján.

## 6. Menetrend

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

A `--fair` minden fordulóban elöl szerepelteti a legkipihentebbeket. A `schedule-check` megmutatja az ütközéseket és az ugyanazon résztvevő két mérkőzése közti legrövidebb szünetet.

## 7. Közvetítés

Minden `overlay?view=…` egy böngészőforrás az OBS-hez, átlátszó háttérrel. A **Közvetítés** résznél választod ki a megjelenített mérkőzést; az **A legfontosabb mérkőzés mutatása** azt választja ki, amelynek eredménye a legtöbbet mozdít a bajnoki esélyeken. A kivetítőn játszott, telefonokkal mint kontrollerekkel vezérelt DUEL-mérkőzéshez nyisd meg a **Nagy képernyő** hivatkozást ugyanazon az oldalon.

## 8. A végén

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Az archívum egyetlen HTML-fájl a táblázattal, a naplóval, a játékkal és az összes visszajátszással; bárki megnyithatja, és újraszimulálhat minden mérkőzést. Lásd még: [VERIFICARE.md](VERIFICARE.md).

## 9. Visszalépések, jelzések és szezonok

- **Amíg a `turnir serve` fut:** a torna fájljába író terminálparancsok megtagadják a végrehajtást; állítsd le a szervert, vagy használd a bíró oldalát. Ha a fájl mégis megváltozik a lemezen (másolás, szerkesztés), a szerver újra beolvassa, és elutasítja a műveletet, hogy megismételhesd.
- **Az esemény előtt:** a `turnir doctor` ellenőrzi a portot, a helyi hálózati címet (azt, amelyet a telefonok beírnak), az órát, a lemezre írást, és hogy van-e aláíró kulcsod. A `turnir serve` mostantól a számítógép valódi címét is kiírja.
- **Egy játékos távozik vagy kizárják:** `turnir withdraw turneu.turnir „Nume”` (vagy **Visszalép** a neve mellett, a Résztvevők fülön). A hátralévő mérkőzései játék nélkül elvesznek: az ellenfél a minimális győztes eredményt kapja, a visszalépett játékos pedig addigi eredményeivel marad a tabellán. A visszalépés bekerül a naplóba, és a `turnir verify` újraépíti. A programból nem vonható vissza; ha tévedés volt, használd az előtte készített másolatot (minden visszalépés előtt készíts egyet). Ha egy mérkőzés mindkét ellenfele visszalépett, az eredményt a bíró adja meg.
- **Feladás vagy bundázott mérkőzés jelzései:** a `turnir audit turneu.turnir` beolvassa a megőrzött visszajátszásokat, és megmutatja azokat a mérkőzéseket, ahol egy játékos semmit sem nyom meg, egyáltalán nem lő, ugyanazt a gombot tartja, vagy ahol a kettejük bemenete azonos. Ezek jelzések, nem ítéletek: a visszajátszás nélküli mérkőzések (emberek jelentette eredmény) nem vizsgálhatók.
- **Mi változott két fájl között:** a `turnir diff a.turnir b.turnir` megmutatja, hogy az egyik állapot folytatja-e a másikat, vagy hol válnak szét a történetek, majd a különböző résztvevőket és mérkőzéseket.
- **Szezon:** a `turnir season --registry sezon.json t1.turnir t2.turnir …` minden versenyt a műveletek újrajátszásával ellenőriz, és a Glicko-2 értékelést egyik versenyről a következőre viszi; a nyilvántartó fájl megőrzi az értékeléseket a következő szezonra.

## Ha valami nem működik

- **Egy telefon nem éri el a szervert:** ellenőrizd a `--bind 0.0.0.0` kapcsolót, és hogy a telefon ugyanazon a hálózaton van-e; a cím a laptop IP-címe a porttal.
- **Két játékos nem tud közvetlenül összekapcsolódni:** néhány másodperc után a mérkőzés magától a szerver relén keresztül megy.
- **Egy hibás eredményt megerősítettek:** **Újranyitás**, amíg egyetlen tőle függő mérkőzésnek sincs eredménye.
- **A résztvevő piros riasztást lát a naplóról vagy a kulcsról:** a telefonja más történetet látott, mint a mostani. Állj meg, és tisztázd mindenki előtt.

<!-- traducere: hu=automat -->
