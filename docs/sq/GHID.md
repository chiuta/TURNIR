# Udhëzuesi i organizatorit

Nga një laptop i zbrazët deri te arkivi i turneut. Gjithçka më poshtë punon pa internet, në një rrjet lokal.

## 1. Instalimi

Shkarko skedarët binarë për sistemin tënd nga faqja e versioneve të depozitës, ose kompilo:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Krijon turneun

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formatet: `single`, `double`, `rr` (çdo ekip me çdo ekip), `swiss`, `groups` (grupe, pastaj eliminatore). Për një lojë tjetër nga DUEL, rezultatet i raportojnë pjesëmarrësit; për DUEL, rezultati vjen nga riprodhimi.

Opsionalisht, një çelës nënshkrimi për regjistrin e gjyqësimit:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Nis serverin

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresa | Për kë |
|---|---|
| `/?token=…` | gjyqtari: ndeshjet, pjesëmarrësit, programi, transmetimi, regjistri |
| `/joc` | pjesëmarrësit, me kodin personal (e sheh në faqen e gjyqtarit) |
| `/pronostic` | shikuesit: parashikime të angazhuara |
| `/pagina` | faqja publike e turneut |
| `/overlay?view=…` | burime për OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | loja |
| `/buzunar` | turneu i xhepit (nuk ka lidhje me turneun e serverit) |
| `/arhiva` | turneu në një skedar të vetëm HTML |

Serveri nuk ka HTTPS. Përdore në rrjetin e sallës, jo në internet.

## 4. Shorti

Kur një pjesëmarrës hap `/joc` me kodin e tij, telefoni dorëzon vetë një fjalë të fshehtë, si shenjë gishti. Kur kanë hyrë të gjithë:

1. Në faqen e gjyqtarit, te **Pjesëmarrësit**, shtyp **Mbyll dorëzimet**. Telefonat i zbulojnë vetë fjalët e tyre.
2. Shtyp **Zbato shortimin**. Kokat e serisë dalin nga të gjitha fjalët; as ti nuk mund ta zgjedhësh radhën.
3. Shtyp **Nis turneun**.

Nëse dikush nuk e hap më faqen, **Zbato pa ata që mungojnë** e bën shortin nga fjalët e zbuluara. Nëse nuk do short, e nis turneun drejtpërdrejt para se të mbyllësh dorëzimet.

## 5. Ndeshjet

- **DUEL:** çdo pjesëmarrës shtyp lidhjen e ndeshjes në faqen e tij. Njëri pret, tjetri hyn me kodin e dhomës. Në fund, riprodhimi shkon vetë te turneu; serveri e risimulon dhe nxjerr rezultatin.
- **Lojë tjetër:** secila palë shkruan rezultatin. Bëhet zyrtar kur raportet përputhen; nëse ndryshojnë, ndeshja hyn në konflikt dhe vendos ti.
- **Dikush mungon** (grupe ose sistem zviceran, DUEL): shtyp **X mungon** në kartën e ndeshjes. Kundërshtari luan kundër hijes së X-it. Punon vetëm nëse X ka të paktën një ndeshje të luajtur në turne.
- **Ankand handikapi:** cilido nga të dy mund ta propozojë nga faqja e tij. Pasi dorëzojnë të dy, rregullat e ndeshjes janë ato që dalin nga ofertat, dhe serveri nuk pranon më riprodhim tjetër. **Anulo ankandin** e fshin.
- **Juria:** me `--jury N` kur krijohet turneu, një riprodhim bëhet rezultat vetëm pasi N pjesëmarrës të tjerë e kanë risimuluar në telefonat e tyre.

