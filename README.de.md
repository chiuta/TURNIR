# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-Sport-Turniere, bei denen nichts auf Treu und Glauben gilt.**

TURNIR organisiert Turniere für die Spiele, die du schon spielst: Anmeldungen, Turnierbäume, von beiden Seiten bestätigte Ergebnisse, Tabellen, Wertungszahlen und Einblendungen für die Übertragung. Mit DUEL, dem eigenen Eins-gegen-eins-Spiel, wird jedes Ergebnis aus dem Replay neu berechnet, auf jedem Telefon. Clean-Room-Implementierung in Rust, ohne Konten und ohne Spielserver. Lizenz: Apache-2.0.

![DUEL](site/img/duel.png)

## Was du selbst prüfen kannst

- Das Ergebnis eines Matches: Das Replay wird erneut simuliert
- Das Schiedsrichterprotokoll: per Hash verkettet und mit Ed25519 signiert
- Der Turnierbaum: aus den aufgezeichneten Operationen neu aufgebaut
- Die Auslosung: aus den geheimen Wörtern aller Teilnehmer
- Ein abwesender Spieler: gespielt von einem Geist, Frame für Frame geprüft
- Zuschauertipps: vor dem Match festgelegt, mit dem Brier-Score bewertet

## Schnellstart

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Grenzen

Es wurde noch bei keinem Turnier mit echten Menschen und Telefonen eingesetzt. Der Server hat kein HTTPS und ist für ein lokales Netz gedacht. Die vollständige Dokumentation, die Messungen und die bekannten Grenzen stehen auf Rumänisch im Haupt-README.

- [Vorstellungsseite](https://turnir.chiuta.ro/)
- [Leitfaden für Veranstalter](docs/de/GHID.md)
- [Vollständiges README (Rumänisch)](README.md)

<!-- traducere: de=automat -->
