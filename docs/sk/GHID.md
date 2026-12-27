# Príručka organizátora

Od prázdneho notebooku až po archív turnaja. Všetko, čo nasleduje, funguje bez internetu, v lokálnej sieti.

## 1. Inštalácia

Stiahni binárky pre svoj systém zo stránky vydaní repozitára, alebo ich skompiluj:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Vytvoríš turnaj

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formáty: `single`, `double`, `rr` (každý s každým), `swiss`, `groups` (skupiny, potom play-off). Pri inej hre ako DUEL skóre nahlasujú účastníci; pri DUEL skóre pochádza zo záznamu.

Voliteľne, podpisový kľúč pre rozhodcovský denník:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Spustíš server

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresa | Pre koho |
|---|---|
| `/?token=…` | rozhodca: zápasy, účastníci, program, prenos, denník |
| `/joc` | účastníci, s osobným kódom (nájdeš ho na stránke rozhodcu) |
| `/pronostic` | diváci: odovzdané tipy |
| `/pagina` | verejná stránka turnaja |
| `/overlay?view=…` | zdroje pre OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | hra |
| `/buzunar` | vreckový turnaj (nemá spojenie s turnajom na serveri) |
| `/arhiva` | turnaj v jedinom súbore HTML |

Server nemá HTTPS. Používaj ho v sieti haly, nie na internete.

## 4. Žrebovanie

Keď účastník otvorí `/joc` so svojím kódom, telefón sám odovzdá tajné slovo ako odtlačok. Keď vstúpia všetci:

1. Na stránke rozhodcu pri **Účastníci** stlač **Uzavrieť podania**. Telefóny svoje slová odhalia samy.
2. Stlač **Použiť žreb**. Nasadenie vzíde zo všetkých slov; ani ty nemôžeš zvoliť poradie.
3. Stlač **Spustiť turnaj**.

Ak niekto stránku už neotvorí, **Použiť bez chýbajúcich** urobí žreb z odhalených slov. Ak žreb nechceš, turnaj spustíš priamo pred uzavretím podaní.

## 5. Zápasy

- **DUEL:** každý účastník klikne na odkaz zápasu na svojej stránke. Jeden hostí, druhý vstúpi s kódom miestnosti. Na konci záznam odíde sám do turnaja; server ho znova simuluje a vyráta skóre.
- **Iná hra:** každá strana napíše skóre. Stane sa oficiálnym, keď sa nahlásenia zhodujú; ak sa líšia, zápas ide do sporu a rozhodneš ty.
- **Niekto chýba** (skupiny alebo švajčiarsky systém, DUEL): stlač **X chýba** na karte zápasu. Súper hrá proti duchovi hráča X. Funguje to, len ak X už má v turnaji odohraný aspoň jeden zápas.
- **Hendikepová aukcia:** ktorýkoľvek z dvoch ju môže navrhnúť zo svojej stránky. Keď obaja odovzdajú ponuky, pravidlá zápasu sú tie, ktoré z nich vzišli, a server už neprijme inak odohraný záznam. **Zrušiť aukciu** ju vymaže.
- **Porota:** s `--jury N` pri vytvorení turnaja sa záznam stane skóre až potom, čo ho N ďalších účastníkov znova simulovalo na svojich telefónoch.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` dáva v každej fáze na začiatok najodpočinutejších. `schedule-check` ukáže nezrovnalosti a najkratšiu prestávku medzi dvoma zápasmi toho istého účastníka.

## 7. Prenos

Každý `overlay?view=…` je zdroj prehliadača pre OBS s priehľadným pozadím. V časti **Prenos** vyberieš zobrazený zápas; **Ukázať zápas, na ktorom záleží najviac** vyberie ten, ktorého výsledok najviac posunie šance na titul. Pre zápas DUEL hraný na projektore, s telefónmi ako ovládačmi, otvoríš odkaz **Veľká obrazovka** na tej istej stránke.

## 8. Na konci

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Archív je jediný súbor HTML s pavúkom, denníkom, hrou a všetkými záznamami; ktokoľvek ho otvorí, môže znova simulovať každý zápas. Pozri aj [VERIFICARE.md](VERIFICARE.md).

## 9. Odstúpenia, indície a sezóny

- **Kým beží `turnir serve`:** príkazy z terminálu, ktoré zapisujú do súboru turnaja, sa odmietnu vykonať; zastav server alebo použi stránku rozhodcu. Ak sa súbor na disku napriek tomu zmení (kópia, úprava), server ho znova načíta a akciu odmietne, aby si ju mohol zopakovať.
- **Pred podujatím:** `turnir doctor` skontroluje port, adresu v miestnej sieti (tú, ktorú zadávajú telefóny), hodiny, zápis na disk a či máš podpisový kľúč. `turnir serve` teraz vypisuje aj skutočnú adresu počítača.
- **Hráč odchádza alebo je diskvalifikovaný:** `turnir withdraw turneu.turnir „Nume”` (alebo **Odstúpiť** vedľa jeho mena, na karte Účastníci). Jeho zostávajúce zápasy sa kontumujú: súper dostane minimálne víťazné skóre a odstúpivší hráč zostane v tabuľke s tým, čo dovtedy odohral. Odstúpenie sa zapíše do denníka a pri `turnir verify` sa znova odvodí. Z programu sa nedá vrátiť; ak išlo o omyl, použi kópiu súboru urobenú vopred (kópiu rob pred každým odstúpením). Ak odstúpili obaja súperi zápasu, skóre zadá rozhodca.
- **Indície vzdania sa alebo dohodnutého zápasu:** `turnir audit turneu.turnir` prejde uložené záznamy a ukáže zápasy, v ktorých hráč nič nestláča, vôbec nestrieľa, drží stále ten istý stisk alebo v ktorých majú obaja zhodné vstupy. Sú to indície, nie verdikty: zápasy bez záznamu (skóre nahlásené ľuďmi) sa preveriť nedajú.
- **Čo sa zmenilo medzi dvoma súbormi:** `turnir diff a.turnir b.turnir` ukáže, či jeden stav nadväzuje na druhý, alebo kde sa histórie rozchádzajú, a potom účastníkov a zápasy, ktoré sa líšia.
- **Sezóna:** `turnir season --registry sezon.json t1.turnir t2.turnir …` overí každý turnaj opätovným prehraním operácií a prenáša rating Glicko-2 z jedného turnaja na ďalší; súbor registra uchováva ratingy pre budúcu sezónu.

## Keď niečo nefunguje

- **Telefón sa nedostane k serveru:** skontroluj `--bind 0.0.0.0` a že telefón je v rovnakej sieti; adresa je IP notebooku s portom.
- **Dvaja hráči sa nevedia spojiť priamo:** po niekoľkých sekundách zápas prejde sám cez relé servera.
- **Potvrdilo sa nesprávne skóre:** **Znova otvoriť**, kým žiadny zápas, ktorý od neho závisí, nemá výsledok.
- **Účastník vidí červený poplach o denníku alebo kľúči:** jeho telefón videl inú históriu, než je teraz. Zastav sa a vysvetli to pred všetkými.
<!-- traducere: sk=automat -->
