# Ghidul organizatorului

De la un laptop gol până la arhiva turneului. Tot ce urmează merge fără internet, într-o rețea locală.

## 1. Instalare

Descarcă binarele pentru sistemul tău din pagina de versiuni a depozitului, sau compilează:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Creezi turneul

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formate: `single`, `double`, `rr` (fiecare cu fiecare), `swiss`, `groups` (grupe, apoi eliminatorii). Pentru alt joc decât DUEL, scorurile le raportează participanții; pentru DUEL, scorul vine din replay.

Opțional, o cheie de semnare pentru jurnalul de arbitraj:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Pornești serverul

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresă | Pentru cine |
|---|---|
| `/?token=…` | arbitru: meciuri, participanți, program, transmisie, jurnal |
| `/joc` | participanți, cu codul personal (îl vezi în pagina arbitrului) |
| `/pronostic` | spectatori: pronosticuri angajate |
| `/pagina` | pagina publică a turneului |
| `/overlay?view=…` | surse pentru OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | jocul |
| `/buzunar` | turneul de buzunar (nu are legătură cu turneul de pe server) |
| `/arhiva` | turneul într-un singur fișier HTML |

Serverul nu are HTTPS. Folosește-l în rețeaua sălii, nu pe internet.

## 4. Tragerea la sorți

Când un participant deschide `/joc` cu codul lui, telefonul depune singur un cuvânt secret, ca amprentă. Când au intrat toți:

1. În pagina arbitrului, la **Participanți**, apeși **Închide depunerile**. Telefoanele își dezvăluie singure cuvintele.
2. Apeși **Aplică tragerea**. Capii de serie ies din toate cuvintele; nici tu nu poți alege ordinea.
3. Apeși **Pornește turneul**.

Dacă cineva nu mai deschide pagina, **Aplică fără cei care lipsesc** face tragerea din cuvintele dezvăluite. Dacă nu vrei tragere, pornești direct turneul înainte de a închide depunerile.

## 5. Meciurile

- **DUEL:** fiecare participant apasă pe legătura meciului din pagina lui. Unul găzduiește, celălalt intră cu codul camerei. La final, replay-ul pleacă singur la turneu; serverul îl resimulează și scoate scorul.
- **Alt joc:** fiecare parte scrie scorul. Devine oficial când rapoartele coincid; dacă diferă, meciul intră în dispută și decizi tu.
- **Cineva lipsește** (grupe sau elvețian, DUEL): apeși **X lipsește** pe cardul meciului. Adversarul joacă contra fantomei lui X. Merge doar dacă X are deja cel puțin un meci jucat în turneu.
- **Licitație de handicap:** oricare dintre cei doi o poate propune din pagina lui. După ce depun amândoi, regulile meciului sunt cele ieșite din oferte, iar serverul nu mai primește alt fel de replay. **Anulează licitația** o șterge.
- **Juriu:** cu `--jury N` la crearea turneului, un replay devine scor abia după ce N alți participanți l-au resimulat pe telefoanele lor.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` îi pune primii, în fiecare etapă, pe cei mai odihniți. `schedule-check` arată nepotrivirile și cea mai scurtă pauză dintre două meciuri ale aceluiași participant.

## 7. Transmisie

Fiecare `overlay?view=…` este o sursă de browser pentru OBS, cu fundal transparent. Din **Transmisie** alegi meciul afișat; **Arată meciul care contează cel mai mult** îl alege pe cel al cărui rezultat mută cel mai mult șansele de titlu. Pentru un meci DUEL jucat pe proiector, cu telefoanele drept manete, deschizi legătura **Ecran mare** din aceeași pagină.

## 8. La final

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Arhiva este un singur fișier HTML cu tabloul, jurnalul, jocul și toate replay-urile; oricine o deschide poate resimula fiecare meci. Vezi și [VERIFICARE.md](VERIFICARE.md).

## 9. Retrageri, indicii și sezoane

- **Cât rulează `turnir serve`:** comenzile din terminal care scriu în fișierul turneului refuză; oprește serverul sau folosește pagina arbitrului. Dacă fișierul se schimbă totuși pe disc (copie, editare), serverul îl recitește și refuză acțiunea, ca să o poți repeta.
- **Înainte de eveniment:** `turnir doctor` verifică portul, adresa din rețeaua locală (cea pe care o tastează telefonii), ceasul, scrierea pe disc și dacă ai o cheie de semnare. `turnir serve` afișează acum și adresa reală a calculatorului.
- **Un jucător pleacă sau este descalificat:** `turnir withdraw turneu.turnir „Nume”` (sau **Retrage** lângă numele lui, în fila Participanți). Meciurile lui rămase se pierd la masa verde: adversarul primește scorul minim câștigător, iar jucătorul retras rămâne în clasament cu ce a jucat până atunci. Retragerea intră în jurnal și se reface la `turnir verify`. Nu se poate anula din program; dacă a fost o greșeală, folosește copia fișierului făcută înainte (fă una înainte de fiecare retragere). Dacă ambii adversari ai unui meci sunt retrași, scorul îl pune arbitrul.
- **Indicii de abandon sau meci aranjat:** `turnir audit turneu.turnir` citește replay-urile păstrate și arată meciurile în care un jucător nu apasă nimic, nu trage deloc, ține aceeași apăsare sau în care cei doi au intrări identice. Sunt indicii, nu verdicte: meciurile fără replay (scor raportat de oameni) nu se pot examina.
- **Ce s-a schimbat între două fișiere:** `turnir diff a.turnir b.turnir` arată dacă una dintre stări o continuă pe cealaltă sau unde se despart istoriile, apoi participanții și meciurile care diferă.
- **Sezon:** `turnir season --registry sezon.json t1.turnir t2.turnir …` verifică fiecare turneu prin reluarea operațiilor și duce ratingul Glicko-2 de la un turneu la următorul; fișierul de registru păstrează ratingurile pentru sezonul viitor.

## Când ceva nu merge

- **Un telefon nu ajunge la server:** verifică `--bind 0.0.0.0` și că telefonul este în aceeași rețea; adresa este IP-ul laptopului, cu portul.
- **Doi jucători nu se pot lega direct:** după câteva secunde, meciul trece singur prin releul serverului.
- **Un scor greșit a fost confirmat:** **Redeschide**, cât timp niciun meci care depinde de el nu are rezultat.
- **Participantul vede o alarmă roșie despre jurnal sau cheie:** telefonul lui a văzut altă istorie decât cea de acum. Oprește-te și lămurește în fața tuturor.
