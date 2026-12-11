# Příručka pořadatele

Od prázdného notebooku až po archiv turnaje. Všechno, co následuje, funguje bez internetu, v místní síti.

## 1. Instalace

Stáhni binární soubory pro svůj systém ze stránky vydání repozitáře, nebo si je zkompiluj:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Vytvoření turnaje

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formáty: `single`, `double`, `rr` (každý s každým), `swiss`, `groups` (skupiny, pak vyřazovací část). Pro jinou hru než DUEL skóre hlásí účastníci; pro DUEL pochází skóre ze záznamu.

Volitelně klíč pro podepisování deníku rozhodčího:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Spuštění serveru

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresa | Pro koho |
|---|---|
| `/?token=…` | rozhodčí: zápasy, účastníci, program, přenos, deník |
| `/joc` | účastníci, s osobním kódem (vidíš ho na stránce rozhodčího) |
| `/pronostic` | diváci: závazné tipy |
| `/pagina` | veřejná stránka turnaje |
| `/overlay?view=…` | zdroje pro OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | hra |
| `/buzunar` | kapesní turnaj (nemá souvislost s turnajem na serveru) |
| `/arhiva` | turnaj v jediném souboru HTML |

Server nemá HTTPS. Používej ho v síti v sále, ne na internetu.

## 4. Losování

Když účastník otevře `/joc` se svým kódem, telefon sám odevzdá tajné slovo, jako otisk. Jakmile se přihlásili všichni:

1. Na stránce rozhodčího, u **Účastníci**, stiskneš **Uzavřít odesílání**. Telefony samy odhalí svá slova.
2. Stiskneš **Použít los**. Nasazení vzejde ze všech slov; ani ty nemůžeš pořadí zvolit.
3. Stiskneš **Spustit turnaj**.

Pokud někdo stránku už neotevře, **Použít los bez chybějících** provede losování z odhalených slov. Pokud losování nechceš, turnaj spustíš rovnou, dřív než uzavřeš odesílání.

## 5. Zápasy

- **DUEL:** každý účastník klikne na odkaz zápasu na své stránce. Jeden hostí, druhý vstoupí s kódem místnosti. Na konci se záznam sám odešle na turnaj; server ho znovu odsimuluje a vyvodí skóre.
- **Jiná hra:** každá strana napíše skóre. Stane se oficiálním, když se hlášení shodují; pokud se liší, zápas přejde do sporu a rozhodneš ty.
- **Někdo chybí** (skupiny nebo švýcarský systém, DUEL): stiskneš **X chybí** na kartě zápasu. Soupeř hraje proti duchovi hráče X. Funguje to, jen když X už v turnaji odehrál alespoň jeden zápas.
- **Handicapová aukce:** může ji navrhnout kdokoli z obou na své stránce. Až odevzdají oba, jsou pravidla zápasu ta, která vzešla z nabídek, a server už nepřijme záznam jiného druhu. **Zrušit aukci** ji smaže.
- **Porota:** s `--jury N` při vytvoření turnaje se záznam stane skóre teprve poté, co ho N dalších účastníků znovu odsimulovalo na svých telefonech.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` v každé fázi řadí na začátek ty nejodpočatější. `schedule-check` ukáže neshody a nejkratší pauzu mezi dvěma zápasy téhož účastníka.

## 7. Přenos

Každý `overlay?view=…` je zdroj prohlížeče pro OBS, s průhledným pozadím. V **Přenos** vybereš zobrazený zápas; **Ukázat zápas, na kterém záleží nejvíc** vybere ten, jehož výsledek nejvíc změní šance na titul. Pro zápas DUEL hraný na projektoru, s telefony jako ovladači, otevři odkaz **Velká obrazovka** na stejné stránce.

## 8. Na konci

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Archiv je jediný soubor HTML s pavoukem, deníkem, hrou a všemi záznamy; kdokoli ho otevře, může každý zápas znovu odsimulovat. Viz také [VERIFICARE.md](VERIFICARE.md).

## Když něco nefunguje

- **Telefon se nedostane k serveru:** zkontroluj `--bind 0.0.0.0` a že je telefon ve stejné síti; adresa je IP notebooku s portem.
- **Dva hráči se nemohou spojit přímo:** po několika sekundách zápas sám přejde přes relay serveru.
- **Potvrdilo se špatné skóre:** **Znovu otevřít**, dokud žádný zápas, který na něm závisí, nemá výsledek.
- **Účastník vidí červený poplach o deníku nebo klíči:** jeho telefon viděl jinou historii než tu současnou. Zastav se a vyjasni to před všemi.

<!-- traducere: cs=automat -->
