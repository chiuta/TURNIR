# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sport tornák, ahol semmit sem kell szóra elhinni.**

A TURNIR tornákat szervez azokhoz a játékokhoz, amelyekkel már játszol: nevezés, ágrajz, mindkét fél által megerősített eredmények, tabellák, értékszámok és közvetítési grafikák. Saját, egy az egy elleni játékával, a DUEL-lel minden eredményt a visszajátszásból számol újra, bármelyik telefonon. Rust nyelvű clean-room megvalósítás, fiókok és játékszerverek nélkül. Licenc: Apache-2.0.

![DUEL](site/img/duel.png)

## Amit magad is ellenőrizhetsz

- Egy mérkőzés eredménye: a visszajátszást a program újraszimulálja
- A bírói napló: lenyomatokkal láncolt és Ed25519-cel aláírt
- Az ágrajz: a rögzített műveletekből újraépítve
- A sorsolás: az összes résztvevő titkos szavából
- Hiányzó játékos: szellem játssza, képkockánként ellenőrizve
- Nézői tippek: a mérkőzés előtt rögzítve, Brier-pontszámmal értékelve

## Gyors kezdés

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Korlátok

Még nem használták valódi emberekkel és telefonokkal rendezett tornán. A szerverben nincs HTTPS, helyi hálózatra készült. A teljes dokumentáció, a mérések és az ismert korlátok románul olvashatók a fő README-ben.

- [Bemutató oldal](https://turnir.chiuta.ro/)
- [Szervezői útmutató](docs/hu/GHID.md)
- [Teljes README (román)](README.md)

<!-- traducere: hu=automat -->