## 6. Programi

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` i vë të parët, në çdo fazë, ata që janë më të pushuarit. `schedule-check` tregon mospërputhjet dhe pushimin më të shkurtër mes dy ndeshjeve të të njëjtit pjesëmarrës.

## 7. Transmetimi

Çdo `overlay?view=…` është një burim shfletuesi për OBS, me sfond transparent. Nga **Transmetimi** zgjedh ndeshjen e shfaqur; **Shfaq ndeshjen që ka më shumë rëndësi** zgjedh atë rezultati i së cilës i lëviz më shumë gjasat për titull. Për një ndeshje DUEL të luajtur në projektor, me telefonat si komanda, hap lidhjen **Ekran i madh** nga e njëjta faqe.

## 8. Në fund

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Arkivi është një skedar i vetëm HTML me tabelën, regjistrin, lojën dhe të gjitha riprodhimet; kushdo që e hap mund ta risimulojë çdo ndeshje. Shih edhe [VERIFICARE.md](VERIFICARE.md).

## 9. Tërheqje, sinjale dhe sezone

- **Sa kohë punon `turnir serve`:** komandat e terminalit që shkruajnë në skedarin e turneut refuzojnë të ekzekutohen; ndale serverin ose përdor faqen e gjyqtarit. Nëse skedari megjithatë ndryshon në disk (kopje, redaktim), serveri e lexon sërish dhe e refuzon veprimin, që ta përsëritësh.
- **Para ngjarjes:** `turnir doctor` kontrollon portën, adresën në rrjetin lokal (atë që e shkruajnë telefonat), orën, shkrimin në disk dhe nëse ke çelës nënshkrimi. `turnir serve` tani shfaq edhe adresën e vërtetë të kompjuterit.
- **Një lojtar largohet ose skualifikohet:** `turnir withdraw turneu.turnir „Nume”` (ose **Tërhiq** pranë emrit të tij, te skeda Pjesëmarrësit). Ndeshjet e tij të mbetura humbasin në tavolinë: kundërshtari merr rezultatin minimal fitues, ndërsa lojtari i tërhequr mbetet në klasifikim me atë që ka luajtur deri atëherë. Tërheqja hyn në regjistër dhe rindërtohet me `turnir verify`. Nuk mund të anulohet nga programi; nëse ka qenë gabim, përdor kopjen e skedarit të bërë më parë (bëje para çdo tërheqjeje). Nëse të dy kundërshtarët e një ndeshjeje janë tërhequr, rezultatin e vendos gjyqtari.
- **Sinjale braktisjeje ose ndeshjeje të rregulluar:** `turnir audit turneu.turnir` lexon riprodhimet e ruajtura dhe tregon ndeshjet ku një lojtar nuk shtyp asgjë, nuk gjuan fare, mban të njëjtën shtypje ose ku të dy kanë hyrje identike. Janë sinjale, jo vendime: ndeshjet pa riprodhim (rezultat i raportuar nga njerëzit) nuk mund të shqyrtohen.
- **Çfarë ka ndryshuar mes dy skedarëve:** `turnir diff a.turnir b.turnir` tregon nëse njëra gjendje e vazhdon tjetrën ose ku ndahen historitë, pastaj pjesëmarrësit dhe ndeshjet që ndryshojnë.
- **Sezoni:** `turnir season --registry sezon.json t1.turnir t2.turnir …` verifikon çdo turne duke i riluajtur operacionet dhe e çon vlerësimin Glicko-2 nga një turne te tjetri; skedari i regjistrit ruan vlerësimet për sezonin e ardhshëm.

## Kur diçka nuk punon

- **Një telefon nuk arrin te serveri:** kontrollo `--bind 0.0.0.0` dhe që telefoni është në të njëjtin rrjet; adresa është IP-ja e laptopit, me portën.
- **Dy lojtarë nuk lidhen dot drejtpërdrejt:** pas disa sekondash, ndeshja kalon vetë përmes relesë së serverit.
- **U konfirmua një rezultat i gabuar:** **Rihap**, për sa kohë asnjë ndeshje që varet prej tij nuk ka rezultat.
- **Pjesëmarrësi sheh një alarm të kuq për regjistrin ose çelësin:** telefoni i tij ka parë një histori tjetër nga ajo e tanishmja. Ndalo dhe sqaroje përballë të gjithëve.
<!-- traducere: sq=automat -->
