# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Е-спорт турнири у којима се ништа не узима на реч.**

TURNIR води турнире за игре које већ играш: пријаве, шеме, резултате које потврђују обе стране, табеле, рејтинге и преносне прекривке. Са игром DUEL, његовом сопственом игром један на један, сваки резултат се поново израчунава из реплеја, на било ком телефону. Clean-room имплементација у Rust-у, без налога, без игрних сервера. Лиценца: Apache-2.0.

![DUEL](site/img/duel.png)

## Шта можеш сам да провериш

- Резултат меча: реплеј се поново симулира
- Судијски дневник: повезан хешевима и потписан Ed25519 потписом
- Шема: изграђена поново из забележених операција
- Жребање: направљено од тајних речи свих учесника
- Одсутан играч: игра га дух који се проверава кадар по кадар
- Прогнозе гледалаца: предате пре меча, оцењене Брајеровим резултатом

## Брзи почетак

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ограничења

Још није коришћен на турниру са стварним људима и телефонима. Сервер нема HTTPS и намењен је локалној мрежи. Комплетна документација, мерења и позната ограничења налазе се на румунском у главном README-у.

- [Презентациона страница](https://turnir.chiuta.ro/)
- [Водич за организатора](docs/sr/GHID.md)
- [Комплетан README (румунски)](README.md)

<!-- traducere: sr=automat -->
