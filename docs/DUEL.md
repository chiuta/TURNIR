# DUEL

Un duel 1 la 1 într-o arenă cu obstacole. Fiecare jucător are trei vieți pe rundă, un foc și o eschivă. Simularea folosește doar numere întregi, deci aceleași intrări dau același meci pe orice dispozitiv. Din asta vin replay-urile verificabile.

## Comenzi

| | Jucătorul A | Jucătorul B |
|---|---|---|
| Mișcare | W A S D | săgeți |
| Foc | F | K |
| Eschivă | G | L |

Pe telefon apar o cruce de direcții și două butoane. Singur în fața calculatorului, merg ambele seturi de taste.

## Moduri

- **Contra botului**, **doi jucători la aceeași tastatură**, **bot contra bot**.
- **În rețea:** unul găzduiește și primește un cod de cameră, celălalt intră cu el. Legătura este directă între browsere (WebRTC); dacă nu reușește, meciul trece prin releul serverului TURNIR. Netcode-ul este rollback: jocul tău nu așteaptă rețeaua.
- **Duelul cu umbra:** fiecare își înregistrează o bandă, apoi joacă o manșă contra benzii celuilalt. Nu trebuie să fiți conectați în același timp.
- **Ecran mare:** jocul rulează pe proiector, telefoanele sunt manete.

## Replay-uri

După orice meci poți descărca un fișier `.tdr` sau îl poți arăta ca șir de coduri QR. Deschis din nou, replay-ul este resimulat și respins dacă nu dă rezultatul pe care îl pretinde. Dintr-un replay poți:

- vedea momentele-cheie găsite automat;
- **prelua controlul:** pui pauză și joci tu una dintre părți din acel cadru, contra intrărilor înregistrate ale celeilalte;
- juca întregul meci contra benzii unuia dintre jucători;
- antrena o **fantomă** (tabel sau rețea mică) ce imită stilul unui jucător.

## Reguli opționale

Handicap (vieți mai puține pentru o parte), draft de reguli (învinsul rundei alege o mutație), patru mutații (proiectile rapide, eschivă rapidă, arenă schimbată, foc rapid) și avantajul egalului, folosit de licitația de handicap.

## Accesibilitate

- **Sunet:** adversarul și proiectilele se aud în stereo; înălțimea sunetului arată poziția pe verticală.
- **La orb:** fără imagine, doar după auz.
- **Crainic:** comentariu vorbit al meciului (română, engleză, maghiară), cu vocea browserului.
- **Tactil:** un puls pentru un proiectil din stânga, două pentru dreapta, mai lungi când e aproape.

Niciuna dintre acestea nu a fost încă încercată de jucători nevăzători sau cu surdocecitate; sunt o primă propunere.

## Boți

- **Script:** o listă de reguli de forma `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` descrie limbajul; pagina are un editor.
- **WebAssembly:** orice limbaj care compilează în WASM. Contractul este în [BOT-WASM.md](BOT-WASM.md).

## Linia de comandă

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

UDP-ul nu este criptat și nu autentifică adversarul: folosește-l într-o rețea de încredere.
