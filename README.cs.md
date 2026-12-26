# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sportové turnaje, kde se nic nebere na slovo.**

TURNIR pořádá turnaje pro hry, které už hraješ: přihlášky, pavouky, skóre potvrzená oběma stranami, pořadí, ratingy a přenosové překryvy. S DUEL, jeho vlastní hrou jeden na jednoho, se každé skóre přepočítá ze záznamu, na jakémkoli telefonu. Clean-room implementace v Rustu, bez účtů, bez herních serverů. Licence: Apache-2.0.

![DUEL](site/img/duel.png)

## Co si můžeš ověřit sám

- Skóre zápasu: záznam se znovu odsimuluje
- Deník rozhodčího: řetězený otisky a podepsaný Ed25519
- Pavouk: znovu sestavený ze zaznamenaných operací
- Losování: provedené z tajných slov všech účastníků
- Nepřítomný hráč: za něj hraje duch kontrolovaný snímek po snímku
- Tipy diváků: odevzdané před zápasem, hodnocené Brierovým skóre

## Rychlý start

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Meze

Zatím nebyl použit na turnaji se skutečnými lidmi a telefony. Server nemá HTTPS a je určen pro místní síť. Úplná dokumentace, měření a známé meze jsou v rumunštině v hlavním README.

- [Prezentační stránka](https://turnir.chiuta.ro/)
- [Příručka pořadatele](docs/cs/GHID.md)
- [Úplné README (rumunsky)](README.md)

<!-- traducere: cs=automat -->
