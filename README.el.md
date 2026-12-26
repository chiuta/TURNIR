# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Τουρνουά e-sports όπου τίποτα δεν δίνεται με το λόγο.**

Το TURNIR διοργανώνει τουρνουά για τα παιχνίδια που ήδη παίζεις: εγγραφές, ταμπλό, σκορ που επιβεβαιώνονται και από τις δύο πλευρές, κατάταξη, βαθμολογίες και επικαλύψεις μετάδοσης. Με το DUEL, το δικό του παιχνίδι 1 εναντίον 1, κάθε σκορ υπολογίζεται ξανά από το replay, σε οποιοδήποτε κινητό. Υλοποίηση clean-room σε Rust, χωρίς λογαριασμούς, χωρίς διακομιστές παιχνιδιού. Άδεια: Apache-2.0.

![DUEL](site/img/duel.png)

## Τι μπορείς να ελέγξεις μόνος/η σου

- Το σκορ ενός αγώνα: το replay ξαναπροσομοιώνεται
- Το αρχείο καταγραφής διαιτησίας: αλυσιδωτά συνδεδεμένο με αποτυπώματα και υπογεγραμμένο με Ed25519
- Το ταμπλό: ξαναχτίζεται από τις καταγεγραμμένες πράξεις
- Η κλήρωση: γίνεται από τις μυστικές λέξεις όλων των συμμετεχόντων
- Ένας απών παίκτης: παίζεται από ένα φάντασμα που ελέγχεται καρέ καρέ
- Οι προβλέψεις των θεατών: δεσμεύονται πριν από τον αγώνα, βαθμολογούνται με τη βαθμολογία Brier

## Γρήγορη εκκίνηση

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Όρια

Δεν έχει χρησιμοποιηθεί ακόμα σε τουρνουά με πραγματικούς ανθρώπους και κινητά. Ο διακομιστής δεν έχει HTTPS και προορίζεται για τοπικό δίκτυο. Η πλήρης τεκμηρίωση, οι μετρήσεις και τα γνωστά όρια βρίσκονται στα ρουμανικά, στο κύριο README.

- [Σελίδα παρουσίασης](https://turnir.chiuta.ro/)
- [Οδηγός του διοργανωτή](docs/el/GHID.md)
- [Πλήρες README (ρουμανικά)](README.md)
<!-- traducere: el=automat -->
