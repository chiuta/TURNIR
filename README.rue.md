# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sports турніры, де ніч ся не бере на слово.**

TURNIR орґанізує турніры про гры, котры уж граш: записы, таблиці, результаты потверджены обома сторонами, таблиці місць, рейтінґы і оверлеї про трансляцію. З DUEL, своёв властнов гров єден на єдного, кажный результат ся наново рахує з replay-у, на хоцькім телефоні. Clean-room реалізація в Rust, без конт, без ігровых серверів. Ліцензія: Apache-2.0.

![DUEL](site/img/duel.png)

## Што можеш перевірити сам

- Результат матчу: replay ся наново симулує
- Арбітражный журнал: звязаный отисками і підписаный Ed25519
- Таблиця турніру: збудована наново зо записаных операцій
- Жеребкованя: зроблене з таємных слів вшыткых участників
- Гравець, котрого нет: за него грає привид, перевіряный кадр по кадрі
- Прогнозы глядачів: зобов’язаны перед матчом, оцінены оцінков Brier

## Швидкый старт

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Обмеженя

Іщі не быв хоснованый на турнірі зо справжніма людьми і телефонами. Сервер не має HTTPS і є думаный про локалну мережу. Повна документація, мераня і знамы обмеженя суть по румунськы в головнім README.

- [Сторінка презентації](https://turnir.chiuta.ro/)
- [Порадник организатора](docs/rue/GHID.md)
- [Повный README (румунськый)](README.md)
<!-- traducere: rue=automat -->
