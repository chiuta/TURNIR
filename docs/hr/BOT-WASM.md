# DUEL botovi u WebAssemblyju

Bot se može napisati u bilo kojem jeziku koji se prevodi u WebAssembly. Stranica DUEL učitava ga
preko „Napiši vlastitog bota” → „Igraj protiv .wasm bota…”.

## Ugovor

Modul ne smije tražiti nikakav import i mora izvoziti:

| Izvoz | Potpis | Uloga |
| --- | --- | --- |
| `memory` | linearna memorija | stranica u nju upisuje stanje |
| `state` | `() -> i32` | adresa područja od najmanje 1024 cijela broja od 32 bita (poravnato na 4) |
| `think` | `(n: i32, me: i32) -> i32` | prima koliko je cijelih brojeva upisano i koji si igrač (0 ili 1); vraća tipke |

Tipke su zbroj bitova: gore 1, dolje 2, lijevo 4, desno 8, paljba 16, izbjegavanje 32.
„Gore” znači manji y. Paljba ide u smjeru u kojem gledaš, tj. u posljednjem smjeru kretanja.

## Stanje (cijeli brojevi od 32 bita)

| Indeks | Sadržaj |
| --- | --- |
| 0 | trenutni kadar |
| 1 | 1 ako je meč završen |
| 2 | pobjednik (−1 u igri, 2 neriješeno) |
| 3–4 | rezultat dvaju igrača |
| 5 | preostali kadrovi pauze između rundi (0 = igra se) |
| 6 | kadar runde |
| 7 | koliko rundi treba osvojiti |
| 8 | odigrane runde |
| 9–16 | igrač 0: x, y, smjer x, smjer y, život, odmor paljbe, odmor izbjegavanja, izbjegavanje u tijeku |
| 17–24 | igrač 1, isto |
| 25 | aktivne mutacije (biti) |
| 26 | tko bira mutaciju u pauzi (2 = nitko) |
| 27 | događaji kadra |
| 28 | broj prepreka, a zatim po 4 cijela broja za svaku (x0, y0, x1, y1) |
| nakon prepreka | broj projektila, zatim (x, y, vlasnik) za svaki |

Arena je velika 16000 × 9000 jedinica. Stanje se reže na 1024 cijela broja.

## Izolacija

- Bot se izvršava u zasebnoj niti (Web Worker), u modulu bez importa: ne može pozvati ništa iz preglednika.
- Datoteka ima najviše 1 MB, a memorija modula najviše 16 MB.
- Ako `think` ne odgovori u 400 ms ili baci grešku, bot se zaustavlja i miruje do kraja meča.
- Bot vidi stanje s jednim kadrom zakašnjenja (ponekad i više), jer odgovor dolazi iz druge niti.

Snimka meča s .wasm botom obična je snimka: čuva tipke, a ne bota, pa se provjerava na isti način.

## U naredbenom retku

Od 0.9 `duel` izvršava .wasm botove vlastitim interpreterom: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Svaka odluka ima proračun od 2 000 000 instrukcija; bot koji ga prekorači miruje do kraja meča. Rezultat je isti na svakom računalu.
- Interpreter nema aritmetiku s pomičnim zarezom: bot koji je koristi zaustavlja se uz jasnu poruku.
- Ovdje bot vidi stanje bez zakašnjenja; na stranici s jednim kadrom zakašnjenja. Isti bot može igrati malo drukčije na ta dva mjesta.

## Primjer

`examples/bot-wasm` sadrži bota napisanog u Rustu (`no_std`, prevedeno manje od 600 bajtova). Gradi se pomoću `scripts/build-bot.sh`.

## Težina putem proračuna

U naredbenom retku `bot.wasm@N` (npr. `duel league 3 bot.wasm@4000 bot.wasm@200000`) botu daje najviše N instrukcija po kadru. Ispod uobičajenog proračuna (2.000.000) prekoračenje više ne zaustavlja bota: gubi samo taj kadar i miruje. Isti bot tako postaje slabiji ili jači bez izmjene ijedne linije koda, a `duel bot-hash` daje različite otiske za različite proračune.
<!-- traducere: hr=automat -->
