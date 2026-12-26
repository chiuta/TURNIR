# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Էսպորտի մրցաշարեր, որտեղ ոչինչ չի ընդունվում խոսքի վրա։**

TURNIR-ը մրցաշարեր է կազմակերպում այն խաղերի համար, որոնք դու արդեն խաղում ես. գրանցումներ, մրցաշարային ցանցեր, երկու կողմի հաստատած միավորներ, աղյուսակներ, վարկանիշներ և հեռարձակման վերադիրներ։ DUEL-ի՝ իր սեփական մեկ-մեկի խաղի հետ, յուրաքանչյուր միավոր վերահաշվարկվում է ռեպլեյից, ցանկացած հեռախոսում։ Clean-room իրականացում Rust-ով, առանց հաշիվների, առանց խաղային սերվերների։ Լիցենզիա՝ Apache-2.0։

![DUEL](site/img/duel.png)

## Ինչ կարող ես ինքդ ստուգել

- Խաղի միավորը. ռեպլեյը վերամոդելավորվում է
- Դատավորի մատյանը. շղթայված մատնահետքերով և ստորագրված Ed25519-ով
- Մրցաշարային ցանցը. վերականգնվում է գրանցված գործողություններից
- Վիճակահանությունը. կատարվում է բոլոր մասնակիցների գաղտնի բառերից
- Բացակա խաղացողը. նրա փոխարեն խաղում է ուրվական, որը ստուգվում է կադր առ կադր
- Հանդիսատեսի կանխատեսումները. ներկայացվում են խաղից առաջ, գնահատվում են Brier միավորով

## Արագ մեկնարկ

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Սահմանափակումներ

Այն դեռ չի օգտագործվել իրական մարդկանցով և հեռախոսներով մրցաշարում։ Սերվերը HTTPS չունի և նախատեսված է տեղական ցանցի համար։ Ամբողջական փաստաթղթերը, չափումները և հայտնի սահմանափակումները ռումիներեն են՝ հիմնական README-ում։

- [Ներկայացման էջ](https://turnir.chiuta.ro/)
- [Կազմակերպչի ուղեցույց](docs/hy/GHID.md)
- [Ամբողջական README (ռումիներեն)](README.md)
<!-- traducere: hy=automat -->
