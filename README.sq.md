# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Turne e-sporti ku asgjë nuk merret për të mirëqenë.**

TURNIR organizon turne për lojërat që i luan tashmë: regjistrime, tabela, rezultate të konfirmuara nga të dyja palët, renditje, rejtingje dhe elemente transmetimi. Me DUEL, lojën e vet një-me-një, çdo rezultat rillogaritet nga riprodhimi, në çdo telefon. Implementim clean-room në Rust, pa llogari, pa server loje. Licenca: Apache-2.0.

![DUEL](site/img/duel.png)

## Çfarë mund të kontrollosh vetë

- Rezultati i një ndeshjeje: riprodhimi risimulohet
- Regjistri i gjyqtarit: i lidhur me hash dhe i nënshkruar me Ed25519
- Tabela: rindërtohet nga veprimet e regjistruara
- Shorti: bëhet nga fjalët e fshehta të të gjithë pjesëmarrësve
- Një lojtar që mungon: luhet nga një hije e kontrolluar kuadër pas kuadri
- Parashikimet e shikuesve: angazhohen para ndeshjes, vlerësohen me pikët Brier

## Nisja e shpejtë

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Kufijtë

Nuk është përdorur ende në një turne me njerëz dhe telefona realë. Serveri nuk ka HTTPS dhe është menduar për rrjet lokal. Dokumentacioni i plotë, matjet dhe kufijtë e njohur janë në rumanisht, në README-n kryesore.

- [Faqja e prezantimit](https://turnir.chiuta.ro/)
- [Udhëzuesi i organizatorit](docs/sq/GHID.md)
- [README i plotë (rumanisht)](README.md)
<!-- traducere: sq=automat -->
