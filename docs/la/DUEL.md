# DUEL

Certamen unum contra unum in arena cum impedimentis. Quisque lusor tres vitas per circum, unum ignem et unam evasionem habet. Simulatio solis numeris integris utitur, ergo eadem inputa idem certamen dant in quovis instrumento. Hinc veniunt repetitiones probabiles.

## Imperia

| | Lusor A | Lusor B |
|---|---|---|
| Motus | W A S D | sagittae |
| Ignis | F | K |
| Evasio | G | L |

In telephono apparent crux directionum et duo botones. Solus ante computatrum, ambae series clavium operantur.

## Modi

- **Contra botum**, **duo lusores ad eandem tastaturam**, **botus contra botum**.
- **Per rete:** unus hospitat et codicem cubiculi accipit, alter cum eo intrat. Nexus directus inter navigatra est (WebRTC); si non succedit, certamen per relay servatoris TURNIR transit. Netcode est rollback: ludus tuus rete non exspectat.
- **Certamen cum umbra:** quisque taeniam inscribit, deinde unam partem contra taeniam alterius ludit. Non necesse est simul in rete esse.
- **Velum magnum:** ludus in proiectore currit, telephona sunt manubria.

## Repetitiones

Post quodvis certamen fasciculum `.tdr` deprome vel eum ut seriem codicum QR ostende. Iterum apertum, repetitio resimulatur et repudiatur si eventum quem adfirmat non dat. Ex repetitione potes:

- momenta praecipua sponte inventa videre;
- **imperium capere:** pausam facis et unam partem ex illa tabella ipse ludis, contra inputa inscripta alterius;
- totum certamen contra taeniam unius lusorum ludere;
- **umbram** (tabulam vel parvum rete) edocere quae stilum lusoris imitatur.

## Regulae optativae

Impedimentum (paucioribus vitis pro una parte), designatio regularum (victus circi mutationem eligit), quattuor mutationes (proiectilia celeria, evasio celeris, arena mutata, ignis celer) et commodum paris, a licitatione impedimenti adhibitum.

## Accessibilitas

- **Sonus:** adversarius et proiectilia in stereo audiuntur; altitudo soni positionem verticalem monstrat.
- **Caecus:** sine imagine, auditu tantum.
- **Praeco:** narratio vocalis certaminis (Romanice, Anglice, Hungarice), voce navigatri.
- **Tactile:** unus pulsus pro proiectili a sinistra, duo pro dextra, longiores cum prope est.

Nihil horum adhuc a lusoribus caecis vel surdocaecis temptatum est; est prima propositio.

## Boti

- **Script:** index regularum formae `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` linguam describit; pagina editorem habet.
- **WebAssembly:** quaevis lingua quae in WASM compilat. Pactum in [BOT-WASM.md](../BOT-WASM.md) est.

## Linea mandatorum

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

UDP non cryptatum est nec adversarium authenticat: in rete fida utere.
<!-- traducere: la=automat -->
