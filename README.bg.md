# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Е-спорт турнири, в които нищо не се приема на доверие.**

TURNIR организира турнири за игрите, които вече играеш: записвания, схеми, резултати, потвърдени от двете страни, класирания, рейтинги и наслагвания за излъчване. С DUEL, собствената му игра 1 срещу 1, всеки резултат се преизчислява от повторението, на всеки телефон. Clean-room реализация на Rust, без акаунти, без игрови сървъри. Лиценз: Apache-2.0.

![DUEL](site/img/duel.png)

## Какво можеш да провериш сам

- Резултата от мач: повторението се симулира отново
- Дневника на съдията: свързан във верига чрез отпечатъци и подписан с Ed25519
- Схемата: изградена отново от записаните операции
- Жребия: изтеглен от тайните думи на всички участници
- Отсъстващ играч: играе се от призрак, проверяван кадър по кадър
- Прогнозите на зрителите: ангажирани преди мача, оценени с оценката на Brier

## Бърз старт

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ограничения

Още не е използван на турнир с истински хора и телефони. Сървърът няма HTTPS и е предвиден за локална мрежа. Пълната документация, измерванията и известните ограничения са на румънски в основния README.

- [Страница за представяне](https://turnir.chiuta.ro/)
- [Ръководство на организатора](docs/bg/GHID.md)
- [Пълен README (румънски)](README.md)
<!-- traducere: bg=automat -->
