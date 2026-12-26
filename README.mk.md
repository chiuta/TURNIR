# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Е-спортски турнири во кои ништо не се прима на збор.**

TURNIR организира турнири за игрите што веќе ги играш: пријавувања, шеми, резултати потврдени од двете страни, табели, рејтинзи и графики за пренос. Со DUEL, својата игра еден на еден, секој резултат се пресметува повторно од повторувањето, на кој било телефон. Clean-room имплементација во Rust, без сметки, без игровни сервери. Лиценца: Apache-2.0.

![DUEL](site/img/duel.png)

## Што можеш сам да провериш

- Резултатот на натпревар: повторувањето се симулира повторно
- Судискиот дневник: поврзан во синџир со отпечатоци и потпишан со Ed25519
- Шемата: изградена повторно од снимените операции
- Ждребањето: направено од тајните зборови на сите учесници
- Отсутен играч: го игра дух проверуван кадар по кадар
- Прогнозите на гледачите: поднесени пред натпреварот, оценети со Brier-резултатот

## Брз почеток

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ограничувања

Сè уште не е употребен на турнир со вистински луѓе и телефони. Серверот нема HTTPS и е наменет за локална мрежа. Целосната документација, мерењата и познатите ограничувања се на романски во главниот README.

- [Страница за претставување](https://turnir.chiuta.ro/)
- [Водич за организатори](docs/mk/GHID.md)
- [Целосен README (романски)](README.md)

<!-- traducere: mk=automat -->
