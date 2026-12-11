# Ce poți verifica singur

TURNIR este făcut astfel încât să nu fie nevoie să crezi pe nimeni: nici organizatorul, nici serverul, nici acest document.

| Afirmație | Cum verifici | Ce nu acoperă |
|---|---|---|
| Scorul unui meci DUEL este cel jucat | `duel verify meci.tdr`, sau deschizi replay-ul în pagina jocului; arhiva are butonul **Reverifică tot turneul** | Nu dovedește cine a ținut maneta |
| Jurnalul de arbitraj nu a fost rescris | `turnir verify cupa.json`; telefoanele participanților compară singure amprenta | Un jurnal nesemnat poate fi refăcut cap-coadă de cine are fișierul |
| Jurnalul este al organizatorului | `turnir verify cupa.json --pubkey <cheia anunțată>` | Cheia trebuie anunțată pe altă cale decât fișierul |
| Tabloul decurge din ce s-a întâmplat | `turnir verify` reface turneul din operații și îl compară | Verificarea există doar în linia de comandă, nu și în arhivă |
| Tragerea la sorți nu a fost aranjată | `turnir verify` recalculează ordinea din cuvintele dezvăluite | Cine nu își dezvăluie cuvântul poate fi lăsat pe dinafară, la vedere |
| Fantoma absentului a jucat cinstit | Serverul compară fiecare cadru cu modelul păstrat în fișier | Fantoma este doar atât de bună cât replay-urile din care a învățat |
| Licitația de handicap a fost respectată | Replay-ul poartă regulile; serverul îl refuză pe cel jucat altfel | — |
| Un pronostic nu a fost schimbat după meci | Amprenta depusă înainte trebuie să corespundă dezvăluirii | Numele nu sunt conturi: primul venit îl ia |
| O ligă de boți este cea publicată | `duel league … --expect <amprentă>` | — |
| Un rezultat de turneu de buzunar este real | Pagina verifică semnăturile Ed25519 ale ambilor adversari | Cine își pierde datele browserului își pierde cheia |

## Ce nu a fost verificat de nimeni

- Un turneu cu oameni și telefoane reale.
- Releul de meci între două rețele diferite.
- Implementarea Ed25519 de către un auditor.
- Comanda `keygen` pe Windows (compilează, nu a fost rulată).
- Sunetul, crainicul și vibrațiile, cu jucători care au nevoie de ele.

Problemele deschise sunt în [ISSUES.md](ISSUES.md).
