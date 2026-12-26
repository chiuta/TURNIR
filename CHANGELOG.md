# Jurnalul versiunilor

Detaliile și măsurătorile fiecărei versiuni sunt în README.

## 0.11.3 — 2026-12-26
- `turnir check-update`: la cererea ta, întreabă GitHub (`api.github.com`, care vede adresa ta IP) dacă există o versiune mai nouă (numără și pre-lansările, sare peste ciorne) și arată legătura spre versiunile publicate. Nu descarcă și nu instalează nimic și nu rulează niciodată singur. Folosește programul `curl` al sistemului; nicio dependență nouă.

## 0.11.2 — al doilea audit adversarial

- **Reparat (grav):** un jucător își putea face singur scorul oficial: înregistra un meci între doi boți sub numele lui și al adversarului (`duel demo --names …`) și îl depunea cu propriul cod. Replay-ul dovedește că intrările dau scorul, nu și că adversarul le-a apăsat. Acum replay-ul depus de un singur jucător valorează cât raportul lui de scor; devine oficial când și adversarul depune același replay (cum fac deja cele două pagini la finalul unui meci în rețea) ori raportează același scor, sau când decide arbitrul. Cu codul de arbitru, din linia de comandă și cu juriu, nimic nu se schimbă.
- **Reparat:** atestările nu mai sunt primite într-un turneu fără juriu (un al treilea participant putea oficializa replay-ul).
- **Reparat:** limita de încercări greșite ocolea rutele `GET /api/me`, `GET /api/pads`, `POST /api/leg/start` și `POST /api/live/push`, care spun la fel de bine dacă un cod e bun (măsurat: peste 500 de încercări pe secundă, fără blocare). Toate trec acum prin aceeași numărătoare, la fel și codul de arbitru greșit.
- **Reparat:** cererile `POST` venite din pagina altui site deschisă în browserul cuiva din rețea (antet `Origin` străin) sunt refuzate; paginile serverului nu mai pot fi puse într-un cadru pe alt site.
- Pagina de prezentare: politică de conținut cu amprente, mesajele către pagină sunt primite doar de la cadrul jocului, date pentru motoarele de căutare (adresă canonică, Open Graph, JSON-LD, `robots.txt`, `sitemap.xml`). Fluxurile GitHub sunt fixate pe SHA și au drepturi minime.
- Rămâne valabil: pagina `/r` (scanare QR) spune „scorul a fost înregistrat” și când replay-ul a venit doar cu codul unui jucător și așteaptă confirmarea.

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
