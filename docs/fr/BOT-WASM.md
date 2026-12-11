# Bots DUEL en WebAssembly

Un bot peut être écrit dans n'importe quel langage qui compile vers WebAssembly. La page DUEL le
charge depuis « Écris ton propre bot » → « Jouer contre un bot .wasm… ».

## Le contrat

Le module n'a pas le droit de demander d'import et doit exporter :

| Export | Signature | Rôle |
| --- | --- | --- |
| `memory` | mémoire linéaire | la page y écrit l'état |
| `state` | `() -> i32` | adresse d'une zone d'au moins 1024 entiers de 32 bits (alignée sur 4) |
| `think` | `(n: i32, me: i32) -> i32` | reçoit le nombre d'entiers écrits et le joueur que tu es (0 ou 1) ; renvoie les touches |

Les touches forment une somme de bits : haut 1, bas 2, gauche 4, droite 8, tir 16, esquive 32.
« Haut » signifie y plus petit. Le tir part dans la direction où tu regardes, c'est-à-dire la dernière direction de déplacement.

## L'état (entiers de 32 bits)

| Indice | Contenu |
| --- | --- |
| 0 | image courante |
| 1 | 1 si le match est terminé |
| 2 | le gagnant (−1 en cours, 2 égalité) |
| 3–4 | score des deux joueurs |
| 5 | images restantes de la pause entre les manches (0 = on joue) |
| 6 | image de la manche |
| 7 | nombre de manches à gagner |
| 8 | manches jouées |
| 9–16 | joueur 0 : x, y, direction x, direction y, vie, délai de tir, délai d'esquive, esquive en cours |
| 17–24 | joueur 1, pareil |
| 25 | mutations actives (bits) |
| 26 | qui choisit la mutation pendant la pause (2 = personne) |
| 27 | événements de l'image |
| 28 | nombre d'obstacles, suivi de 4 entiers pour chacun (x0, y0, x1, y1) |
| après les obstacles | nombre de projectiles, puis (x, y, propriétaire) pour chacun |

L'arène mesure 16000 × 9000 unités. L'état est tronqué à 1024 entiers.

## Isolation

- Le bot s'exécute dans un fil séparé (Web Worker), dans un module sans imports : il ne peut rien appeler du navigateur.
- Le fichier fait au plus 1 Mo et la mémoire du module au plus 16 Mo.
- Si `think` ne répond pas en 400 ms ou lève une erreur, le bot est arrêté et reste immobile jusqu'à la fin du match.
- Le bot voit l'état avec une image de retard (parfois plus), car la réponse vient d'un autre fil.

Le replay d'un match avec un bot .wasm est un replay ordinaire : il conserve les touches, pas le bot, et se vérifie donc de la même façon.

## En ligne de commande

Depuis la 0.9, `duel` exécute les bots .wasm avec son propre interpréteur : `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Chaque décision dispose d'un budget de 2 000 000 d'instructions ; le bot qui le dépasse reste immobile jusqu'à la fin du match. Le résultat est le même sur n'importe quelle machine.
- L'interpréteur n'a pas d'arithmétique à virgule flottante : un bot qui en utilise est arrêté avec un message clair.
- Ici le bot voit l'état sans retard ; dans la page, avec une image de retard. Le même bot peut donc jouer un peu différemment aux deux endroits.

## Exemple

`examples/bot-wasm` contient un bot écrit en Rust (`no_std`, moins de 600 octets une fois compilé). Il se construit avec `scripts/build-bot.sh`.

## Difficulté par le budget

En ligne de commande, `bot.wasm@N` (par exemple `duel league 3 bot.wasm@4000 bot.wasm@200000`) donne au bot au plus N instructions par image. En dessous du budget habituel (2.000.000), un dépassement n'arrête plus le bot : il perd seulement cette image et reste immobile. Le même bot devient ainsi plus faible ou plus fort sans changer une seule ligne de code, et `duel bot-hash` donne des empreintes différentes pour des budgets différents.

<!-- traducere: fr=automat -->
