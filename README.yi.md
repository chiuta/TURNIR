# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**עס־פּאָרטס־טורנירן וווּ מען נעמט גאָרנישט אויפֿן וואָרט.**

TURNIR פֿירט טורנירן פֿאַר די שפּילן וואָס דו שפּילסט שוין: אײַנשרײַבונגען, בראַקעטן, סקאָרס באַשטעטיקט פֿון ביידע זײַטן, טאַבעלעס, רייטינגען און אָוווערלייען פֿאַר אײַנזענדונג. מיט DUEL, זײַן אײגן שפּיל איינער קעגן איינעם, ווערט יעדער סקאָר נאָכאַמאָל אויסגערעכנט פֿון דעם ריפּלײ, אויף יעדן טעלעפֿאָן. Clean-room אימפּלעמענטאַציע אין Rust, אָן קאָנטעס, אָן שפּיל־סערווערס. ליצענץ: Apache-2.0.

![DUEL](site/img/duel.png)

## וואָס דו קענסט אַליין פּרוּווון

- דער סקאָר פֿון אַ מאַטש: דער ריפּלײ ווערט נאָכאַמאָל סימולירט
- דער שיעדסריכטער־זשורנאַל: פֿאַרבונדן דורך העש־קעטן און אונטערגעשריבן מיט Ed25519
- דער בראַקעט: איבערגעבויט פֿון די רעקאָרדירטע אָפּעראַציעס
- די לאָזונג: געמאַכט פֿון די געהיימע ווערטער פֿון אַלע באַטייליקטע
- אַן אָפּוועזנדיקער שפּילער: געשפּילט פֿון אַ גײַסט, קאָנטראָלירט פֿרײַם נאָך פֿרײַם
- פּראָגנאָזן פֿון צושויער: פֿאַרפֿליכטעט פֿאַרן מאַטש, באַוואָרטעט מיטן Brier־סקאָר

## שנעלער אָנהייב

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## גרענעצן

ער איז נאָך נישט גענוצט געוואָרן אין אַ טורניר מיט פֿאַקטישע מענטשן און טעלעפֿאָנען. דער סערווער האָט נישט קיין HTTPS און איז באַשטימט פֿאַר אַ לאָקאַלן נעץ. די פֿולע דאָקומענטאַציע, מעסונגען און באַקאַנטע גרענעצן זענען אויף רומעניש אין דעם הויפּט־README.

- [פּרעזענטאַציע־זײַט](https://turnir.chiuta.ro/)
- [דער פֿירער פֿאַר דעם אָרגאַנײַזער](docs/yi/GHID.md)
- [פֿולער README (רומעניש)](README.md)

<!-- traducere: yi=automat -->
