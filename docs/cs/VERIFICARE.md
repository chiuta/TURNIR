# Co si můžeš ověřit sám

TURNIR je udělaný tak, aby nebylo nutné nikomu věřit: ani pořadateli, ani serveru, ani tomuto dokumentu.

| Tvrzení | Jak ověřit | Co nepokrývá |
|---|---|---|
| Skóre zápasu DUEL je to odehrané | `duel verify meci.tdr`, nebo otevřeš záznam na stránce hry; archiv má tlačítko **Znovu ověřit celý turnaj** | Nedokazuje, kdo držel ovladač |
| Deník rozhodčího nebyl přepsán | `turnir verify cupa.json`; telefony účastníků porovnávají otisk samy | Nepodepsaný deník může od začátku do konce znovu vytvořit každý, kdo má soubor |
| Deník patří pořadateli | `turnir verify cupa.json --pubkey <cheia anunțată>` | Klíč musí být oznámen jinou cestou než souborem |
| Pavouk vyplývá z toho, co se stalo | `turnir verify` znovu sestaví turnaj z operací a porovná ho | Ověření existuje jen v příkazové řádce, ne v archivu |
| Losování nebylo zmanipulováno | `turnir verify` přepočítá pořadí z odhalených slov | Kdo své slovo neodhalí, může být viditelně vynechán |
| Duch nepřítomného hrál poctivě | Server porovnává každý snímek s modelem uloženým v souboru | Duch je jen tak dobrý, jako záznamy, z nichž se učil |
| Handicapová aukce byla dodržena | Záznam nese pravidla; server odmítne ten, který byl odehrán jinak | — |
| Tip nebyl po zápase změněn | Otisk odevzdaný předem musí odpovídat odhalení | Jména nejsou účty: kdo přijde první, ten si je vezme |
| Liga botů je ta zveřejněná | `duel league … --expect <amprentă>` | — |
| Výsledek kapesního turnaje je skutečný | Stránka ověřuje podpisy Ed25519 obou soupeřů | Kdo přijde o data prohlížeče, přijde o svůj klíč |

## Co nikdo neověřil

- Turnaj s lidmi a skutečnými telefony.
- Relay zápasu mezi dvěma různými sítěmi.
- Implementaci Ed25519 auditorem.
- Příkaz `keygen` ve Windows (kompiluje se, nebyl spuštěn).
- Zvuk, hlasatele a vibrace s hráči, kteří je potřebují.

Otevřené problémy jsou v [ISSUES.md](../ISSUES.md).

<!-- traducere: cs=automat -->
