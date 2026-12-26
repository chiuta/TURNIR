# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Hiç bir şeyge közü qapalı inanılmağan e-sport turnirleri.**

TURNIR sen allaqaçan oynağan oyunlar içün turnirler teşkil ete: yazılmalar, cedveller, eki taraf tasdiqlağan hesaplar, yer cedveli, reytingler ve yayın overleyleri. Öz birer-birer oyunı DUEL ile er hesap replaydan, er telefonda yañıdan esaplana. Rust'ta clean-room tatbıq, hesaplarsız, oyun serverlerisiz. Lisenziya: Apache-2.0.

![DUEL](site/img/duel.png)

## Özüñ tekşere bilgenleriñ

- Oyun hesabı: replay yañıdan simulâ etile
- Hakem jurnalı: hash zincirli ve Ed25519 ile imzalanğan
- Cedvel: yazılğan amellerden yañıdan qurula
- Jereb: bütün qatnaşıcılarnıñ gizli sözlerinden yapıla
- Yoq olğan oyuncı: kadr-kadr tekşerilgen hayalet ile oynala
- Temaşacı tahminleri: oyundan evel taahhüt etile, Brier balı ile sayıla

## Tez başlanğıç

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Çekler

Daha aqiqiy insanlar ve telefonlar ile turnirde qullanılmadı. Serverde HTTPS yoq ve yerli tarmaq içün mülâhaza etilgen. Tam vesiqa, ölçüvler ve belli çekler Romen tilindeki esas README'de.

- [Taqdimat sayfası](https://turnir.chiuta.ro/)
- [Teşkilâtçı rehberi](docs/crh/GHID.md)
- [Tam README (Romen tilinde)](README.md)

<!-- traducere: crh=automat -->
