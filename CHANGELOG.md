# Jurnalul versiunilor

Detaliile și măsurătorile fiecărei versiuni sunt în README.

## 0.11.1 — audit adversarial

- **Reparat (grav):** orice participant cu cod putea depune un replay pentru meciul altora și îl decidea. Acum îl depun doar cei doi jucători ai meciului sau arbitrul.
- **Reparat:** ghicirea codurilor de jucător nu mai e nelimitată (peste 30 de încercări greșite pe minut de la o adresă → 429).
- **Reparat:** conexiunile lente (câte un octet la câteva secunde) sunt tăiate după 15 s; plafon de 256 de conexiuni (24 per adresă), peste care serverul răspunde 503.
- **Reparat:** un client SSE blocat nu mai poate îngheța serverul (termen de scriere 300 ms).
- **Reparat:** fișiere `.turnir` meșteșugite (runde/grupe uriașe, id-uri de meci greșite) blocau `export` sau făceau `withdraw` să cadă; la încărcare se verifică structura.
- Retragerea nu mai e posibilă după încheierea turneului.
- Limită cunoscută: un jucător care își controlează ambele părți ale unui replay îl poate fabrica; atenuare: juriul (`--jury`) sau arbitrul.

## 0.11.0 — 2026-12-11
- Retragere și descalificare după start (`turnir withdraw`, butonul **Retrage** în fila Participanți, `/api/withdraw`): meciurile rămase se pierd la masa verde, operația intră în jurnal și se reface la verificare.
- `turnir audit`: indicii de abandon sau meci aranjat, citite din replay-urile păstrate (pasiv, fără trageri, apăsare ținută, intrări identice, meci foarte scurt).
- `turnir season`: clasament de sezon cu turnee verificate și rating Glicko-2 care trece de la un turneu la altul.
- `turnir diff`: ce diferă între două stări ale turneului. `turnir doctor`: verificare înainte de eveniment. `turnir serve` afișează adresa reală din rețeaua locală.
- `docs/RECENZIE.md`: recenzia și ce nu s-a încercat. Ghidul actualizat doar în română.

## 0.10.3 — 2026-12-11
- Liniile din jurnalul organizatorului (tragere, licitație, replay depus, manșe, program) sunt traduse în 27 de limbi; textele de stare încorporate în ele rămân deocamdată în română.

## 0.10.2 — 2026-12-11
- Mesajele de eroare ale serverului (103 texte) sunt traduse în cele 27 de limbi.
- Crainicul vorbește în limba interfeței (27 de limbi) când browserul are o voce pentru ea; altfel rămâne pe engleză.
- `BOT-WASM.md` și `ISSUES.md` sunt traduse în 26 de limbi (traduceri asistate de inteligență artificială, nerevăzute de vorbitori nativi).

## 0.10.1 — 2026-12-11
- Interfața, pagina de prezentare, README-ul și documentația în 27 de limbi (traduceri asistate de inteligență artificială, nerevăzute de vorbitori nativi). Traducerile interfeței stau acum în `i18n/app/<cod>.json`, iar `i18n.js` este generat.
- Pagina de prezentare este `index.html` din rădăcină, servită la turnir.chiuta.ro.

## 0.10.0 — 2026-12-11
- Turneul ca replay al operațiilor; tragere la sorți cu toți participanții; absent reprezentat de fantomă; licitație de handicap; pronosticuri angajate cu scor Brier; șanse de titlu și meciul care contează; program echitabil; tronul; turneul de buzunar (prototip).
- DUEL: preia controlul dintr-un replay, crainic, joc tactil, imn MIDI, amprentă de stil, ligă reproductibilă, dificultate prin buget pentru boții WebAssembly.
- Pagină de prezentare în 8 limbi, ghidul organizatorului, documentația jocului și a verificărilor.

## 0.9.0
- Releu de meci pe server, interpretor WebAssembly propriu pentru boți în linia de comandă, umbra vie, fantoma neurală prudentă, `keygen` pe Windows, traduceri pentru arbitru, overlay-uri și meniul jocului.

## 0.8.0
- Jurnal semnat Ed25519, cititor de coduri QR în pagină, boți WebAssembly în pagină, fantoma neurală, baraj în 3–6, benzi în arhivă, traduceri EN/HU pentru participanți.

## 0.7.0
- Duelul cu umbra ca format de turneu, meci de baraj, memoria boților, momentul meciului pe overlay, pauze între etape, verificări de program.

## 0.6.0 și mai vechi
- Motorul de turnee (cinci formate), serverul web, overlay-urile, DUEL cu netcode rollback, replay-uri verificabile, juriu, arhiva într-un singur fișier, manete pe telefon.
