# O ghido le organizatoroskoro

Katar jek laptop zuralo dži ki arhiva le turniroski. Sa so avel džal bi internet, ande jek lokalno rrjeta.

## 1. Instalaciji

Skin e binari vaš ćiro sistemo katar i pagina le versijengiri le depozitosko, vaj kompiliri:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Keres o turnir

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formati: `single`, `double`, `rr` (sako le sakoneha), `swiss`, `groups` (grupi, pale eliminaciji). Vaš aver khelibe sar DUEL, e skori raportinen len o participantura; vaš DUEL, o skor avel katar o replay.

Opcional, jek ključo vaš podpišaripen le žurnalosko le arbitrosko:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Startis o server

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresa | Vaš kon |
|---|---|
| `/?token=…` | arbitro: meča, participantura, program, transmisija, žurnalo |
| `/joc` | participantura, ćire personalno kodosa (dikhes les ki pagina le arbitrosko) |
| `/pronostic` | spektatora: angažime pronostiki |
| `/pagina` | i publično pagina le turniroski |
| `/overlay?view=…` | izvori vaš OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | o khelibe |
| `/buzunar` | o turnir vaš o xarno (nane phandlo le turnirosa katar o server) |
| `/arhiva` | o turnir ande jek HTML fišijo |

O server nane HTTPS. Xasnisar les ando rrjeta le sališaki, na pe internet.

## 4. O čhivipen pe bakhtalo

Kana jek participanto putrel `/joc` lesko kodosa, o telefon čhivel korkoro jek garudo lav, sar otisko. Kana sa aviline:

1. Ki pagina le arbitrosko, ki **Participantura**, dines pe **Phand o bičhaipena**. O telefonura sikaven korkoro e lava.
2. Dines pe **Lao o čhivipen**. O kapura le serijako ikljen katar sa e lava; ni tu našti ažutares o rando.
3. Dines pe **Startisar o turnir**.

Te ni jek na putrel mai i pagina, **Lao bi okola save nane** kerel o čhivipen katar e lava sikade. Te na kames čhivipen, startis direkt o turnir anglal te phandes o bičhaipena.

## 5. E meča

- **DUEL:** sako participanto dinel pe o linko le mečesko ki lesko pagina. Jek hostil, o aver del andre e kodosa le kamerako. Ando agor, o replay džal korkoro ando turnir; o server pale simulil les the lel o skor.
- **Aver khelibe:** sako rig irinel o skor. Ovel oficialno kana e raporti si jeke; te si diferenti, o meči džal ande disputa the tu odlučis.
- **Ni jek nane** (grupi vaj helvetikano, DUEL): dines pe **X nane** pe kartela le mečesko. O protivniko khelel pale o fantomo le X. Kerel buti korkoro te o X ješ si les xarne jek khelo meči ando turnir.
- **Licitacija le handikaposki:** jek katar e duj šaj ando la katar lesko pagina. Palo so den len e duj, e regule le mečesko si okola ikljine katar e ponude, the o server ni lel aver sort replay. **Anulisar i licitacija** čhingarel la.
- **Žuri:** le `--jury N` ando kerdipen le turniroskoro, jek replay ovel skor korkoro palo so N avera participantura pale simulisardam les pe lengere telefonura.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` čhivel len anglal, ande sako etapa, okolen save si maj odihnime. `schedule-check` sikavel e nepotrivipena the i maj xarni pauza maškar duj meča le jeke participantosko.

## 7. Transmisija

Sako `overlay?view=…` si jek browser izvoro vaš OBS, e transparentno fonosa. Katar **Regija** alosares o meči sikado; **Sikav o meči savo si but important** alosarel okova savesko rezultato mišcarel maj but e šansi pe titlo. Vaš jek meči DUEL khelo pe proiektori, e telefonurenca sar manete, putares o linko **Baro ekrano** katar i jek pagina.

## 8. Ando agor

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

I arhiva si jek HTML fišijo e tabloua, e žurnalosa, le khelibesa the sare e replayenca; sako šaj putrel la the šaj pale simulil sako meči. Dikh the [VERIFICARE.md](VERIFICARE.md).

## Kana ništo na kerel buti

- **Jek telefon na ankalel ko server:** verifikis `--bind 0.0.0.0` the kaj o telefon si ando jek rrjeta; i adresa si o IP le laptoposko, o portosa.
- **Duj khelutne našti phandenpe direkto:** palo cikne sekundi, o meči nakhel korkoro prekal o relej le serveroskoro.
- **Jek skor bilačho sas konfirmime:** **Putar pale**, sa o vakti save ni jek meči savo ažutil lestar nane rezultato.
- **O participanto dikhel jek lolo alarma vaš o žurnalo vaj o ključo:** lesko telefon dikhlja aver istorija katar okova so si akana. Ačhav the lačhar anglal sarenge.
<!-- traducere: rmy=automat -->
