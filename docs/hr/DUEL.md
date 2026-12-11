# DUEL

Dvoboj 1 na 1 u areni s preprekama. Svaki igrač ima tri života po rundi, jednu paljbu i jedan izmak. Simulacija koristi samo cijele brojeve, pa isti unosi daju isti meč na svakom uređaju. Odatle dolaze provjerljive snimke.

## Kontrole

| | Igrač A | Igrač B |
|---|---|---|
| Kretanje | W A S D | strelice |
| Paljba | F | K |
| Izmak | G | L |

Na telefonu se pojavljuju križ smjerova i dva gumba. Sam pred računalom možeš koristiti oba skupa tipki.

## Načini

- **Protiv bota**, **dva igrača na istoj tipkovnici**, **bot protiv bota**.
- **Preko mreže:** jedan je domaćin i dobiva kod sobe, drugi ulazi s njim. Veza je izravna između preglednika (WebRTC); ako ne uspije, meč ide preko releja poslužitelja TURNIR. Netcode je rollback: tvoja igra ne čeka mrežu.
- **Dvoboj sa sjenom:** svatko snimi svoju vrpcu, pa igra jedan dio protiv tuđe vrpce. Ne morate biti povezani istodobno.
- **Veliki ekran:** igra radi na projektoru, a telefoni su kontroleri.

## Snimke

Nakon svakog meča možeš preuzeti datoteku `.tdr` ili je prikazati kao niz QR kodova. Kad se ponovno otvori, snimka se ponovno simulira i odbija ako ne daje ishod koji tvrdi. Iz snimke možeš:

- vidjeti automatski pronađene ključne trenutke;
- **preuzeti kontrolu:** staviš pauzu i sam/a igraš jednu od strana od tog okvira, protiv zabilježenih unosa druge;
- odigrati cijeli meč protiv vrpce jednog od igrača;
- istrenirati **duha** (tablica ili mala mreža) koji oponaša stil igrača.

## Neobavezna pravila

Hendikep (manje života za jednu stranu), nacrt pravila (gubitnik runde bira mutaciju), četiri mutacije (brzi projektili, brzi izmak, promijenjena arena, brza paljba) i prednost jednakog, koju koristi dražba hendikepa.

## Pristupačnost

- **Zvuk:** protivnik i projektili čuju se u stereu; visina zvuka pokazuje položaj po vertikali.
- **Naslijepo:** bez slike, samo po sluhu.
- **Komentator:** govoreni komentar meča (rumunjski, engleski, mađarski), glasom preglednika.
- **Haptika:** jedan puls za projektil slijeva, dva za zdesna, duži kad je blizu.

Nijedno od toga još nisu isprobali slijepi igrači ni igrači s gluhoslijepoćom; to je prvi prijedlog.

## Botovi

- **Skripta:** popis pravila oblika `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` opisuje jezik; stranica ima uređivač.
- **WebAssembly:** bilo koji jezik koji se kompilira u WASM. Ugovor je u [BOT-WASM.md](../BOT-WASM.md).

## Naredbeni redak

```sh
duel demo --a 3 --b 1 --replay meci.tdr       # meci printr-o rețea simulată
duel host / duel join <adresă:port>           # meci prin UDP
duel verify meci.tdr                          # resimulare
duel highlights meci.tdr                      # momente-cheie
duel league 1 3 bot1.bot bot2.wasm           # ligă de boți, cu amprentă reproductibilă
duel ghost train --player Ana -o ana.ghost meci1.tdr meci2.tdr
duel branch bază.tdr ramură.tdr               # verifică o ramură „preia controlul”
duel style --player Ana --candidate nou.tdr vechi1.tdr vechi2.tdr
duel anthem meci.tdr -o imn.mid               # imnul meciului, fișier MIDI
duel help                                     # lista completă
```

UDP nije šifriran i ne provjerava autentičnost protivnika: koristi ga u mreži od povjerenja.
<!-- traducere: hr=automat -->
