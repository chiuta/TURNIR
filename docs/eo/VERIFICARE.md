# Kion vi povas kontroli mem

TURNIR estas farita tiel, ke ne necesas kredi iun: nek la organizanton, nek la servilon, nek ĉi tiun dokumenton.

| Aserto | Kiel vi kontrolas | Kion ĝi ne kovras |
|---|---|---|
| La poentaro de DUEL-matĉo estas tiu ludita | `duel verify meci.tdr`, aŭ vi malfermas la reludon en la paĝo de la ludo; la arkivo havas la butonon **Rekontroli la tutan turniron** | Ĝi ne pruvas, kiu tenis la stirilon |
| La protokolo de la arbitro ne estis reskribita | `turnir verify cupa.json`; la telefonoj de la partoprenantoj mem komparas la fingrospuron | Nesubskribitan protokolon povas refari de komenco ĝis fino tiu, kiu havas la dosieron |
| La protokolo apartenas al la organizanto | `turnir verify cupa.json --pubkey <cheia anunțată>` | La ŝlosilo devas esti anoncita per alia vojo ol la dosiero |
| La tabelo rezultas el tio, kio okazis | `turnir verify` rekonstruas la turniron el la operacioj kaj komparas ĝin | La kontrolo ekzistas nur en la komandlinio, ne en la arkivo |
| La lotumo ne estis aranĝita | `turnir verify` rekalkulas la ordon el la malkaŝitaj vortoj | Kiu ne malkaŝas sian vorton, tiun oni povas lasi ekster la lotumo, videble |
| La fantomo de la forestanto ludis honeste | La servilo komparas ĉiun kadron kun la modelo konservita en la dosiero | La fantomo estas nur tiom bona, kiom la reludoj, el kiuj ĝi lernis |
| La handikapa aŭkcio estis respektata | La reludo portas la regulojn; la servilo rifuzas tiun ludatan alie | — |
| Prognozo ne estis ŝanĝita post la matĉo | La fingrospuro sendita antaŭe devas kongrui kun la malkaŝo | La nomoj ne estas kontoj: la unua veninto prenas ĝin |
| Ligo de robotoj estas tiu publikigita | `duel league … --expect <amprentă>` | — |
| Rezulto de poŝa turniro estas reala | La paĝo kontrolas la Ed25519-subskribojn de ambaŭ kontraŭuloj | Kiu perdas la datenojn de sia retumilo, perdas sian ŝlosilon |

## Kion neniu kontrolis

- Turniron kun realaj homoj kaj telefonoj.
- La matĉan relajson inter du malsamaj retoj.
- La realigon de Ed25519 fare de revizoro.
- La komandon `keygen` en Windows (ĝi kompilas, sed ne estis ruligita).
- La sonon, la rakontanton kaj la vibrojn, kun ludantoj kiuj bezonas ilin.

La malfermitaj problemoj estas en [ISSUES.md](../ISSUES.md).
<!-- traducere: eo=automat -->
