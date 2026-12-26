# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Кіберспортивні турніри, де нічого не беруть на віру.**

TURNIR проводить турніри для ігор, у які ти вже граєш: реєстрація, сітки, рахунки, підтверджені обома сторонами, турнірні таблиці, рейтинги та оверлеї для трансляції. З DUEL, його власною грою один на один, кожен рахунок перераховується з повтору на будь-якому телефоні. Clean-room-реалізація на Rust, без облікових записів, без ігрових серверів. Ліцензія: Apache-2.0.

![DUEL](site/img/duel.png)

## Що можна перевірити самостійно

- Рахунок матчу: повтор переграється
- Журнал арбітражу: пов’язаний хешами й підписаний Ed25519
- Сітка: відновлюється із записаних операцій
- Жеребкування: робиться із секретних слів усіх учасників
- Відсутній гравець: за нього грає привид, якого перевіряють кадр за кадром
- Прогнози глядачів: подаються до матчу, оцінюються за шкалою Brier

## Швидкий старт

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Обмеження

Його ще не використовували на турнірі з реальними людьми й телефонами. Сервер не має HTTPS і призначений для локальної мережі. Повна документація, вимірювання та відомі обмеження румунською мовою є в головному README.

- [Сторінка презентації](https://turnir.chiuta.ro/)
- [Посібник організатора](docs/uk/GHID.md)
- [Повний README (румунською)](README.md)

<!-- traducere: uk=automat -->
