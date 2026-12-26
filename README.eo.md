# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sportaj turniroj, kie nenio estas kredata sur vorto.**

TURNIR organizas turnirojn por la ludoj, kiujn vi jam ludas: aliĝojn, tabelojn, poentarojn konfirmitajn de ambaŭ flankoj, rangotabelojn, rangojn kaj elsendajn tavolojn. Kun DUEL, ĝia propra ludo unu kontraŭ unu, ĉiu poentaro rekalkuliĝas el la reludo, sur iu ajn telefono. Clean-room realigo en Rust, sen kontoj, sen ludaj serviloj. Licenco: Apache-2.0.

![DUEL](site/img/duel.png)

## Kion vi povas kontroli mem

- La poentaron de matĉo: la reludo estas resimulata
- La protokolon de la arbitro: ĉenitan per fingrospuroj kaj subskribitan per Ed25519
- La tabelon: rekonstruitan el la registritaj operacioj
- La lotumon: farita el la sekretaj vortoj de ĉiuj partoprenantoj
- Forestantan ludanton: ludatan de fantomo kontrolata kadro post kadro
- Prognozojn de spektantoj: engaĝitajn antaŭ la matĉo, poentitajn per la poentaro de Brier

## Rapida starto

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Limoj

Ĝi ankoraŭ ne estis uzata en turniro kun realaj homoj kaj telefonoj. La servilo ne havas HTTPS kaj estas destinita por loka reto. La plena dokumentaro, la mezuradoj kaj la konataj limoj troviĝas en la rumana en la ĉefa README.

- [Prezenta paĝo](https://turnir.chiuta.ro/)
- [Gvidilo de la organizanto](docs/eo/GHID.md)
- [Plena README (rumana)](README.md)

<!-- traducere: eo=automat -->
