# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**E-sports turniri kaj ništo na lelpe pe lafi.**

TURNIR organizil turniri vaš e khelibe save khelesa sago ađes: inpisaripen, tablou, skori konfirmime katar e duj riga, klasamento, ratingi the overlayi vaš i transmisija. Le DUEL, lesko korkoro khelibe jek pe jek, sako skor pale kalkulil pe katar o replay, pe sako telefon. Clean-room implementacija ande Rust, bi konti, bi servera le khelibnaske. Licenca: Apache-2.0.

![DUEL](site/img/duel.png)

## So šaj verifikis korkoro

- O skor jekhe mečesko: o replay pale simulil pe
- O žurnalo le arbitrosko: phandlo e otiskenca the podpišime Ed25519
- O tablou: kerdo pale katar e zapišime operaciji
- O čhivipen pe bakhtalo: kerdo katar e garude lava le sare participantongere
- Jek khelutno kaj nane: khelel pale leste jek fantomo verifikime kadro pe kadro
- E pronostiki le spektatorongere: angažime anglal o meči, skorime le skoroha Brier

## Sigo startipen

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Limitura

Ješ ni sas xasnisardo ando jek turnir le čačutne manušenca the telefonurenca. O server nane HTTPS the si gindime vaš jek lokalno rrjeta. I kompleto dokumentacija, e mekhetimata the e limitura save džanas si ande rumunikani čhib ando baro README.

- [Pagina le prezentacijaki](https://turnir.chiuta.ro/)
- [O ghido le organizatoroskoro](docs/rmy/GHID.md)
- [Kompleto README (rumunikano)](README.md)
<!-- traducere: rmy=automat -->
