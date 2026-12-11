# Recenzie TURNIR 0.10.3 și ce am adăugat în 0.11.0

Recenzia pornește din ce face TURNIR acum, nu dintr-o comparație punct cu punct cu alte produse. Platformele de turnee obișnuite (de felul Challonge, start.gg, Battlefy) rezolvă bine tabloul, înscrierea și afișarea; ce nu fac este să poată dovedi, după eveniment, că rezultatele sunt cele jucate. TURNIR face asta pentru DUEL și, în rest, pentru orice joc, prin jurnalul semnat și prin reluarea operațiilor. Comparația este din cunoștințe generale, nu dintr-o căutare nouă pe site-urile lor.

## Ce lipsea

1. **Nu existau retrageri.** Un jucător care pleacă la jumătatea turneului lăsa meciuri blocate, pe care arbitrul le rezolva unul câte unul. Este cea mai frecventă situație reală.
2. **Nimic nu căuta abandonul sau meciurile aranjate.** Replay-urile sunt păstrate și verificate, dar nimeni nu se uita în ele după comportament.
3. **Ratingul trăia într-un singur turneu.** `rating --save` salva un registru, dar nu exista un sezon verificat de la un capăt la altul.
4. **Nu se putea vedea ce s-a schimbat între două copii ale turneului.** Util când două persoane țin aceeași stare sau când un fișier trebuie verificat față de copia veche.
5. **Pregătirea evenimentului era pe încredere.** Serverul afișa „<adresa-acestui-calculator>” în loc de adresa reală și nu spunea dacă portul, ceasul sau cheia sunt în ordine.

## Ce s-a adăugat (de la simplu la complex)

| Idee | Comandă | Ce face |
| --- | --- | --- |
| Verificare înainte de eveniment | `turnir doctor` | port liber, adresa din rețeaua locală, ceas, scriere pe disc, cheie de semnare |
| Adresa reală la pornire | `turnir serve` | afișează IP-ul calculatorului în linkurile pentru jucători |
| Diferențe între două stări | `turnir diff a b` | continuare sau despărțire a istoriei, participanți și meciuri diferite |
| Sezon verificat | `turnir season` | fiecare turneu verificat prin reluare, rating Glicko-2 care trece mai departe |
| Indicii de abandon / meci aranjat | `turnir audit` | din replay-uri: stat pe loc, nicio tragere, apăsare ținută, intrări identice |
| Retragere și descalificare | `turnir withdraw`, butonul **Retrage** | meciurile rămase se pierd la masa verde, în motor și în jurnal, verificabil la reluare |

## Ce nu s-a încercat

- **Pragurile din `audit`** (85% pe loc, 70% intrări identice, 3 secunde) sunt alese de mine și verificate doar pe replay-uri sintetice; pe meciuri reale pot da alarme false sau pot rata ceva. De aceea sunt indicii, nu verdicte.
- **Retragerea în sistemul elvețian:** dacă ambii adversari ai unui meci sunt retrași, scorul îl pune arbitrul; nu am încercat un turneu elvețian întreg cu mai multe retrageri.
- **Sezonul numără o retragere ca pe înfrângeri** și tratează jucătorii cu același nume în turnee diferite ca aceeași persoană.
- **Ghidul** este actualizat doar în română; traducerile lui în celelalte limbi urmează.
