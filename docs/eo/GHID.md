# Gvidilo de la organizanto

De malplena tekkomputilo ĝis la arkivo de la turniro. Ĉio sekva funkcias sen interreto, en loka reto.

## 1. Instalado

Elŝutu la programojn por via sistemo el la paĝo de eldonoj de la deponejo, aŭ kompilu:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Vi kreas la turniron

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formatoj: `single`, `double`, `rr` (ĉiu kontraŭ ĉiu), `swiss`, `groups` (grupoj, poste eliminrondoj). Por alia ludo ol DUEL, la poentarojn raportas la partoprenantoj; por DUEL, la poentaro venas el la reludo.

Laŭvole, subskriba ŝlosilo por la protokolo de la arbitro:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Vi startigas la servilon

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adreso | Por kiu |
|---|---|
| `/?token=…` | arbitro: matĉoj, partoprenantoj, programo, elsendo, protokolo |
| `/joc` | partoprenantoj, per la persona kodo (vi vidas ĝin en la paĝo de la arbitro) |
| `/pronostic` | spektantoj: engaĝitaj prognozoj |
| `/pagina` | publika paĝo de la turniro |
| `/overlay?view=…` | fontoj por OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | la ludo |
| `/buzunar` | la poŝa turniro (ĝi ne rilatas al la turniro sur la servilo) |
| `/arhiva` | la turniro en unu HTML-dosiero |

La servilo ne havas HTTPS. Uzu ĝin en la reto de la salono, ne en interreto.

## 4. La lotumo

Kiam partoprenanto malfermas `/joc` per sia kodo, lia telefono mem sendas sekretan vorton, kiel fingrospuron. Kiam ĉiuj aliĝis:

1. En la paĝo de la arbitro, ĉe **Partoprenantoj**, vi premas **Fermi la sendojn**. La telefonoj mem malkaŝas siajn vortojn.
2. Vi premas **Apliki la lotumon**. La semoj eliras el ĉiuj vortoj; eĉ vi ne povas elekti la ordon.
3. Vi premas **Komenci la turniron**.

Se iu ne plu malfermas la paĝon, **Apliki sen la forestantoj** faras la lotumon el la malkaŝitaj vortoj. Se vi ne volas lotumon, vi komencas la turniron rekte, antaŭ ol fermi la sendojn.

## 5. La matĉoj

- **DUEL:** ĉiu partoprenanto premas la ligilon de la matĉo en sia paĝo. Unu gastigas, la alia eniras per la kodo de la ĉambro. Fine la reludo sendiĝas mem al la turniro; la servilo resimulas ĝin kaj eligas la poentaron.
- **Alia ludo:** ĉiu flanko skribas la poentaron. Ĝi fariĝas oficiala, kiam la raportoj kongruas; se ili diferencas, la matĉo eniras en disputon kaj vi decidas.
- **Iu mankas** (grupoj aŭ svisa sistemo, DUEL): vi premas **X forestas** sur la karto de la matĉo. La kontraŭulo ludas kontraŭ la fantomo de X. Tio funkcias nur se X jam havas almenaŭ unu luditan matĉon en la turniro.
- **Handikapa aŭkcio:** ĉiu el la du povas proponi ĝin el sia paĝo. Kiam ambaŭ sendis, la reguloj de la matĉo estas tiuj rezultintaj el la ofertoj, kaj la servilo ne plu ricevas alian specon de reludo. **Nuligi la aŭkcion** forigas ĝin.
- **Ĵurio:** per `--jury N` ĉe la kreo de la turniro, reludo fariĝas poentaro nur kiam N aliaj partoprenantoj resimulis ĝin per siaj telefonoj.

