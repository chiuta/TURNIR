# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Tornei e-sport in cui nulla si prende sulla parola.**

TURNIR organizza tornei per i giochi a cui giochi già: iscrizioni, tabelloni, punteggi confermati da entrambe le parti, classifiche, rating e grafiche per la diretta. Con DUEL, il suo gioco uno contro uno, ogni punteggio viene ricalcolato dal replay, su qualsiasi telefono. Implementazione clean-room in Rust, senza account e senza server di gioco. Licenza: Apache-2.0.

![DUEL](site/img/duel.png)

## Che cosa puoi verificare da solo

- Il punteggio di una partita: il replay viene risimulato
- Il registro arbitrale: concatenato da impronte e firmato Ed25519
- Il tabellone: ricostruito dalle operazioni registrate
- Il sorteggio: fatto con le parole segrete di tutti i partecipanti
- Un giocatore assente: giocato da un fantasma verificato fotogramma per fotogramma
- I pronostici degli spettatori: impegnati prima della partita, valutati con il punteggio di Brier

## Avvio rapido

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Limiti

Non è stato ancora usato in un torneo con persone e telefoni reali. Il server non ha HTTPS ed è pensato per una rete locale. La documentazione completa, le misure e i limiti noti sono in romeno nel README principale.

- [Pagina di presentazione](https://turnir.chiuta.ro/)
- [Guida dell'organizzatore](docs/it/GHID.md)
- [README completo (romeno)](README.md)

<!-- traducere: it=automat -->
