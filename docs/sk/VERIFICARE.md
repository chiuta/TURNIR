# Čo si môžeš overiť sám

TURNIR je urobený tak, aby si nemusel veriť nikomu: ani organizátorovi, ani serveru, ani tomuto dokumentu.

| Tvrdenie | Ako to overíš | Čo nepokrýva |
|---|---|---|
| Skóre zápasu DUEL je to odohrané | `duel verify meci.tdr`, alebo otvoríš záznam na stránke hry; archív má tlačidlo **Znova overiť celý turnaj** | Nedokazuje, kto držal ovládač |
| Rozhodcovský denník nebol prepísaný | `turnir verify cupa.json`; telefóny účastníkov porovnávajú odtlačok samy | Nepodpísaný denník môže od začiatku do konca obnoviť ten, kto má súbor |
| Denník patrí organizátorovi | `turnir verify cupa.json --pubkey <cheia anunțată>` | Kľúč musí byť oznámený inou cestou než súborom |
| Pavúk vyplýva z toho, čo sa stalo | `turnir verify` obnoví turnaj z operácií a porovná ho | Overenie existuje len v príkazovom riadku, nie aj v archíve |
| Žreb nebol zmanipulovaný | `turnir verify` prepočíta poradie z odhalených slov | Toho, kto svoje slovo neodhalí, možno viditeľne vynechať |
| Duch chýbajúceho hral férovo | Server porovnáva každý snímok s modelom uloženým v súbore | Duch je len taký dobrý ako záznamy, z ktorých sa učil |
| Hendikepová aukcia bola dodržaná | Záznam nesie pravidlá; server odmietne ten, ktorý bol odohraný inak | — |
| Tip sa po zápase nezmenil | Odtlačok odovzdaný predtým musí zodpovedať odhaleniu | Mená nie sú účty: kto príde prvý, ten si ho vezme |
| Liga botov je tá zverejnená | `duel league … --expect <amprentă>` | — |
| Výsledok vreckového turnaja je skutočný | Stránka overuje podpisy Ed25519 oboch súperov | Kto stratí dáta prehliadača, stratí svoj kľúč |

## Čo zatiaľ nikto neoveril

- Turnaj s ľuďmi a skutočnými telefónmi.
- Relé zápasu medzi dvoma rôznymi sieťami.
- Implementáciu Ed25519 audítorom.
- Príkaz `keygen` na Windowse (kompiluje sa, nebol spustený).
- Zvuk, hlásateľa a vibrácie s hráčmi, ktorí ich potrebujú.

Otvorené problémy sú v [ISSUES.md](../ISSUES.md).
<!-- traducere: sk=automat -->