## 6. Programo

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` metas unue, en ĉiu etapo, la plej ripozintajn. `schedule-check` montras la konfliktojn kaj la plej mallongan paŭzon inter du matĉoj de la sama partoprenanto.

## 7. Elsendo

Ĉiu `overlay?view=…` estas retumila fonto por OBS, kun travidebla fono. El **Elsendo** vi elektas la montratan matĉon; **Montri la plej gravan matĉon** elektas tiun, kies rezulto plej multe movas la ŝancojn por la titolo. Por DUEL-matĉo ludata sur projekciilo, kun telefonoj kiel stiriloj, vi malfermas la ligilon **Granda ekrano** el la sama paĝo.

## 8. Fine

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

La arkivo estas unu HTML-dosiero kun la tabelo, la protokolo, la ludo kaj ĉiuj reludoj; ĉiu, kiu malfermas ĝin, povas resimuli ĉiun matĉon. Vidu ankaŭ [VERIFICARE.md](VERIFICARE.md).

## 9. Retiriĝoj, indikoj kaj sezonoj

- **Dum `turnir serve` funkcias:** la terminalaj komandoj, kiuj skribas en la dosieron de la turniro, rifuzas; haltigu la servilon aŭ uzu la paĝon de la arbitro. Se la dosiero tamen ŝanĝiĝas sur la disko (kopio, redaktado), la servilo relegas ĝin kaj rifuzas la agon, por ke vi povu ripeti ĝin.
- **Antaŭ la evento:** `turnir doctor` kontrolas la pordon, la adreson en la loka reto (tiun, kiun la telefonoj tajpas), la horloĝon, skribadon al disko kaj ĉu vi havas subskriban ŝlosilon. `turnir serve` nun montras ankaŭ la veran adreson de la komputilo.
- **Ludanto foriras aŭ estas malkvalifikita:** `turnir withdraw turneu.turnir „Nume”` (aŭ **Retiriĝi** apud lia nomo, en la langeto Partoprenantoj). Liaj restantaj matĉoj perdiĝas per decido de la tablo: la kontraŭulo ricevas la minimuman venkan poentaron, kaj la retiriĝinta ludanto restas en la klasifiko kun tio, kion li ĝis tiam ludis. La retiriĝo eniras la protokolon kaj refariĝas ĉe `turnir verify`. Oni ne povas malfari ĝin el la programo; se temis pri eraro, uzu la kopion de la dosiero faritan antaŭe (faru unu antaŭ ĉiu retiriĝo). Se ambaŭ kontraŭuloj de matĉo retiriĝis, la poentaron metas la arbitraciisto.
- **Indikoj pri forlaso aŭ aranĝita matĉo:** `turnir audit turneu.turnir` legas la konservitajn reludojn kaj montras la matĉojn, en kiuj ludanto premas nenion, tute ne pafas, tenas la saman premon aŭ en kiuj ambaŭ havas identajn enigojn. Temas pri indikoj, ne verdiktoj: matĉoj sen reludo (poentaro raportita de homoj) ne povas esti ekzamenataj.
- **Kio ŝanĝiĝis inter du dosieroj:** `turnir diff a.turnir b.turnir` montras ĉu unu stato daŭrigas la alian aŭ kie la historioj disiĝas, poste la partoprenantojn kaj matĉojn, kiuj diferencas.
- **Sezono:** `turnir season --registry sezon.json t1.turnir t2.turnir …` kontrolas ĉiun turniron per reludo de la operacioj kaj transportas la takson Glicko-2 de unu turniro al la sekva; la registro-dosiero konservas la taksojn por la venonta sezono.

## Kiam io ne funkcias

- **Telefono ne atingas la servilon:** kontrolu `--bind 0.0.0.0` kaj ke la telefono estas en la sama reto; la adreso estas la IP de la tekkomputilo, kun la pordo.
- **Du ludantoj ne povas ligiĝi rekte:** post kelkaj sekundoj, la matĉo mem pasas tra la relajso de la servilo.
- **Malĝusta poentaro estis konfirmita:** **Remalfermi**, dum neniu matĉo dependanta de ĝi havas rezulton.
- **La partoprenanto vidas ruĝan alarmon pri la protokolo aŭ la ŝlosilo:** lia telefono vidis alian historion ol la nuna. Haltu kaj klarigu antaŭ ĉiuj.
<!-- traducere: eo=automat -->
