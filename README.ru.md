# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Киберспортивные турниры, где ничего не принимается на слово.**

TURNIR проводит турниры по играм, в которые ты уже играешь: регистрация, сетки, счёт, подтверждённый обеими сторонами, таблицы, рейтинги и оверлеи для трансляции. С DUEL, его собственной игрой один на один, каждый счёт пересчитывается по реплею, на любом телефоне. Clean-room реализация на Rust, без аккаунтов и без игровых серверов. Лицензия: Apache-2.0.

![DUEL](site/img/duel.png)

## Что ты можешь проверить сам

- Счёт матча: реплей симулируется заново
- Журнал арбитража: связан хеш-цепочкой и подписан Ed25519
- Сетка: восстанавливается из записанных операций
- Жеребьёвка: делается из секретных слов всех участников
- Отсутствующий игрок: за него играет призрак, проверяемый кадр за кадром
- Прогнозы зрителей: фиксируются до матча, оцениваются по шкале Brier

## Быстрый старт

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ограничения

Его ещё не использовали на турнире с живыми людьми и настоящими телефонами. У сервера нет HTTPS, он рассчитан на локальную сеть. Полная документация, измерения и известные ограничения есть на румынском в основном README.

- [Страница презентации](https://turnir.chiuta.ro/)
- [Руководство организатора](docs/ru/GHID.md)
- [Полный README (на румынском)](README.md)
<!-- traducere: ru=automat -->
