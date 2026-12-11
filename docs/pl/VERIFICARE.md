# Co możesz sprawdzić sam

TURNIR jest zrobiony tak, żeby nie trzeba było nikomu wierzyć: ani organizatorowi, ani serwerowi, ani temu dokumentowi.

| Twierdzenie | Jak sprawdzasz | Czego nie obejmuje |
|---|---|---|
| Wynik meczu DUEL jest tym, który rozegrano | `duel verify meci.tdr`, albo otwierasz powtórkę na stronie gry; archiwum ma przycisk **Zweryfikuj ponownie cały turniej** | Nie dowodzi, kto trzymał pada |
| Dziennik sędziowski nie został przepisany | `turnir verify cupa.json`; telefony uczestników same porównują odcisk | Niepodpisany dziennik może od zera odtworzyć każdy, kto ma plik |
| Dziennik pochodzi od organizatora | `turnir verify cupa.json --pubkey <cheia anunțată>` | Klucz musi być ogłoszony inną drogą niż plik |
| Drabinka wynika z tego, co się wydarzyło | `turnir verify` odtwarza turniej z operacji i porównuje go | Weryfikacja istnieje tylko w wierszu poleceń, nie w archiwum |
| Losowanie nie zostało ustawione | `turnir verify` przelicza kolejność z ujawnionych słów | Kto nie ujawni swojego słowa, może zostać pominięty, jawnie |
| Duch nieobecnego zagrał uczciwie | Serwer porównuje każdą klatkę z modelem zapisanym w pliku | Duch jest tak dobry, jak powtórki, z których się uczył |
| Licytacja handicapu została dotrzymana | Powtórka niesie zasady; serwer odrzuca tę, która była grana inaczej | — |
| Typ nie został zmieniony po meczu | Odcisk złożony wcześniej musi odpowiadać ujawnieniu | Imiona nie są kontami: kto pierwszy, ten bierze |
| Liga botów jest tą opublikowaną | `duel league … --expect <amprentă>` | — |
| Wynik turnieju kieszonkowego jest prawdziwy | Strona sprawdza podpisy Ed25519 obu przeciwników | Kto straci dane przeglądarki, traci swój klucz |

## Czego nikt nie sprawdził

- Turnieju z prawdziwymi ludźmi i telefonami.
- Przekaźnika meczu między dwiema różnymi sieciami.
- Implementacji Ed25519 przez audytora.
- Polecenia `keygen` w Windows (kompiluje się, nie zostało uruchomione).
- Dźwięku, komentatora i wibracji, z graczami, którzy ich potrzebują.

Otwarte problemy są w [ISSUES.md](../ISSUES.md).

<!-- traducere: pl=automat -->
