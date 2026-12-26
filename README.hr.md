# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sport turniri na kojima se ništa ne uzima na riječ.**

TURNIR organizira turnire za igre koje već igraš: prijave, tablice, rezultate koje potvrđuju obje strane, poredak, ratinge i prekrivke za prijenos. S DUEL-om, vlastitom igrom jedan na jedan, svaki se rezultat preračunava iz snimke, na bilo kojem telefonu. Clean-room implementacija u Rustu, bez računa, bez poslužitelja igre. Licenca: Apache-2.0.

![DUEL](site/img/duel.png)

## Što možeš provjeriti sam/a

- Rezultat meča: snimka se ponovno simulira
- Sudački dnevnik: povezan otiscima i potpisan Ed25519
- Turnirska tablica: izgrađena ponovno iz zabilježenih operacija
- Ždrijeb: izvučen iz tajnih riječi svih sudionika
- Odsutni igrač: igra ga duh provjeren okvir po okvir
- Prognoze gledatelja: obvezane prije meča, bodovane Brierovim rezultatom

## Brzi početak

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Ograničenja

Još nije korišten na turniru sa stvarnim ljudima i telefonima. Poslužitelj nema HTTPS i namijenjen je lokalnoj mreži. Cjelovita dokumentacija, mjerenja i poznata ograničenja nalaze se na rumunjskom u glavnom README-u.

- [Stranica predstavljanja](https://turnir.chiuta.ro/)
- [Vodič za organizatore](docs/hr/GHID.md)
- [Cjeloviti README (rumunjski)](README.md)
<!-- traducere: hr=automat -->
