# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**[Pagina de prezentare](https://turnir.chiuta.ro/)** · [Ghidul organizatorului](docs/GHID.md) · [DUEL](docs/DUEL.md) · [Ce poți verifica singur](docs/VERIFICARE.md) · [Jurnalul versiunilor](CHANGELOG.md)

![DUEL, în timpul unui meci](site/img/duel.png)

Organizator de turnee e-sports pentru **jocuri existente**: înscrieri, tablouri, raportare de scoruri cu confirmare din ambele părți, clasamente, ratinguri și export într-o pagină HTML statică. Implementare clean-room în Rust, fără servere și fără conturi. Licență Apache-2.0.

> TURNIR este un nume de lucru. Starea: v0.10.1 — platforma de turnee (motor, linie de comandă, server web, overlay-uri, grupe, program, loturi) și DUEL, un joc propriu cu netcode rollback și replay-uri verificabile.

## Ce face

- **Formate:** eliminare simplă (cu finală mică opțională), eliminare dublă (cu meci decisiv în finala mare), grupă fiecare-cu-fiecare (tur sau tur-retur), sistem elvețian, grupe urmate de eliminatorii.
- **Program:** oră și stație pentru fiecare meci, manual sau automat.
- **Loturi:** jucătorii fiecărei echipe, afișați pe pagina publică.
- **Capi de serie** și locuri libere distribuite după schema standard (1 întâlnește ultimul; 1 și 2 doar în finală).
- **Scoruri:** fiecare parte raportează; scorul devine oficial doar când rapoartele coincid. Dacă diferă, meciul intră în dispută și decide arbitrul.
- **Clasamente:** puncte, apoi (la elvețian) Buchholz, meciurile directe între cei la egalitate, diferența de scor, scorul marcat și capul de serie; locuri finale împărțite pe etape (eliminatorii).
- **Ratinguri:** Elo (K = 32) și Glicko-2 (τ = 0,5).
- **Export:** o singură pagină HTML, temă luminoasă/întunecată, utilizabilă offline sau pe GitHub Pages.
- **Profile de joc:** `turnir games` listează parametrii impliciți (mărimea echipei, „cel mai bun din”, egaluri) pentru Counter-Strike 2, Dota 2, League of Legends, Valorant, Rocket League, Overwatch 2, StarCraft II, Street Fighter 6, Tekken 8, EA Sports FC, eFootball, șah online și un profil generic.

## Exemplu

```sh
cargo build --release
turnir new cupa.json --name "Cupa de iarnă" --game cs2 --format double
turnir add cupa.json Alfa Beta Gama Delta Epsilon Zeta
turnir start cupa.json
turnir report cupa.json 2 Delta 2-1      # raportul unei părți
turnir report cupa.json 2 Epsilon 2-1    # adversarul confirmă
turnir resolve cupa.json 3 2-0           # decizia arbitrului
turnir standings cupa.json
turnir rating cupa.json
turnir export cupa.json cupa.html
```

Scorul se scrie mereu în ordinea afișată a meciului (A-B). La sistemul elvețian, `turnir next-round` generează runda următoare după ce s-au încheiat toate meciurile.

## Grupe urmate de eliminatorii

```sh
turnir new liga.json --name "Liga" --game eafc --format groups --groups 4 --advance 2 --playoff double
turnir add liga.json ...            # cel puțin 2 participanți pe grupă
turnir start liga.json              # repartizare „în șarpe” după capii de serie
# ... se joacă grupele ...
turnir next-round liga.json         # generează eliminatoriile din primii 2 ai fiecărei grupe
```

Câștigătorii de grupă sunt capi de serie în eliminatorii, iar locurile 2 sunt rotite astfel încât primul meci să nu opună două echipe din aceeași grupă. După generarea eliminatoriilor, meciurile din grupe nu mai pot fi redeschise.

## Program și loturi

```sh
turnir schedule-auto liga.json --start "2026-12-12 10:00" --slot 45 --stations 4
turnir schedule liga.json 13 "2026-12-12 18:00" --station "Scena"
turnir roster liga.json Alfa Ana Bogdan Cristi
```

Programarea automată așază meciurile nejucate etapă cu etapă, câte `--stations` simultan; un meci nu ajunge niciodată înaintea meciurilor din care îi vin adversarii. Orele sunt în ora locală a organizatorului, fără conversii de fus orar. O oră pusă manual nu este verificată față de restul programului.

## Server web și transmisie

```sh
turnir serve cupa.json                    # doar pe acest calculator (127.0.0.1:7878)
turnir serve cupa.json --bind 0.0.0.0     # vizibil în rețeaua locală
```

La pornire, terminalul afișează linkurile:

