# Quatorze problèmes de démarrage

Chaque titre ci-dessous devient un ticket sur GitHub (le script `scripts/publish.sh` les crée).

1. **Un vrai tournoi** — organise un petit tournoi avec TURNIR et note tout ce qui n'a pas marché ; le projet n'a pas encore été utilisé en dehors des tests.
2. **Le relais, essayé entre réseaux** — il fonctionne sur la même machine ; il manque un vrai test et une mesure de la latence. Un relais par WebSocket serait plus rapide.
3. **Le duel contre l'ombre, équilibré** — même l'ombre vivante ne gagne pas de manches ; à essayer : un score sur le temps ou un fantôme appris à partir de plusieurs bandes.
4. **Le son, essayé par des joueurs non voyants** — la correspondance entre l'état et le son est une première proposition, que personne n'a écoutée.
5. **Un fantôme neuronal plus fort sans bot** — le seuil de prudence le fait gagner, mais une partie de sa force vient du bot standard.
6. **Virgule flottante dans l'interpréteur WebAssembly** — les bots qui utilisent f32/f64 ne peuvent pas tourner en ligne de commande.
7. **Audit pour Ed25519** — le code n'a pas de branches dépendant du secret, mais n'est pas audité ; la variante Windows de `keygen` n'a pas été exécutée.
8. **Traductions relues par des locuteurs natifs** — les messages pendant le match, les fenêtres de confirmation et les erreurs du serveur ; les autres langues des minorités nationales ; le hongrois relu par un locuteur natif.
9. **Le Suisse informationnel : le garder ou l'enlever ?** — quatre pondérations essayées, aucun avantage mesuré.
10. **Le scanner QR, essayé avec de vrais téléphones** — il n'a été testé que sur des images générées et avec une caméra simulée.
11. **Des fantômes qui défendent quelque chose** — au trône, un fantôme appris à partir de 1 à 3 matchs a perdu les quatre défis ; à essayer : le fantôme neuronal prudent et davantage de matchs d'entraînement.
12. **Programme équitable, repensé** — la règle « les plus reposés d'abord » n'aide qu'à 5 participants et nuit à 7 ; chercher un ordre qui réduit de façon démontrée l'écart de repos.
13. **Le tournoi de poche, mené à terme** — lecture des codes avec la caméra, formats autres que chacun-contre-chacun, replays DUEL joints aux résultats, un vérificateur en ligne de commande.
14. **Le commentateur et les vibrations, essayés par des humains** — les motifs tactiles et les répliques n'ont été vérifiés que comme données ; il manque un essai avec des joueurs non voyants ou sourdaveugles.

<!-- traducere: fr=automat -->
