# Proveniență (clean-room)

TURNIR și DUEL sunt scrise de la zero. Nu s-a consultat, decompilat sau copiat codul vreunei platforme de turnee, al vreunui joc sau al vreunei biblioteci de netcode existente, iar interfața și formatele de date sunt proprii.

## Surse folosite

| Componentă | Sursă publică |
|---|---|
| Schema capilor de serie în tablou | regulă matematică generală (suma seriilor dintr-un meci = mărimea tabloului + 1) |
| Eliminare dublă | descrierea generală a formatului: tablou principal, tablou secundar, finală mare cu meci decisiv |
| Fiecare-cu-fiecare | metoda cercului (algoritm clasic de programare a etapelor) |
| Sistem elvețian | principiile generale: împerechere pe grupe de punctaj, fără reîntâlniri, un singur liber de jucător; departajare Buchholz |
| Elo | formula publicată de Arpad Elo |
| Glicko-2 | Mark E. Glickman, „Example of the Glicko-2 system” (document public); testul reproduce exemplul numeric din lucrare |
| SHA-256 (jurnal) | standardul public FIPS 180-4; testele folosesc vectorii din standard |
| Data calendaristică din secunde Unix | algoritmul public „civil from days” (Howard Hinnant) |
| Server HTTP și Server-Sent Events | RFC 9112 și standardul HTML (EventSource), implementate direct peste `std::net` |
| Grupe + eliminatorii | repartizare „în șarpe” după capii de serie și încrucișarea locurilor 1–2 între grupe (practici generale de competiție) |
| Departajare la puncte egale | criteriul general al meciurilor directe, apoi diferența de scor |
| Programare automată | ordonare topologică pe etape, proiectată pentru TURNIR |
| DUEL — regulile jocului | proiectate pentru acest proiect; arenă, valori și artă ASCII proprii |
| Netcode rollback | principiul general descris public (predicția intrărilor, revenire la ultimul cadru confirmat, resimulare); structura sesiunii, pachetele și ferestrele sunt proprii |
| Sume de control | FNV-1a (algoritm public) |
| Generatoare pseudo-aleatoare | xorshift64 și pasul splitmix64 (algoritmi publici) |
| DUEL în browser | WebAssembly cu exporturi C simple (fără wasm-bindgen), Canvas 2D și WebRTC DataChannel — interfețe web standard; pagina și desenul sunt proprii |
| Angajament pentru sămânță | schema generală „angajează-te, apoi dezvăluie” (commit–reveal), cu SHA-256 |
| Coduri QR | standardul public ISO/IEC 18004 (mod octet, nivel L, versiunile 1–20); codificator propriu, verificat cu două decodoare independente |
| Limbajul boților | proiectat pentru acest proiect; analizor recursiv descendent clasic |
| Fantome | clonare de comportament tabelară (numărare de frecvențe), fără cod sau modele externe |
| Elvețian informațional | pondere derivată din formula probabilității de câștig Elo și din abaterea Glicko-2; algoritm lacom cu schimburi, propriu |
| Meci de baraj | practica generală de competiție (meci suplimentar la egalitate perfectă); regula exactă este proprie |
| Duelul cu umbra | format proiectat pentru acest proiect: bandă contra unui bot de referință, manșă contra benzii oglindite, verificare prin resimulare |
| Studiul elvețian | simulare Monte Carlo proprie; coeficientul de corelație a rangurilor al lui Spearman (formulă publică) |
| Ed25519 și SHA-512 | RFC 8032 și FIPS 180-4; implementare proprie, verificată cu vectorul din RFC și cu vectori produși de o bibliotecă independentă. Constantele SHA-512 sunt calculate din definiția lor (rădăcini cubice ale primelor 80 de numere prime) |
| Cititor QR | ISO/IEC 18004; binarizare adaptivă cu imagine integrală, repere 1:1:3:1:1, transformare proiectivă, Reed–Solomon cu Berlekamp–Massey — algoritmi publici, cod propriu |
| Fantomă neurală | perceptron cu un strat ascuns, antrenat prin coborâre pe gradient (metodă publică); trăsături și cod proprii |
| Boți WebAssembly | interfețele standard WebAssembly și Web Worker; contractul botului este propriu |
| Traduceri | scrise pentru acest proiect |
| Interpretor WebAssembly | specificația publică WebAssembly 1.0 (format binar și semantica instrucțiunilor), plus copierea și umplerea memoriei; cod propriu, verificat prin comparație cu același program compilat nativ |
| Releu de meci | proiectat pentru acest proiect: cutii poștale pe server, golite prin cereri HTTP |
| Turneul ca replay | proiectat pentru acest proiect: lista operațiilor, reaplicată de la zero și comparată cu tabloul |
| Tragere la sorți | schemă clasică de angajament și dezvăluire (amprentă SHA-256, FIPS 180-4), cu amestecare Fisher–Yates fără părtinire |
| Licitație de handicap | idee proprie, pe aceeași schemă de angajament; „avantajul egalului” este o convenție veche din șah (Armageddon), aplicată aici rundelor |
| Pronosticuri | scorul Brier (Brier, 1950, lucrare publicată) |
| Șanse de titlu | simulare Monte Carlo pe formula Elo publicată; măsura „meciului care contează” este proprie |
| Fișier MIDI | specificația publică Standard MIDI File 1.0 (format 0) |
| Crainic și vibrații | Web Speech API și Vibration API (standarde W3C); textele și tiparele sunt proprii |
| Turneu de buzunar | proiectat pentru acest proiect, peste Ed25519 (RFC 8032) din `semn` |
| Sunet | Web Audio API (standard W3C); maparea stării în sunet este proprie |

## Reguli pentru contribuții

1. Se implementează doar din comportament documentat public și din standarde sau lucrări publicate.
2. Nu se aduce cod, text de interfață, asset sau format proprietar din alt produs.
3. Fiecare algoritm nou primește un rând în tabelul de mai sus și un test derivat din specificație.
4. Profilele de joc conțin doar parametri de format; numele jocurilor sunt folosite descriptiv.
