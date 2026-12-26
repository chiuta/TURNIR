# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Certamina e-sports in quibus nihil fide sola creditur.**

TURNIR certamina ordinat pro ludis quos iam ludis: inscriptiones, tabulas, puncta ab ambabus partibus confirmata, ordines, aestimationes et superimpositiones emissionis. Cum DUEL, suo ludo proprio unius contra unum, omne punctum ex repetitione recomputatur, in quovis telephono. Implementatio clean-room in Rust, sine rationibus, sine servatoribus ludi. Licentia: Apache-2.0.

![DUEL](site/img/duel.png)

## Quid ipse probare possis

- Punctum certaminis: repetitio resimulatur
- Commentarius arbitri: vestigiis catenatus et Ed25519 signatus
- Tabula: ex operationibus inscriptis refecta
- Sortitio: ex verbis arcanis omnium participantium facta
- Lusor absens: ab umbra tabellatim probata ludus
- Coniecturae spectatorum: ante certamen obligatae, pondere Brier aestimatae

## Initium celere

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Limites

Nondum in certamine cum hominibus et telephonis veris adhibitum est. Servator HTTPS non habet et pro rete locali destinatus est. Documenta plena, mensurae et limites noti Romanice in README principali sunt.

- [Pagina praesentationis](https://turnir.chiuta.ro/)
- [Ductus ordinatoris](docs/la/GHID.md)
- [README plenum (Romanice)](README.md)
<!-- traducere: la=automat -->
