# Amit magad ellenőrizhetsz

A TURNIR úgy készült, hogy ne kelljen elhinned senkinek: sem a szervezőnek, sem a szervernek, sem ennek a dokumentumnak.

| Állítás | Hogyan ellenőrzöd | Mit nem fed le |
|---|---|---|
| Egy DUEL-mérkőzés eredménye az, ami le lett játszva | `duel verify meci.tdr`, vagy megnyitod a visszajátszást a játék oldalán; az archívumban ott a **Az egész torna újraellenőrzése** gomb | Nem bizonyítja, ki fogta a kontrollert |
| A bírói naplót nem írták át | `turnir verify cupa.json`; a résztvevők telefonjai maguktól összehasonlítják az ujjlenyomatot | Egy aláíratlan naplót elejétől végéig újraépíthet, akinél a fájl van |
| A napló a szervezőé | `turnir verify cupa.json --pubkey <cheia anunțată>` | A kulcsot a fájltól eltérő úton kell bejelenteni |
| A táblázat abból következik, ami történt | a `turnir verify` a műveletekből újraépíti a tornát, és összehasonlítja | Az ellenőrzés csak parancssorban létezik, az archívumban nem |
| A sorsolást nem rendezték meg előre | a `turnir verify` újraszámolja a sorrendet a felfedett szavakból | Aki nem fedi fel a szavát, nyíltan kihagyható |
| A hiányzó szelleme tisztességesen játszott | A szerver minden képkockát összevet a fájlban tárolt modellel | A szellem csak annyira jó, mint a visszajátszások, amelyekből tanult |
| A hendikeplicitet betartották | A visszajátszás hordozza a szabályokat; a szerver elutasítja azt, amelyet másképp játszottat | — |
| Egy tippet nem változtattak meg a mérkőzés után | A korábban leadott ujjlenyomatnak meg kell felelnie a felfedésnek | A nevek nem fiókok: aki előbb érkezik, azé |
| Egy botliga az, amelyiket közzétettek | `duel league … --expect <amprentă>` | — |
| Egy zsebtorna-eredmény valódi | Az oldal ellenőrzi mindkét ellenfél Ed25519-aláírását | Aki elveszíti a böngészője adatait, elveszíti a kulcsát |

## Amit senki sem ellenőrzött

- Egy torna valódi emberekkel és telefonokkal.
- A mérkőzésrelé két különböző hálózat között.
- Az Ed25519-implementáció auditorral.
- A `keygen` parancs Windowson (lefordul, de nem futtatták).
- A hang, a kommentátor és a rezgések olyan játékosokkal, akiknek szükségük van rájuk.

A nyitott problémák az [../ISSUES.md](../ISSUES.md) fájlban vannak.

<!-- traducere: hu=automat -->
