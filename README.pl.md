# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Turnieje e-sportowe, w których nic nie bierze się na słowo.**

TURNIR prowadzi turnieje w gry, w które już grasz: zapisy, drabinki, wyniki potwierdzane przez obie strony, tabele, rankingi i nakładki do transmisji. Z DUEL, własną grą jeden na jednego, każdy wynik jest przeliczany z powtórki, na dowolnym telefonie. Implementacja clean-room w Rust, bez kont, bez serwerów gry. Licencja: Apache-2.0.

![DUEL](site/img/duel.png)

## Co możesz sprawdzić sam

- Wynik meczu: powtórka jest symulowana ponownie
- Dziennik sędziowski: połączony łańcuchem skrótów i podpisany Ed25519
- Drabinka: odtworzona z zapisanych operacji
- Losowanie: zrobione z tajnych słów wszystkich uczestników
- Nieobecny gracz: zastąpiony duchem sprawdzanym klatka po klatce
- Typy widzów: złożone przed meczem, oceniane wynikiem Briera

## Szybki start

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ograniczenia

Nie był jeszcze użyty na turnieju z prawdziwymi ludźmi i telefonami. Serwer nie ma HTTPS i jest przeznaczony dla sieci lokalnej. Pełna dokumentacja, pomiary i znane ograniczenia znajdują się po rumuńsku w głównym README.

- [Strona prezentacji](https://turnir.chiuta.ro/)
- [Przewodnik organizatora](docs/pl/GHID.md)
- [Pełne README (rumuński)](README.md)

<!-- traducere: pl=automat -->
