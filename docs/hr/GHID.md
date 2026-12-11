# Vodič za organizatore

Od praznog laptopa do arhive turnira. Sve što slijedi radi bez interneta, u lokalnoj mreži.

## 1. Instalacija

Preuzmi binarne datoteke za svoj sustav sa stranice izdanja repozitorija ili ih kompiliraj:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Stvaranje turnira

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formati: `single`, `double`, `rr` (svatko sa svakim), `swiss`, `groups` (skupine, pa doigravanje). Za igru koja nije DUEL rezultate prijavljuju sudionici; za DUEL rezultat dolazi iz snimke.

Po želji, ključ za potpisivanje sudačkog dnevnika:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Pokretanje poslužitelja

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresa | Za koga |
|---|---|
| `/?token=…` | sudac: mečevi, sudionici, raspored, prijenos, dnevnik |
| `/joc` | sudionici, s osobnim kodom (vidiš ga na stranici suca) |
| `/pronostic` | gledatelji: obvezane prognoze |
| `/pagina` | javna stranica turnira |
| `/overlay?view=…` | izvori za OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | igra |
| `/buzunar` | džepni turnir (nije povezan s turnirom na poslužitelju) |
| `/arhiva` | turnir u jednoj HTML datoteci |

Poslužitelj nema HTTPS. Koristi ga u mreži dvorane, ne na internetu.

## 4. Ždrijeb

Kad sudionik otvori `/joc` sa svojim kodom, telefon sam preda tajnu riječ, kao otisak. Kad su ušli svi:

1. Na stranici suca, u dijelu **Sudionici**, pritisneš **Zatvori prijave**. Telefoni sami otkrivaju svoje riječi.
2. Pritisneš **Primijeni ždrijeb**. Nositelji proizlaze iz svih riječi; ni ti ne možeš odabrati redoslijed.
3. Pritisneš **Pokreni turnir**.

Ako netko više ne otvori stranicu, **Primijeni bez onih koji nisu došli** provodi ždrijeb iz otkrivenih riječi. Ako ne želiš ždrijeb, turnir pokreneš izravno prije zatvaranja prijava.

## 5. Mečevi

- **DUEL:** svaki sudionik pritisne poveznicu meča na svojoj stranici. Jedan je domaćin, drugi ulazi s kodom sobe. Na kraju snimka sama odlazi na turnir; poslužitelj je ponovno simulira i izvodi rezultat.
- **Druga igra:** svaka strana upisuje rezultat. Postaje službeni kad se prijave podudaraju; ako se razlikuju, meč ulazi u spor i ti odlučuješ.
- **Netko nije došao** (skupine ili švicarski sustav, DUEL): pritisneš **X nije došao** na kartici meča. Protivnik igra protiv X-ova duha. Radi samo ako X u turniru već ima barem jedan odigran meč.
- **Dražba hendikepa:** bilo koji od njih dvoje može je predložiti sa svoje stranice. Kad oboje predaju ponude, pravila meča su ona proizašla iz ponuda, a poslužitelj više ne prima drukčiju snimku. **Otkaži dražbu** je briše.
- **Žiri:** uz `--jury N` pri stvaranju turnira snimka postaje rezultat tek nakon što je N drugih sudionika ponovno simulira na svojim telefonima.

## 6. Raspored

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` u svakoj fazi stavlja prve one koji su najodmorniji. `schedule-check` pokazuje nepodudaranja i najkraću stanku između dvaju mečeva istog sudionika.

## 7. Prijenos

Svaki `overlay?view=…` je izvor preglednika za OBS, s prozirnom pozadinom. Iz dijela **Prijenos** biraš prikazani meč; **Prikaži meč koji najviše znači** bira onaj čiji ishod najviše pomiče šanse za naslov. Za DUEL meč koji se igra na projektoru, s telefonima kao kontrolerima, otvoriš poveznicu **Veliki ekran** na istoj stranici.

## 8. Na kraju

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Arhiva je jedna HTML datoteka s turnirskom tablicom, dnevnikom, igrom i svim snimkama; svatko tko je otvori može ponovno simulirati svaki meč. Vidi i [VERIFICARE.md](VERIFICARE.md).

## Kad nešto ne radi

- **Telefon ne dolazi do poslužitelja:** provjeri `--bind 0.0.0.0` i je li telefon u istoj mreži; adresa je IP laptopa, s portom.
- **Dva se igrača ne mogu izravno povezati:** nakon nekoliko sekundi meč sam prelazi na relej poslužitelja.
- **Potvrđen je pogrešan rezultat:** **Ponovno otvori**, dok nijedan meč koji o njemu ovisi nema rezultat.
- **Sudionik vidi crveni alarm o dnevniku ili ključu:** njegov je telefon vidio drukčiju povijest od trenutačne. Zaustavi se i razjasni pred svima.
<!-- traducere: hr=automat -->
