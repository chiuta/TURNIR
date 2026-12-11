# Guide de l'organisateur

D'un portable vide jusqu'à l'archive du tournoi. Tout ce qui suit fonctionne sans internet, sur un réseau local.

## 1. Installation

Télécharge les binaires pour ton système depuis la page des versions du dépôt, ou compile :

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Créer le tournoi

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formats : `single`, `double`, `rr` (tous contre tous), `swiss`, `groups` (poules, puis phase finale). Pour un autre jeu que DUEL, les scores sont déclarés par les participants ; pour DUEL, le score vient du replay.

En option, une clé de signature pour le journal d'arbitrage :

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Démarrer le serveur

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresse | Pour qui |
|---|---|
| `/?token=…` | arbitre : matchs, participants, programme, diffusion, journal |
| `/joc` | participants, avec leur code personnel (visible sur la page de l'arbitre) |
| `/pronostic` | spectateurs : pronostics engagés |
| `/pagina` | page publique du tournoi |
| `/overlay?view=…` | sources pour OBS : `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | le jeu |
| `/buzunar` | le tournoi de poche (sans lien avec le tournoi du serveur) |
| `/arhiva` | le tournoi dans un seul fichier HTML |

Le serveur n'a pas de HTTPS. Utilise-le dans le réseau de la salle, pas sur internet.

## 4. Le tirage au sort

Quand un participant ouvre `/joc` avec son code, son téléphone dépose tout seul un mot secret, sous forme d'empreinte. Quand tout le monde est entré :

1. Sur la page de l'arbitre, dans **Participants**, appuie sur **Clore les dépôts**. Les téléphones révèlent eux-mêmes leurs mots.
2. Appuie sur **Appliquer le tirage**. Les têtes de série sortent de tous les mots ; même toi, tu ne peux pas choisir l'ordre.
3. Appuie sur **Démarrer le tournoi**.

Si quelqu'un n'ouvre plus la page, **Appliquer sans les absents** fait le tirage à partir des mots révélés. Si tu ne veux pas de tirage, démarre directement le tournoi avant de clore les dépôts.

## 5. Les matchs

- **DUEL :** chaque participant appuie sur le lien du match dans sa page. L'un héberge, l'autre entre avec le code de la salle. À la fin, le replay part tout seul vers le tournoi ; le serveur le resimule et en tire le score.
- **Autre jeu :** chaque côté écrit le score. Il devient officiel quand les déclarations coïncident ; si elles diffèrent, le match passe en litige et tu décides.
- **Quelqu'un est absent** (poules ou suisse, DUEL) : appuie sur **X est absent** sur la carte du match. L'adversaire joue contre le fantôme de X. Ça ne marche que si X a déjà au moins un match joué dans le tournoi.
- **Enchère de handicap :** l'un ou l'autre des deux peut la proposer depuis sa page. Une fois que les deux ont déposé, les règles du match sont celles qui sortent des offres, et le serveur n'accepte plus d'autre type de replay. **Annuler l'enchère** la supprime.
- **Jury :** avec `--jury N` à la création du tournoi, un replay ne devient score qu'après que N autres participants l'ont resimulé sur leurs téléphones.

## 6. Programme

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` place en premier, à chaque phase, les plus reposés. `schedule-check` montre les conflits et la pause la plus courte entre deux matchs du même participant.

## 7. Diffusion

Chaque `overlay?view=…` est une source navigateur pour OBS, à fond transparent. Dans **Réalisation**, tu choisis le match affiché ; **Afficher le match le plus décisif** choisit celui dont le résultat déplace le plus les chances de titre. Pour un match DUEL joué sur projecteur, avec les téléphones comme manettes, ouvre le lien **Grand écran** de la même page.

## 8. À la fin

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

L'archive est un seul fichier HTML avec le tableau, le journal, le jeu et tous les replays ; n'importe qui peut l'ouvrir et resimuler chaque match. Voir aussi [VERIFICARE.md](VERIFICARE.md).

## Quand quelque chose ne marche pas

- **Un téléphone n'atteint pas le serveur :** vérifie `--bind 0.0.0.0` et que le téléphone est sur le même réseau ; l'adresse est l'IP du portable, avec le port.
- **Deux joueurs ne peuvent pas se connecter directement :** au bout de quelques secondes, le match passe tout seul par le relais du serveur.
- **Un score erroné a été confirmé :** **Rouvrir**, tant qu'aucun match qui en dépend n'a de résultat.
- **Un participant voit une alarme rouge sur le journal ou la clé :** son téléphone a vu une autre histoire que l'actuelle. Arrête-toi et éclaircis la situation devant tout le monde.
<!-- traducere: fr=automat -->
