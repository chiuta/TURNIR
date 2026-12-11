# Çfarë mund të kontrollosh vetë

TURNIR është bërë në mënyrë që të mos duhet t'i besosh askujt: as organizatorit, as serverit, as këtij dokumenti.

| Pohimi | Si e kontrollon | Çfarë nuk mbulon |
|---|---|---|
| Rezultati i një ndeshjeje DUEL është ai që u luajt | `duel verify meci.tdr`, ose e hap riprodhimin në faqen e lojës; arkivi ka butonin **Rikontrollo gjithë turneun** | Nuk provon kush e mbajti komandën |
| Regjistri i gjyqësimit nuk është rishkruar | `turnir verify cupa.json`; telefonat e pjesëmarrësve e krahasojnë vetë shenjën e gishtit | Një regjistër i panënshkruar mund të rindërtohet nga fillimi në fund nga kushdo që e ka skedarin |
| Regjistri është i organizatorit | `turnir verify cupa.json --pubkey <cheia anunțată>` | Çelësi duhet shpallur me një rrugë tjetër nga skedari |
| Tabela rrjedh nga ajo që ndodhi | `turnir verify` e rindërton turneun nga veprimet dhe e krahason | Kontrolli ekziston vetëm në vijën e komandës, jo në arkiv |
| Shorti nuk është rregulluar | `turnir verify` e rillogarit radhën nga fjalët e zbuluara | Kush nuk e zbulon fjalën mund të lihet jashtë, haptazi |
| Hija e të munguarit ka luajtur ndershmërisht | Serveri e krahason çdo kuadër me modelin e ruajtur në skedar | Hija është vetëm aq e mirë sa riprodhimet nga të cilat ka nxënë |
| Ankandi i handikapit u respektua | Riprodhimi mban rregullat; serveri refuzon atë të luajtur ndryshe | — |
| Një parashikim nuk u ndryshua pas ndeshjes | Shenja e gishtit e dorëzuar më parë duhet të përputhet me zbulimin | Emrat nuk janë llogari: kush vjen i pari e merr |
| Një ligë botesh është ajo e publikuar | `duel league … --expect <amprentă>` | — |
| Një rezultat turneu xhepi është i vërtetë | Faqja kontrollon nënshkrimet Ed25519 të të dy kundërshtarëve | Kush humb të dhënat e shfletuesit humb çelësin |

## Çfarë nuk ka kontrolluar askush

- Një turne me njerëz dhe telefona realë.
- Releja e ndeshjes mes dy rrjeteve të ndryshme.
- Implementimi i Ed25519 nga një auditor.
- Komanda `keygen` në Windows (kompilohet, nuk është ekzekutuar).
- Zëri, komentatori dhe dridhjet, me lojtarë që kanë nevojë për to.

Problemet e hapura janë në [../ISSUES.md](../ISSUES.md).
<!-- traducere: sq=automat -->
