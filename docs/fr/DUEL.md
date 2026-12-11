# DUEL

Un duel 1 contre 1 dans une arène avec obstacles. Chaque joueur a trois vies par round, un tir et une esquive. La simulation n'utilise que des nombres entiers, donc les mêmes entrées donnent le même match sur n'importe quel appareil. C'est de là que viennent les replays vérifiables.

## Commandes

| | Joueur A | Joueur B |
|---|---|---|
| Déplacement | W A S D | flèches |
| Tir | F | K |
| Esquive | G | L |

Sur téléphone apparaissent une croix directionnelle et deux boutons. Seul devant l'ordinateur, les deux jeux de touches fonctionnent.

## Modes

- **Contre le bot**, **deux joueurs sur le même clavier**, **bot contre bot**.
- **En réseau :** l'un héberge et reçoit un code de salle, l'autre le saisit pour entrer. La liaison est directe entre navigateurs (WebRTC) ; si elle échoue, le match passe par le relais du serveur TURNIR. Le netcode est en rollback : ton jeu n'attend pas le réseau.
- **Duel de l'ombre :** chacun enregistre une bande, puis joue une manche contre la bande de l'autre. Vous n'avez pas besoin d'être connectés en même temps.
- **Grand écran :** le jeu tourne sur le projecteur, les téléphones sont des manettes.

## Replays

Après n'importe quel match, tu peux télécharger un fichier `.tdr` ou l'afficher sous forme de suite de codes QR. Rouvert, le replay est resimulé et rejeté s'il ne donne pas le résultat qu'il prétend. À partir d'un replay, tu peux :

- voir les temps forts trouvés automatiquement ;
- **prendre le contrôle :** tu mets en pause et tu joues toi-même l'un des côtés à partir de cette image, contre les entrées enregistrées de l'autre ;
- jouer le match entier contre la bande de l'un des joueurs ;
- entraîner un **fantôme** (table ou petit réseau) qui imite le style d'un joueur.

## Règles optionnelles

Handicap (moins de vies pour un côté), draft de règles (le perdant du round choisit une mutation), quatre mutations (projectiles rapides, esquive rapide, arène modifiée, tir rapide) et l'avantage de l'égal, utilisé par l'enchère de handicap.

## Accessibilité

- **Son :** l'adversaire et les projectiles s'entendent en stéréo ; la hauteur du son indique la position verticale.
- **À l'aveugle :** sans image, à l'oreille seulement.
- **Commentateur :** commentaire parlé du match (roumain, anglais, hongrois), avec la voix du navigateur.
- **Tactile :** une pulsation pour un projectile à gauche, deux pour la droite, plus longues quand il est proche.

Aucune de ces options n'a encore été essayée par des joueurs aveugles ou sourds-aveugles ; c'est une première proposition.

## Bots

- **Script :** une liste de règles de la forme `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` décrit le langage ; la page a un éditeur.
- **WebAssembly :** n'importe quel langage qui compile en WASM. Le contrat est dans [BOT-WASM.md](../BOT-WASM.md).

## Ligne de commande

```sh
duel demo --a 3 --b 1 --replay meci.tdr       # meci printr-o rețea simulată
duel host / duel join <adresă:port>           # meci prin UDP
duel verify meci.tdr                          # resimulare
duel highlights meci.tdr                      # momente-cheie
duel league 1 3 bot1.bot bot2.wasm           # ligă de boți, cu amprentă reproductibilă
duel ghost train --player Ana -o ana.ghost meci1.tdr meci2.tdr
duel branch bază.tdr ramură.tdr               # verifică o ramură „preia controlul”
duel style --player Ana --candidate nou.tdr vechi1.tdr vechi2.tdr
duel anthem meci.tdr -o imn.mid               # imnul meciului, fișier MIDI
duel help                                     # lista completă
```

L'UDP n'est pas chiffré et n'authentifie pas l'adversaire : utilise-le sur un réseau de confiance.
<!-- traducere: fr=automat -->
