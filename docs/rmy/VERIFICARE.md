# So šaj verifikis korkoro

TURNIR si kerdo aise kaj te na ovel nužno te pačas ni kones: ni o organizatoro, ni o server, ni kava dokumento.

| Tvrdipen | Sar verifikis | So na pokrinel |
|---|---|---|
| O skor jekhe mečesko DUEL si okova so sas khelo | `duel verify meci.tdr`, vaj putares o replay ki pagina le khelibnaski; i arhiva si la o buton **Pale verifikisar sa o turnir** | Ni dokazil kon dikhlja i manete |
| O žurnalo le arbitrosko na sas pale irindo | `turnir verify cupa.json`; e telefonura le participantongere keren korkoro o paralelo le otiskosa | Jek žurnalo bi podpisi šaj ovel pale kerdo katar o ješ dži o agor katar kon si lesko fišijo |
| O žurnalo si le organizatoroskoro | `turnir verify cupa.json --pubkey <cheia anunțată>` | O ključo si nužno te ovel anunciimo pe aver droma, na ando fišijo |
| O tablou avel katar so sas | `turnir verify` kerel pale o turnir katar e operaciji the paralelil les | I verifikacija si korkoro ki linija le komandengiri, na ando arhiva |
| O čhivipen pe bakhtalo na sas aranžime | `turnir verify` pale kalkulil o rando katar e sikade lava | Kon na sikavel lesko lav šaj ovel mukhlo avri, ando jakha le sarengere |
| O fantomo le nanesko khelda čačes | O server paralelil sako kadro le modelosa rakhlo ando fišijo | O fantomo si ajci lačho sar e replayi katar save sikljilja |
| I licitacija le handikaposki sas respektime | O replay del e regule; o server odbijil okova khelo aver | — |
| Jek pronostiko na sas paruvdo palo meči | O otisko čhivdo anglal si nužno te kerel pe le sikavipnaske | O nava nane konti: o angluno so avel lel les |
| Jek liga botongiri si okova so sas publikime | `duel league … --expect <amprentă>` | — |
| Jek rezultato katar o turnir vaš o xarno si čačo | I pagina verifikil e podpiski Ed25519 le duj protivnikongere | Kon xasarel e daturi le browserosko, xasarel o ključo |

## So ni jek na verifikisardas

- Jek turnir le manušenca the le čačutne telefonurenca.
- O relej le mečesko maškar duj diferenti rrjeti.
- I implementacija Ed25519 katar jek auditori.
- I komanda `keygen` pe Windows (kompilil, ni sas pherdi).
- O zuvlo, o anunciatori the e vibraciji, le khelutnenca save si len nužno.

E phare probleme putarde si ando [ISSUES.md](../ISSUES.md).
<!-- traducere: rmy=automat -->
