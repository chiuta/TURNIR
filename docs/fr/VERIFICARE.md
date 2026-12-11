# Ce que tu peux vérifier toi-même

TURNIR est conçu pour qu'il ne soit pas nécessaire de croire qui que ce soit : ni l'organisateur, ni le serveur, ni ce document.

| Affirmation | Comment vérifier | Ce que ça ne couvre pas |
|---|---|---|
| Le score d'un match DUEL est celui qui a été joué | `duel verify meci.tdr`, ou ouvre le replay dans la page du jeu ; l'archive a le bouton **Reverifică tot turneul** | Ne prouve pas qui tenait la manette |
| Le journal d'arbitrage n'a pas été réécrit | `turnir verify cupa.json` ; les téléphones des participants comparent eux-mêmes l'empreinte | Un journal non signé peut être refait de bout en bout par qui a le fichier |
| Le journal est celui de l'organisateur | `turnir verify cupa.json --pubkey <cheia anunțată>` | La clé doit être annoncée par un autre canal que le fichier |
| Le tableau découle de ce qui s'est passé | `turnir verify` refait le tournoi à partir des opérations et le compare | La vérification n'existe qu'en ligne de commande, pas dans l'archive |
| Le tirage au sort n'a pas été arrangé | `turnir verify` recalcule l'ordre à partir des mots révélés | Qui ne révèle pas son mot peut être laissé de côté, au vu de tous |
| Le fantôme de l'absent a joué honnêtement | Le serveur compare chaque image au modèle conservé dans le fichier | Le fantôme vaut ce que valent les replays dont il a appris |
| L'enchère de handicap a été respectée | Le replay porte les règles ; le serveur refuse celui qui a été joué autrement | — |
| Un pronostic n'a pas été changé après le match | L'empreinte déposée avant doit correspondre à la révélation | Les noms ne sont pas des comptes : premier arrivé, premier servi |
| Une ligue de bots est bien celle qui a été publiée | `duel league … --expect <amprentă>` | — |
| Un résultat de tournoi de poche est réel | La page vérifie les signatures Ed25519 des deux adversaires | Qui perd les données de son navigateur perd sa clé |

## Ce que personne n'a vérifié

- Un tournoi avec de vraies personnes et de vrais téléphones.
- Le relais de match entre deux réseaux différents.
- L'implémentation d'Ed25519 par un auditeur.
- La commande `keygen` sous Windows (elle compile, elle n'a pas été exécutée).
- Le son, le commentateur et les vibrations, avec des joueurs qui en ont besoin.

Les problèmes ouverts sont dans [ISSUES.md](../ISSUES.md).
<!-- traducere: fr=automat -->