- **Arbitru** (`/?token=…`): înscrieri, start, stabilirea și redeschiderea scorurilor, runda următoare, alegerea meciului din transmisie, scor în direct, jurnal.
- **Jucători** (`/joc`): fiecare intră cu codul personal (`turnir codes cupa.json`) și își raportează scorurile; adversarul confirmă.
- **Public** (`/pagina`): pagina statică de rezultate.
- **Overlay-uri** pentru OBS, ca surse de browser cu fundal transparent: `/overlay?view=scoreboard`, `standings`, `bracket`, `schedule`, `ticker`. Se actualizează singure (Server-Sent Events).

Serverul este scris direct peste `std::net`, fără dependențe. Nu are HTTPS: este gândit pentru un calculator sau o rețea locală de încredere, nu pentru expunere pe internet. Linkul de arbitru rămâne la organizator.

## Jurnal de arbitraj

Fiecare acțiune (înscriere, raport, decizie, redeschidere) intră într-un jurnal în care fiecare intrare conține hash-ul SHA-256 al celei dinainte. `turnir log` îl afișează, iar `turnir verify` îl verifică și dă amprenta finală. Jurnalul nu este semnat cu o cheie: cine are fișierul poate rescrie tot lanțul. Protecția vine din publicarea amprentei finale (de exemplu în canalul turneului) imediat după fiecare rundă.

## Ratinguri între turnee

```sh
turnir rating cupa.json --save jucatori.json          # după turneu
turnir add cupa2.json Alfa Beta --ratings jucatori.json   # la următorul
```

## DUEL — jocul propriu, cu rollback

DUEL este un joc de arenă 1v1 văzut de sus (mișcare în 8 direcții, proiectile, eschivă cu invulnerabilitate scurtă, obstacole), scris de la zero. Simularea folosește doar întregi, deci aceleași intrări dau aceeași stare pe orice mașină.

```sh
duel demo --seed 7 --loss 20 --latency 6 --replay meci.tdr   # doi boți, rețea simulată proastă
duel host --name Gama --replay meci.tdr                      # meci real prin UDP…
duel join 192.168.1.10:7979 --name Delta                     # …de pe alt calculator
duel verify meci.tdr                                         # rezultatul, recalculat prin resimulare
duel show meci.tdr --every 120                               # redare ASCII
turnir replay cupa.json 1 meci.tdr                           # scorul meciului M1, luat din replay
```

- **Rollback:** fiecare parte simulează imediat, prezicând intrarea adversarului; la o predicție greșită revine la ultimul cadru confirmat și resimulează. Părțile schimbă sume de control la fiecare 32 de cadre și opresc meciul dacă diferă.
- **Replay:** conține sămânța și intrările fiecărui cadru. Rezultatul nu se citește din fișier, ci se recalculează; orice intrare modificată este detectată.
- **Legătura cu TURNIR:** `turnir replay` acceptă replay-ul doar dacă numele din el sunt adversarii meciului și numărul de runde corespunde; decizia intră în jurnal cu suma de control.

### DUEL în browser

`crates/turnir-cli/web/duel.html` este jocul complet într-un singur fișier (motorul e inclus ca WebAssembly): se deschide direct, fără instalare și fără internet. Aceeași pagină este servită de `turnir serve` la `/duel`.

- **Pe același dispozitiv:** contra botului, doi jucători pe o tastatură, bot contra bot. Pe telefon apar comenzi tactile.
- **În rețea:** gazda primește un cod de 4 litere, adversarul îl introduce. Legătura este directă între browsere (WebRTC, canal nesigur și neordonat, ca UDP), cu același rollback ca în varianta nativă. Serverul TURNIR doar face cunoștință între cei doi; merge în rețeaua locală, nu prin internet.
- **Replay:** după meci se descarcă fișierul `.tdr`, acceptat de `duel verify` și de `turnir replay`; pagina poate și reda un replay, după ce îl verifică.

Pagina se reconstruiește cu `scripts/build-web.sh` (cere `rustup target add wasm32-unknown-unknown`).

Limite: binarul nativ `duel` nu are fereastră grafică — acolo jucătorii sunt boți, iar redarea este ASCII; jocul cu tastatura este în browser. Comenzile tactile sunt verificate doar ca așezare în pagină, nu pe un telefon real. UDP-ul nativ nu este criptat și nu autentifică adversarul. Un replay dovedește ce rezultat dau intrările, nu cine le-a produs: numele sunt declarate de jucători, deci arbitrul ar trebui să ceară replay-ul de la ambele părți (sunt identice bit cu bit).

## Versiune nouă

```sh
turnir check-update
```

