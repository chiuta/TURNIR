# Što možeš provjeriti sam/a

TURNIR je napravljen tako da ne moraš vjerovati nikome: ni organizatoru, ni poslužitelju, ni ovom dokumentu.

| Tvrdnja | Kako provjeriš | Što ne pokriva |
|---|---|---|
| Rezultat DUEL meča je onaj koji je odigran | `duel verify meci.tdr`, ili otvoriš snimku na stranici igre; arhiva ima gumb **Ponovno provjeri cijeli turnir** | Ne dokazuje tko je držao kontroler |
| Sudački dnevnik nije prepisan | `turnir verify cupa.json`; telefoni sudionika sami uspoređuju otisak | Nepotpisani dnevnik može iznova izraditi svatko tko ima datoteku |
| Dnevnik pripada organizatoru | `turnir verify cupa.json --pubkey <cheia anunțată>` | Ključ se mora najaviti drugim putem, a ne u datoteci |
| Turnirska tablica proizlazi iz onoga što se dogodilo | `turnir verify` ponovno gradi turnir iz operacija i uspoređuje ga | Provjera postoji samo u naredbenom retku, ne i u arhivi |
| Ždrijeb nije namješten | `turnir verify` ponovno izračunava redoslijed iz otkrivenih riječi | Tko ne otkrije svoju riječ može biti izostavljen, na vidjelu |
| Duh odsutnog igrao je pošteno | Poslužitelj uspoređuje svaki okvir s modelom pohranjenim u datoteci | Duh je dobar koliko i snimke iz kojih je učio |
| Dražba hendikepa je poštovana | Snimka nosi pravila; poslužitelj odbija onu odigranu drukčije | — |
| Prognoza nije promijenjena nakon meča | Otisak predan prije mora odgovarati otkrivanju | Imena nisu računi: tko prvi dođe, njegovo je |
| Liga botova je ona objavljena | `duel league … --expect <amprentă>` | — |
| Rezultat džepnog turnira je stvaran | Stranica provjerava Ed25519 potpise obaju protivnika | Tko izgubi podatke preglednika, gubi ključ |

## Što nitko nije provjerio

- Turnir sa stvarnim ljudima i telefonima.
- Relej meča između dviju različitih mreža.
- Implementaciju Ed25519 od strane revizora.
- Naredbu `keygen` na Windowsu (kompilira se, nije pokrenuta).
- Zvuk, komentatora i vibracije, s igračima kojima trebaju.

Otvorena pitanja nalaze se u [ISSUES.md](../ISSUES.md).
<!-- traducere: hr=automat -->
