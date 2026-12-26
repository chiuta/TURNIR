# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Des tournois e-sport où rien n'est cru sur parole.**

TURNIR organise des tournois pour les jeux auxquels vous jouez déjà : inscriptions, tableaux, scores confirmés par les deux parties, classements, cotes et habillages de diffusion. Avec DUEL, son propre jeu à un contre un, chaque score est recalculé à partir du replay, sur n'importe quel téléphone. Implémentation clean-room en Rust, sans comptes ni serveurs de jeu. Licence : Apache-2.0.

![DUEL](site/img/duel.png)

## Ce que vous pouvez vérifier vous-même

- Le score d'un match : le replay est resimulé
- Le journal d'arbitrage : chaîné par empreintes et signé Ed25519
- Le tableau : reconstruit à partir des opérations enregistrées
- Le tirage au sort : fait avec les mots secrets de tous les participants
- Un joueur absent : joué par un fantôme vérifié image par image
- Les pronostics des spectateurs : engagés avant le match, notés avec le score de Brier

## Démarrage rapide

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Limites

Il n'a pas encore servi lors d'un tournoi avec de vraies personnes et de vrais téléphones. Le serveur n'a pas de HTTPS et est pensé pour un réseau local. La documentation complète, les mesures et les limites connues sont en roumain dans le README principal.

- [Page de présentation](https://turnir.chiuta.ro/)
- [Guide de l'organisateur](docs/fr/GHID.md)
- [README complet (roumain)](README.md)

<!-- traducere: fr=automat -->