Numai când o rulezi tu, comanda întreabă `api.github.com` (care vede adresa ta IP) dacă există o versiune mai nouă și arată legătura spre [versiunile publicate](https://github.com/chiuta/TURNIR/releases). Nu descarcă și nu instalează nimic, iar TURNIR nu verifică niciodată singur. Folosește programul `curl` al sistemului (inclus în Windows 10 și 11, macOS și majoritatea distribuțiilor Linux). Este singura comandă `turnir` care iese pe internet: turneul, serverul din rețeaua locală și pagina DUEL deschisă direct merg la fel fără el.

## Limbi

Interfața paginilor (arbitru, participant, pronosticuri, overlay-uri, meniul jocului), pagina de prezentare, README-ul și documentația (`docs/<cod>/`) sunt în cele 27 de limbi ale portofoliului „fără frontiere”: cele 8 de bază (română, engleză, franceză, italiană, spaniolă, portugheză, germană, maghiară), limbile minorităților naționale din România (ucraineană, romani, turcă, tătară crimeeană, rusă, sârbă, slovacă, bulgară, croată, greacă, idiș, cehă, poloneză, armeană, ruteană, albaneză, macedoneană), plus esperanto și latină.

- Toate traducerile, în afara românei, sunt făcute cu inteligență artificială și **nu au fost revăzute de vorbitori nativi**. Cele mai nesigure sunt romani, tătara crimeeană, ruteana, idiș și latina, limbi fără vocabular tehnic așezat.
- `scripts/check-translations.py` verifică doar forma (numărul de texte, locurile variabile, blocurile de cod, tabelele), nu limba.
- Textele care nu sunt în tabelul de traduceri rămân în română: mesajele de eroare ale serverului, câteva etichete adăugate în 0.10 și linia de comandă. Crainicul vorbește doar română, engleză și maghiară.
- Traducerile stau în `i18n/app/<cod>.json` (interfața) și `i18n/site/<cod>.json` (pagina de prezentare); o corectură se face acolo, apoi `scripts/build-web.sh`.

## Ce aduce versiunea 0.10

Cele 16 idei din recenzia comparativă a versiunii 0.9, toate implementate. Câteva sunt prototipuri, iar acolo scrie.

**Turneul**

- **Turneul este un replay.** Fișierul ține lista operațiilor care au schimbat tabloul (înscrieri, start, rapoarte, decizii, redeschideri, runde noi). `turnir verify` reface turneul de la zero din ele și îl compară cu tabloul din fișier; un scor schimbat de mână este numit cu meciul lui. Amprenta listei intră în mesajul semnat de organizator.
- **Tragere la sorți cu toți participanții.** Fiecare telefon depune singur un cuvânt secret ca amprentă; după ce arbitrul închide depunerile, telefoanele le dezvăluie, iar ordinea capilor de serie iese din toate. Nimeni, nici arbitrul, nu o poate aranja singur. `draw-commit`, `draw-close`, `draw-reveal`, `draw-apply`.
- **Absent, dar reprezentat.** În grupe și în elvețian, un absent este jucat de fantoma lui, învățată din replay-urile lui din turneu (`represent`, sau butonul „X lipsește”). Cel prezent joacă pe o hartă impusă; serverul verifică, cadru cu cadru, că partea B a jucat exact ca fantoma. Victoria contează ca victorie, înfrângerea ca egal; absentul primește oricum înfrângere, iar ratingul nu se mișcă.
- **Licitație de handicap.** Cei doi spun în secret câte vieți cedează; cine cedează mai mult joacă așa, dar rundele egale sunt ale lui (`Rules.odds`). Ofertele sunt amprente dezvăluite automat, iar serverul primește doar replay-ul jucat pe regulile ieșite din licitație.
- **Pronosticuri angajate.** Pagina `/pronostic`: spectatorul alege câștigătorul și cât de sigur este; pronosticul pleacă drept amprentă și se dezvăluie singur după meci. Clasamentul folosește scorul Brier, deci răsplătește siguranța îndreptățită, nu norocul.
- **Șanse de titlu și meciul care contează.** `turnir odds`, overlay-ul `?view=odds` și butonul arbitrului: turneul este continuat de câteva sute de ori după ratingurile curente; meciul „fierbinte” este cel al cărui rezultat mută cel mai mult aceste șanse.
- **Program echitabil.** `schedule-auto --fair` îi pune primii, în fiecare etapă, pe cei mai odihniți; `schedule-check` arată cea mai scurtă pauză și diferența dintre cel mai odihnit și cel mai grăbit.
- **Campionul rămâne.** `turnir throne`: un tron apărat de fantoma campionului. Fiecare provocare are altă hartă, scoasă din istoria tronului; cine învinge fantoma îi ia locul, iar fantoma lui apără mai departe.
- **Turneu de buzunar (prototip).** `/buzunar`, sau fișierul `buzunar.html` deschis direct: fără server și fără arbitru. Un rezultat contează doar semnat Ed25519 de amândoi adversarii; telefoanele își trec starea printr-un cod (text sau QR), iar fiecare verifică singur toate semnăturile. Două rezultate diferite pentru același meci, amândouă semnate, sunt arătate ca atare și nu se numără.

**DUEL**

- **Preia controlul.** În orice replay: pauză, apoi joci tu una dintre părți din acel cadru, contra intrărilor înregistrate ale celeilalte. `duel branch` verifică ramura față de replay-ul de bază.
- **Crainicul.** Comentariu vorbit (sinteza vocală a browserului) în română, engleză și maghiară, scos din evenimentele simulării: lovituri, ultima viață, runde, rundă de meci, răsturnări.
- **DUEL tactil.** Starea jocului prin vibrații: un puls pentru un proiectil din stânga, două pentru dreapta, mai lungi când e aproape; semnale diferite pentru lovitură primită, lovitură reușită și sfârșit de rundă.
- **Imnul meciului.** `duel anthem` scrie un fișier MIDI din evenimentele replay-ului; același meci dă mereu aceeași melodie.
- **Amprenta de stil.** `duel style` compară un meci cu meciurile cunoscute ale unui jucător (acord cu o rețea antrenată pe ele, timpi de reacție). Este un semnal pentru arbitru, nu o dovadă.
- **Ligă reproductibilă.** `duel league` tipărește o amprentă a boților și a tuturor rezultatelor; `--hashes` refuză un bot schimbat, `--expect` compară cu amprenta publicată de altcineva.
- **Dificultate prin buget.** `bot.wasm@N` îi dă botului N instrucțiuni pe cadru; când nu ajung, pierde doar acel cadru.

**Ce am măsurat**

- 76 de teste automate trec; `cargo fmt` și `cargo clippy -D warnings` sunt curate; ținta de Windows compilează (nu a fost rulată).
- Într-un browser fără ecran, pe un turneu de 4: tragerea la sorți făcută de patru pagini de participant, o licitație 2–0 urmată de un meci primit doar pe regulile ei, un meci contra fantomei, un pronostic depus și dezvăluit singur, șansele de titlu pe overlay și o ramură „preia controlul” recunoscută de `duel branch`. Nicio eroare de pagină.
- Turneul de buzunar, cu trei pagini pe post de telefoane: un cod cu scorul schimbat a fost respins, o listă cu un intrus a fost refuzată, iar două rezultate contradictorii au fost arătate ca atare.
- Un fișier de turneu cu un scor întors de mână: `turnir verify` l-a respins și a numit meciul.
- Programul echitabil, pe grupe de 5–8 cu o singură stație: a dublat cea mai scurtă pauză doar la 5 participanți (60 de minute în loc de 30); la 6 și 8 nu a schimbat nimic, iar la 7 a mărit diferența dintre participanți (60 în loc de 30).
- Tronul: patru provocări cu boți diferiți, patru schimbări de campion. O fantomă învățată din unul până la trei meciuri nu apără nimic.
- Amprenta de stil: corectă în 4 cazuri din 4 încercate (același jucător nesemnalat, impostor semnalat), dar două stiluri apropiate ale boților standard nu pot fi deosebite.
- Crainicul și vibrațiile au fost verificate doar ca text și ca tipare trimise browserului; nu le-a ascultat și nu le-a simțit nimeni.

## Ce aduce versiunea 0.9

| Funcție | Unde | Cum se folosește |
| --- | --- | --- |
| `keygen` pe Windows | `turnir keygen` | Numerele aleatoare vin din generatorul sistemului și pe Windows (BCryptGenRandom). |
| Semnătură fără ramuri pe secret | `crates/semn` | Operațiile cu cheia privată folosesc selecții prin mască și un număr fix de pași. |
| Fantoma neurală prudentă | automat | Când rețeaua e nesigură sau vine un proiectil și ea nu se ferește, joacă botul standard. |
| Umbra vie | `turnir new --shadow N --shadow-live`, `duel leg --live` | În manșă nu joacă banda oarbă, ci o fantomă învățată din banda adversarului, pe care serverul o reface și o verifică. |
| Releu pentru meciurile prin internet | automat; `?relay=1` îl cere direct | Dacă legătura directă nu se face în 6 secunde, meciul trece prin serverul turneului. |
| Boți .wasm în linia de comandă | `duel league bot.wasm …`, `--a bot.wasm`, `--pilot bot.wasm` | Un interpretor WebAssembly propriu, cu buget de instrucțiuni pe decizie. |
| Traduceri extinse | pagina arbitrului, overlay-urile, meniul jocului | Engleză și maghiară; pe overlay-uri limba se alege cu `?lang=en`. |
| Ieșire liniștită | `turnir … \| head` | Programele nu mai afișează o eroare când ieșirea e închisă devreme. |

### Ce au arătat măsurătorile din 0.9

**Fantoma neurală, cu pragul de prudență ales (0,3)**, în aceeași ligă de boți ca în 0.8:

| Fantomă | Victorii din 32 înainte | Victorii din 32 acum | Aceeași tastă ca jucătorul, pe meciuri nevăzute |
| --- | --- | --- | --- |
| neurală, după botul standard | 2 | 24 | 50% (era 60%) |
| neurală, după un bot scris de mână | 0 | 5 | 83% (era 88%) |

Rețeaua decide singură în 57% și, respectiv, 89% din cadre; în rest joacă botul standard. Câștigul de putere vine deci în parte din bot, nu din imitație.

**Umbra vie față de banda oarbă**, 12 perechi de boți: banda oarbă nu a luat nicio rundă; umbra vie a luat o rundă în 4 manșe din 12. **Jucătorul viu a câștigat în continuare toate manșele.** Formatul rămâne dezechilibrat, doar mai puțin.

**Elvețianul informațional, cu trei ponderi noi** (penalizarea diferenței de puncte; doar echilibrul meciului; doar apropierea în clasament): niciuna nu se distinge de împerecherea standard pe 2000 de turnee simulate. Am păstrat ponderea inițială, iar opțiunea rămâne experimentală, fără avantaj măsurat.

**Releul**: un meci întreg prin releu (cerut direct) și unul cu trecere automată după 6,4 secunde au ajuns la aceeași stare finală la ambii jucători. Ambele au rulat pe aceeași mașină; întârzierea pe o rețea reală nu este măsurată.

**Interpretorul WebAssembly**: botul-exemplu decide identic, cadru cu cadru, cu același cod compilat nativ, pe trei meciuri întregi; un calcul de probă cu multe feluri de instrucțiuni dă același rezultat ca nativ. Nu face aritmetică în virgulă mobilă: un bot care o folosește este oprit cu un mesaj clar.

## Ce aduce versiunea 0.8

| Funcție | Unde | Cum se folosește |
| --- | --- | --- |
| Benzile în arhivă | `turnir archive` | Turneul-fișier conține și benzile duelului cu umbra; „Reverifică tot turneul” confirmă că fiecare manșă s-a jucat contra benzii adversarului, oglindită. |
| Baraj în trei sau mai mulți | automat, în grupe | La egalitate perfectă între trei până la șase participanți la limita calificării se joacă un mini-turneu fiecare-cu-fiecare. |
| Traduceri | paginile de jucător, manetă și scanare | Engleză și maghiară, alese după limba telefonului, din lista din colț sau cu `?lang=en`. |
| Jurnal semnat | `turnir keygen`, `--key` sau `TURNIR_KEY`, `turnir verify [--pubkey HEX]` | Organizatorul semnează cu Ed25519 starea jurnalului la fiecare salvare. Arhiva verifică semnătura, iar telefoanele participanților țin minte cheia și avertizează dacă se schimbă. |
| Scanner QR în pagină | `/r` → „Scanează cu camera” | Citește codurile de replay direct cu camera, cu un cititor propriu; folosește cititorul browserului acolo unde există. |
| Boți WebAssembly izolați | „Joacă contra unui bot .wasm…” | Boți scriși în orice limbaj, rulați într-un fir separat, fără acces la pagină sau rețea. Contractul este în `docs/BOT-WASM.md`. |
| Fantomă neurală | `duel ghost train --neural`, „Fantoma neurală a lui …” | O rețea mică (20 de trăsături, 24 de neuroni ascunși) învățată din replay-uri. |

### Ce au arătat măsurătorile din 0.8

**Cititorul QR**, pe imagini generate (12 mărimi de cod × 4 feluri de distorsiune × 3 încercări):

| Imagine | Citite corect |
| --- | --- |
| dreaptă, curată | 33 din 33 |
| rotită până la 25° | 31 din 33 |
| rotită și în perspectivă | 32 din 33 |
| rotită, în perspectivă, neclară, cu zgomot și lumină neuniformă | 32 din 33 |

Nicio citire greșită: când nu poate, cititorul nu întoarce nimic. Cu o cameră simulată a citit pe rând două coduri și a reasamblat replay-ul.

**Fantoma neurală față de tabel**, pe 6 meciuri nevăzute la antrenare din 30:

| Jucător imitat | Tabel: aceeași tastă | Neurală: aceeași tastă |
| --- | --- | --- |
| botul standard | 32,5% | 60,0% |
| un bot scris de mână | 50,5% | 87,7% |

**Dar fantoma neurală joacă mai slab.** Într-o ligă de 4 meciuri pe pereche, fantoma-tabel a botului standard a avut 24 de victorii din 32, cea neurală 4. Tabelul joacă botul standard în situațiile nevăzute, iar rețeaua improvizează. Rețeaua imită mai fidel, dar nu câștigă mai des. Ambele au fost antrenate doar pe boți, nu pe oameni.

### Semnătura jurnalului: ce garantează și ce nu

- Cine are fișierul turneului și cheia publică poate verifica faptul că jurnalul nu a fost rescris de altcineva decât deținătorul cheii.
- Nu apără de un organizator care rescrie el însuși jurnalul și îl semnează din nou; de asta apără martorii de pe telefoane.
- Implementarea Ed25519 este proprie și trece vectorul din RFC 8032 și trei vectori produși cu biblioteca Python `cryptography`. Din 0.9, codul nu are ramuri sau indici care depind de cheia privată, dar compilatorul nu garantează timp constant, iar **implementarea nu a fost auditată**: cheia privată se folosește doar pe mașina organizatorului.
- `turnir keygen` merge pe Linux, macOS și, din 0.9, pe Windows. Varianta de Windows a fost doar compilată, nu rulată.

## Ce aduce versiunea 0.7

| Funcție | Unde | Cum se folosește |
| --- | --- | --- |
| Verificarea programului | `turnir schedule-check`, fila „Program” | Avertizează când un meci e pus înaintea meciului din care îi vine un adversar, când o stație e ocupată de două meciuri sau când un participant are două meciuri la aceeași oră. Programul rămâne cum l-a scris arbitrul. |
| Pauză între etape | `turnir schedule-auto --pause N`, câmpul „Pauză între etape” | N minute libere după fiecare etapă. |
| Momentul meciului | `/overlay?view=moment[&match=N]` | Overlay cu cel mai interesant moment găsit prin resimularea replay-ului: ce s-a întâmplat, cine, la ce minut, plus precizia și eschivele. |
| Memorie pentru boți | `m0`–`m3` în limbajul boților | Patru numere păstrate de la un cadru la altul: `când pericol : lateral ; m0 = m0 + 1`. Pornesc de la zero la fiecare meci. |
| Meci de baraj | automat, în grupe | Când exact doi participanți sunt la egalitate perfectă pe locurile dintre care trece limita calificării, „Generează eliminatoriile” creează întâi un meci „Grupa X — Baraj”. Barajul nu aduce puncte și nu se poate termina egal. |
| Studiu pentru elvețianul informațional | `turnir simulate-swiss` | Simulează turnee cu tărie reală cunoscută și compară cele două împerecheri. Rezultatul este mai jos. |
| Duelul cu umbra, format de turneu | `turnir new --game duel --shadow N`, `/duel?match=…&code=…` | Jucătorii nu trebuie să fie conectați în același timp. Fiecare își înregistrează banda contra botului de referință, pe o sămânță derivată din numele turneului și numărul meciului. Apoi joacă o singură manșă contra benzii adversarului, redată în oglindă. Scorul este suma rundelor din cele două manșe; serverul resimulează tot. |

### Ce a arătat studiul

`turnir simulate-swiss`, 2000 de turnee pe variantă, tărie reală cu medie 1500 și abatere 200:

| Jucători, runde | Spearman standard | Spearman informațional | Cel mai bun pe locul 1 (standard / informațional) |
| --- | --- | --- | --- |
| 16, 5 | 0,711 | 0,710 | 42,5% / 44,6% |
| 32, 5 | 0,709 | 0,706 | 36,8% / 36,9% |
| 16, 7 | 0,764 | 0,761 | 44,8% / 43,2% |

Eroarea standard a corelației este 0,002–0,003. **Diferențele nu se disting de zgomot: în această simulare, împerecherea informațională nu ordonează mai bine decât cea standard.** Rămâne o opțiune, nu o recomandare. Simularea presupune capi de serie la întâmplare și meciuri fără egal.

### Duelul cu umbra: ce garantează și ce nu

- Serverul verifică prin resimulare că banda e jucată contra botului de referință, pe sămânța impusă, și că în manșă „umbra” a repetat exact banda adversarului.
- Banda adversarului se primește o singură dată; manșa trebuie depusă în durata ei plus 90 de secunde.
- **Limita de timp nu împiedică un jucător ajutat de un program** să joace manșa în acel interval. Formatul se potrivește turneelor între prieteni sau între boți.
- **Banda este oarbă**: nu reacționează la adversar. În probele cu boți, jucătorul viu a câștigat de fiecare dată manșa cu 2–0, iar meciurile s-au decis la departajare (manșa încheiată în mai puține cadre). Cu oameni nu a fost încercat.
- În linia de comandă (`duel tape`, `duel leg`) joacă doar boți; oamenii joacă din pagină.
- Din 0.8, arhiva conține și benzile și reverifică oglindirea.

## Ce aduce versiunea 0.6

Cele 16 idei din recenzia comparativă a proiectului, în ordinea de la simplu la complex.

| Idee | Unde | Cum se folosește |
| --- | --- | --- |
| Sămânță prin angajament dublu | `duel host` / `duel join`, meciurile în rețea din browser | Implicit. Fiecare parte trimite întâi amprenta SHA-256 a unui număr secret; sămânța este amprenta celor două numere. `--seed` o impune și anunță adversarul. |
| Fiecare jucător e martor | pagina de jucător | Telefonul ține minte amprenta jurnalului și avertizează dacă istoria văzută a fost rescrisă. |
| Handicap transparent | `turnir handicap`, `--hp A,B`, lista „Handicap” | Tabel public: de la 100 de puncte diferență de rating favoritul pornește cu 2 vieți, de la 250 cu una. Handicapul face parte din replay. |
| Turneul-fișier | `turnir archive`, `/arhiva` | Un singur HTML cu tabloul, jocul, replay-urile și jurnalul. Butonul „Reverifică tot turneul” resimulează fiecare meci și recalculează lanțul jurnalului. |
| Trofeu verificabil | `turnir trophy`, „Verifică un trofeu…” în arhivă | Campionul, amprenta jurnalului și drumul lui, cu sumele de control ale replay-urilor. |
| Replay în cod QR | „Arată codul QR” după meci, pagina `/r` | Replay-ul comprimat devine unul sau mai multe coduri QR; fiecare e o adresă a serverului de turneu. Meciul se găsește după numele din replay. |
| Juriu de resimulare | `turnir new --jury N`, pagina de jucător | Un replay depus devine scor abia după N atestări ale altor participanți, care îl resimulează pe propriul telefon. |
| Transmisie de un kilobit | `/duel?watch=<meci>` | Spectatorul primește doar intrările confirmate și își desenează singur meciul. |
| Duel cu umbra | „Joacă contra benzii lui …” la un replay deschis | Aceeași sămânță, iar o parte își repetă orbește intrările înregistrate. |
| Draft de reguli | `--draft`, bifa „Draft de reguli” | În pauza dintre runde, învinsul alege cu o direcție una din patru mutații. Alegerea e o intrare ca oricare alta, deci rămâne în replay. |
| Elvețian informațional | `turnir new --format swiss --swiss-info` | Împerecheri care maximizează E·(1−E)·(RD_a² + RD_b²), fără reîntâlniri. |
| Momente-cheie | `duel highlights`, „Momente-cheie” în browser | Eschive prin proiectil, reveniri, runde perfecte, runde fulger; în browser se poate sări la fiecare. |
| Sala întreagă joacă | `/duel?screen=1&token=…`, `/pad` | Proiectorul conduce turneul meci cu meci; telefoanele celor doi jucători devin manete și vibrează când le vine rândul. |
| Duel pe sunet | bifele „Sunet” și „La orb” | Adversarul și proiectilele se aud în stereo; „La orb” ascunde imaginea. |
| Liga de boți | `duel league`, `duel script-help`, „Scrie-ți propriul bot” | Boți scriși într-un limbaj mic de reguli (`când … : …`), fără bucle și fără memorie, deci mărginiți și determiniști. |
| Antrenorul-fantomă | `duel ghost train`, „Fantoma lui …”, „Contra unei fantome…” | Un tabel învățat din replay-uri: situație → intrările alese cel mai des. |

Meciuri prin internet: `turnir serve --stun stun:gazdă:port` dă paginii un server STUN. Fără TURN, rețelele cu NAT simetric rămân neacoperite.

### Ce nu este verificat

- **Niciuna dintre aceste funcții nu a fost folosită într-un turneu real.** Sunt verificate prin teste automate și printr-un browser fără interfață, pe o singură mașină.
- **Sunetul** nu a fost ascultat de nimeni; testele confirmă doar că pornește fără erori.
- **Manetele** au fost încercate cu telefoane emulate, pe aceeași mașină cu ecranul; întârzierea prin Wi-Fi nu este măsurată.
- **Codurile QR** au fost citite optic din capturi de ecran, la toate cele 20 de mărimi, cu două decodoare; nu cu camera unui telefon.
- **Elvețianul informațional** produce împerecheri valide; studiul din 0.7 nu a găsit niciun avantaj față de împerecherea standard.
- **Duelul cu umbra ca format de turneu** a fost jucat doar de boți (în linia de comandă și în pagină, pe pilot automat).
- **Releul** a fost încercat doar pe aceeași mașină, nu între două rețele.
- **Umbra vie** a fost jucată doar de boți.
- **Scannerul QR** a fost încercat pe imagini generate și cu o cameră simulată, nu cu un telefon real.
- **Boții .wasm** au fost încercați într-un singur browser (Chromium fără interfață).
- **Overlay-ul „Momentul meciului”** a fost văzut într-o captură de ecran, nu într-o transmisie.
- **`--stun`** nu a fost încercat între două rețele.

### Limite de proiectare

- **Juriul** îi apără pe participanți de un organizator care ar declara alt scor; nu apără de un replay fabricat cu numele altcuiva. Fără juriu, replay-ul depus de un singur jucător așteaptă confirmarea adversarului (același replay sau același scor) ori decizia arbitrului.
- **Martorii** observă doar rescrierea istoriei pe care telefonul lor a apucat să o vadă.
- **Codul QR** cere ca telefonul care scanează să ajungă la serverul turneului; calculatoarele de joc pot rămâne fără rețea.
- **Fantoma** este un tabel de frecvențe, nu o rețea neurală; în situații nevăzute joacă botul standard.
- **Barajul** se joacă o singură dată pe grupă; dacă și el se încheie la egalitate de victorii, decide capul de serie. Peste șase participanți la egalitate nu se mai joacă baraj.
- **Traducerile** acoperă doar paginile de participant, în engleză și maghiară. Pagina arbitrului, jocul, overlay-urile și mesajele de eroare ale serverului rămân în română. Maghiara nu a fost revăzută de un vorbitor nativ.
- **Cititorul QR propriu** citește doar codurile făcute de DUEL (nivel L, versiunile 1–20).
- **Boții .wasm** din linia de comandă nu pot folosi virgulă mobilă. În pagină văd starea cu un cadru întârziere, în linia de comandă fără întârziere, deci același bot poate juca puțin diferit.
- **Traducerile** jocului acoperă meniul; mesajele din timpul meciului și câteva etichete compuse rămân în română.
- **Releul** trimite mesajele prin cereri HTTP la 30 ms; adaugă întârziere față de legătura directă și încarcă serverul turneului.
- **Memoria boților** are patru numere întregi; nu există tablouri sau funcții.

## Structură

- `crates/turnir-core` — motorul (bibliotecă, fără I/O): `engine`, `standings`, `rating`, `schedule`, `journal`, `extras` (operații, tragere, licitație, pronosticuri, șanse), `sha256`, `html`, `games`.
- `crates/duel-core` — DUEL: `game` (simulare, reguli, handicap, draft), `rollback` (netcode), `net` (pachete, angajament, rețea simulată), `replay`, `analysis` (momente-cheie), `bot`, `script` (limbajul boților), `ghost` (fantome), `neuro` (fantoma neurală), `shadow` (duelul cu umbra), `wasm` (interpretor WebAssembly), `auction`, `style`, `midi`, `sha256`. Fără dependențe.
- `crates/duel-cli` — binarul `duel`.
- `crates/duel-web` — puntea WebAssembly și sursele paginilor (`web/duel.src.html`, `web/buzunar.src.html`).
- `crates/turnir-cli` — pe lângă comenzi și server: `gate.rs` (replay → scor, juriu) și `archive.rs` (turneul-fișier, trofeul), `throne.rs` (tronul); paginile `predict.html` (pronosticuri), `pad.html` (manetă) și `scan.html` (cod QR).
- `crates/semn` — SHA-512 și Ed25519 pentru semnarea jurnalului, ca înveliș peste crate-urile RustCrypto `sha2` și `ed25519-dalek` (ramura `p0/rustcrypto`; pe `main` implementarea scrisă de mână).
- `index.html` și `site/` — pagina de prezentare în 8 limbi, servită la turnir.chiuta.ro (`scripts/build-site.py` o generează din `site/strings.py`), cu jocul, turneul de buzunar și o arhivă-exemplu.
- `examples/bot-wasm` — bot-exemplu în WebAssembly; `docs/BOT-WASM.md` descrie contractul.
- `crates/turnir-cli` — binarul `turnir` (comenzi + `server.rs`); paginile web sunt în `web/` și se includ în binar. Starea turneului este un fișier JSON.

## Limite cunoscute

- Rezultatele se introduc manual; TURNIR nu se conectează la jocuri sau la API-urile lor.
- Un scor se poate redeschide doar cât timp niciun meci care depinde de el nu are rezultat sau raport.
- Serverul nu are HTTPS și nici limitare de trafic; codurile de acces sunt potrivite pentru o rețea locală, nu pentru internet.
- Loturile sunt informative: rezultatele și ratingurile sunt pe echipă, nu pe jucător.
- Programarea automată nu ține cont de durate diferite pe etape.
- Nimic din toate acestea nu a fost încă folosit la un turneu cu oameni; totul a fost încercat cu boți și cu pagini conduse automat.
- Fantoma unui absent poate fi făcută doar din replay-urile lui deja păstrate în turneu (sau aduse cu `--from`); cine lipsește din prima rundă nu poate fi reprezentat.
- Pronosticurile nu cer cont: un nume poate fi luat de primul venit, iar cine nu redeschide pagina după meci rămâne cu pronosticul nedezvăluit (scorul cel mai rău).
- Șansele de titlu sunt o estimare din ratinguri calculate pe puține meciuri; la începutul turneului spun foarte puțin.
- Refacerea tabloului din operații se verifică în linia de comandă, nu și în pagina arhivei.
- Turneul de buzunar este un prototip: doar fiecare-cu-fiecare, schimb prin cod copiat sau QR arătat (fără citire cu camera), cheia stă în memoria browserului.
- Traducerile în 26 de limbi sunt asistate de inteligență artificială și nerevăzute de vorbitori nativi; textele noi din 0.10 sunt acoperite doar la butoane și titluri, nu și la propozițiile care conțin nume.

## Mărci

Numele jocurilor sunt folosite strict descriptiv și aparțin deținătorilor lor. TURNIR nu este afiliat cu niciun editor și nu conține cod, asset-uri sau date din aceste jocuri.

## Clean-room

Vezi [PROVENANCE.md](PROVENANCE.md).

## Calitate și securitate

Verificări rulate local (18 dec. 2026):

- cargo fmt --check: ok; clippy și test: nerulate (depășire de timp în mediul de verificare).
- `cargo audit`: nerulat (nu este instalat în mediul de verificare); dependențele sunt urmărite prin Dependabot.
- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).
