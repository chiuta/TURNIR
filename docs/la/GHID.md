# Ductus ordinatoris

Ab computatro portabili vacuo ad archivum certaminis. Omnia quae sequuntur sine interrete operantur, in rete locali.

## 1. Institutio

Binaria pro systemate tuo e pagina emissionum repositorii deprome, vel compila:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Certamen creas

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formae: `single`, `double`, `rr` (omnes cum omnibus), `swiss`, `groups` (greges, deinde eliminatoria). Pro alio ludo quam DUEL, puncta participantes referunt; pro DUEL, punctum ex repetitione venit.

Optione, clavis signandi pro commentario arbitri:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Servatorem incipis

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Inscriptio | Pro quo |
|---|---|
| `/?token=…` | arbiter: certamina, participantes, tabula horaria, emissio, commentarius |
| `/joc` | participantes, cum codice privato (in pagina arbitri vides) |
| `/pronostic` | spectatores: coniecturae obligatae |
| `/pagina` | pagina publica certaminis |
| `/overlay?view=…` | fontes pro OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | ludus |
| `/buzunar` | certamen in sinu (cum certamine servatoris non cohaeret) |
| `/arhiva` | certamen in uno fasciculo HTML |

Servator HTTPS non habet. In rete aulae utere, non in interrete.

## 4. Sortitio

Cum participans `/joc` cum suo codice aperit, telephonum ipsum verbum arcanum ut vestigium deponit. Cum omnes intraverunt:

1. In pagina arbitri, apud **Participantes**, premis **Depositiones claude**. Telephona verba sua per se revelant.
2. Premis **Sortitionem applica**. Capita ordinis ex omnibus verbis exeunt; ne tu quidem ordinem eligere potes.
3. Premis **Certamen incipe**.

Si quis paginam non iam aperit, **Applica sine absentibus** sortitionem ex verbis revelatis facit. Si sortitionem non vis, certamen statim incipis ante quam depositiones claudis.

## 5. Certamina

- **DUEL:** quisque participans nexum certaminis in sua pagina premit. Unus hospitat, alter cum codice cubiculi intrat. In fine, repetitio ipsa ad certamen it; servator eam resimulat et punctum extrahit.
- **Alius ludus:** utraque pars punctum scribit. Officiale fit cum relationes congruunt; si discrepant, certamen in discrepantiam intrat et tu decernis.
- **Aliquis abest** (greges vel ratio Helvetica, DUEL): premis **X abest** in charta certaminis. Adversarius contra umbram X ludit. Operatur tantum si X iam saltem unum certamen in certamine lusit.
- **Licitatio impedimenti:** uterque eam e pagina sua proponere potest. Postquam ambo deposuerunt, regulae certaminis sunt eae ex oblationibus ortae, et servator aliud genus repetitionis non iam accipit. **Licitationem revoca** eam delet.
- **Iudices:** cum `--jury N` ad certamen creandum, repetitio fit punctum tantum postquam N alii participantes eam in telephonis suis resimulaverunt.

## 6. Tabula horaria

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` in quoque gradu eos qui maxime refecti sunt primos ponit. `schedule-check` discrepantias et brevissimam intermissionem inter duo certamina eiusdem participantis monstrat.

## 7. Emissio

Quodque `overlay?view=…` est fons navigatri pro OBS, cum fundo transparenti. Ex **Emissio** certamen ostensum eligis; **Ostende certamen quod plurimum refert** id eligit cuius eventus spem victoriae plurimum movet. Pro certamine DUEL in proiectore lusum, cum telephonis ut manubriis, nexum **Velum magnum** ex eadem pagina aperis.

## 8. In fine

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Archivum est unus fasciculus HTML cum tabula, commentario, ludo et omnibus repetitionibus; quivis qui eum aperit omne certamen resimulare potest. Vide etiam [VERIFICARE.md](VERIFICARE.md).

## 9. Recessus, indicia et tempora

- **Dum `turnir serve` currit:** mandata terminalis quae in fasciculum certaminis scribunt recusant; servatorem siste vel pagina arbitri utere. Si fasciculus nihilominus in disco mutatur (exemplar, recensio), servator eum iterum legit et actionem recusat, ut eam repetere possis.
- **Ante eventum:** `turnir doctor` portam, inscriptionem in rete locali (eam quam telephona scribunt), horologium, scripturam in discum et num clavem subsignandi habeas inspicit. `turnir serve` nunc etiam veram computatri inscriptionem ostendit.
- **Lusor abit vel excluditur:** `turnir withdraw turneu.turnir „Nume”` (vel **Recede** iuxta nomen eius, in tabula Participantium). Certamina eius reliqua ex officio amittuntur: adversarius minimum punctum victoriae accipit, lusor recessus in indice manet cum eo quod ad id tempus lusit. Recessus in commentarium intrat et per `turnir verify` reficitur. In programmate revocari non potest; si error fuit, exemplar fasciculi ante factum adhibe (fac unum ante omnem recessum). Si ambo adversarii certaminis recesserunt, punctum arbiter ponit.
- **Indicia desertionis vel certaminis compositi:** `turnir audit turneu.turnir` repetitiones servatas legit et certamina ostendit in quibus lusor nihil premit, omnino non iacit, eundem pressum tenet, aut in quibus ambo introitus identicos habent. Indicia sunt, non sententiae: certamina sine repetitione (punctum ab hominibus relatum) examinari non possunt.
- **Quid inter duos fasciculos mutatum sit:** `turnir diff a.turnir b.turnir` ostendit utrum alter status alterum continuet an ubi historiae divergant, deinde participantes et certamina quae differunt.
- **Tempus (season):** `turnir season --registry sezon.json t1.turnir t2.turnir …` unumquodque certamen operationibus repetitis verificat et aestimationem Glicko-2 ab uno certamine ad proximum transfert; fasciculus tabularii aestimationes in tempus futurum servat.

## Cum quid non operatur

- **Telephonum servatorem non attingit:** `--bind 0.0.0.0` inspice et telephonum in eodem rete esse; inscriptio est IP computatri portabilis, cum porta.
- **Duo lusores directe nectere non possunt:** post paucas secundas, certamen per relay servatoris per se transit.
- **Punctum erroneum confirmatum est:** **Reaperi**, dum nullum certamen ab eo pendens eventum habet.
- **Participans signum rubrum de commentario vel clave videt:** telephonum eius aliam historiam vidit quam nunc est. Siste et coram omnibus explana.
<!-- traducere: la=automat -->
