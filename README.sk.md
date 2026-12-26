# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-športové turnaje, v ktorých sa nič neberie na slovo.**

TURNIR organizuje turnaje pre hry, ktoré už hráš: prihlasovanie, pavúky, skóre potvrdené oboma stranami, poradie, ratingy a prekrytia pre vysielanie. S DUEL, vlastnou hrou jeden na jedného, sa každé skóre prepočíta zo záznamu, na ľubovoľnom telefóne. Clean-room implementácia v Ruste, bez účtov, bez herných serverov. Licencia: Apache-2.0.

![DUEL](site/img/duel.png)

## Čo si môžeš overiť sám

- Skóre zápasu: záznam sa znova simuluje
- Rozhodcovský denník: zreťazený odtlačkami a podpísaný Ed25519
- Pavúk: obnovený zo zaznamenaných operácií
- Žreb: urobený z tajných slov všetkých účastníkov
- Chýbajúci hráč: za neho hrá duch overovaný snímok po snímku
- Tipy divákov: odovzdané pred zápasom, hodnotené Brierovým skóre

## Rýchly štart

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Obmedzenia

Zatiaľ sa nepoužil na turnaji so skutočnými ľuďmi a telefónmi. Server nemá HTTPS a je určený pre lokálnu sieť. Úplná dokumentácia, merania a známe obmedzenia sú v rumunčine v hlavnom README.

- [Prezentačná stránka](https://turnir.chiuta.ro/)
- [Príručka organizátora](docs/sk/GHID.md)
- [Úplné README (rumunsky)](README.md)
<!-- traducere: sk=automat -->
