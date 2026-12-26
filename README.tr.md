# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Hiçbir şeyin söze dayanmadığı e-spor turnuvaları.**

TURNIR, zaten oynadığın oyunlar için turnuvalar düzenler: kayıtlar, tablolar, iki tarafça onaylanan skorlar, sıralamalar, reytingler ve yayın katmanları. Kendi birebir oyunu DUEL ile her skor, herhangi bir telefonda tekrardan yeniden hesaplanır. Rust ile clean-room gerçekleme, hesap yok, oyun sunucusu yok. Lisans: Apache-2.0.

![DUEL](site/img/duel.png)

## Kendin neleri doğrulayabilirsin

- Bir maç skoru: tekrar yeniden simüle edilir
- Hakem kayıt defteri: parmak izleriyle zincirlenmiş ve Ed25519 ile imzalanmış
- Tablo: kaydedilen işlemlerden yeniden kurulur
- Kura: tüm katılımcıların gizli kelimelerinden yapılır
- Gelmeyen oyuncu: kare kare denetlenen bir hayalet oynar
- Seyirci tahminleri: maçtan önce taahhüt edilir, Brier puanıyla değerlendirilir

## Hızlı başlangıç

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Sınırlar

Henüz gerçek insanlarla ve telefonlarla yapılan bir turnuvada kullanılmadı. Sunucuda HTTPS yok ve yerel ağ için tasarlandı. Tüm belgeler, ölçümler ve bilinen sınırlar ana README'de Rumence olarak yer alıyor.

- [Tanıtım sayfası](https://turnir.chiuta.ro/)
- [Organizatör kılavuzu](docs/tr/GHID.md)
- [Tam README (Rumence)](README.md)
<!-- traducere: tr=automat -->
