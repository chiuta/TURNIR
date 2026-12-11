# Che cosa puoi verificare da solo

TURNIR è fatto in modo che non serva credere a nessuno: né all'organizzatore, né al server, né a questo documento.

| Affermazione | Come verifichi | Che cosa non copre |
|---|---|---|
| Il punteggio di una partita DUEL è quello giocato | `duel verify meci.tdr`, oppure apri il replay nella pagina del gioco; l'archivio ha il pulsante **Riverifica tutto il torneo** | Non prova chi teneva il controller |
| Il registro arbitrale non è stato riscritto | `turnir verify cupa.json`; i telefoni dei partecipanti confrontano da soli l'impronta | Un registro non firmato può essere rifatto da cima a fondo da chi ha il file |
| Il registro è dell'organizzatore | `turnir verify cupa.json --pubkey <cheia anunțată>` | La chiave deve essere annunciata per una via diversa dal file |
| Il tabellone discende da ciò che è successo | `turnir verify` rifà il torneo dalle operazioni e lo confronta | La verifica esiste solo da riga di comando, non nell'archivio |
| Il sorteggio non è stato truccato | `turnir verify` ricalcola l'ordine dalle parole rivelate | Chi non rivela la sua parola può essere lasciato fuori, alla luce del sole |
| Il fantasma dell'assente ha giocato in modo corretto | Il server confronta ogni fotogramma con il modello conservato nel file | Il fantasma è bravo solo quanto i replay da cui ha imparato |
| L'asta dell'handicap è stata rispettata | Il replay porta le regole; il server rifiuta quello giocato diversamente | — |
| Un pronostico non è stato cambiato dopo la partita | L'impronta depositata prima deve corrispondere alla rivelazione | I nomi non sono account: chi arriva prima lo prende |
| Una lega di bot è quella pubblicata | `duel league … --expect <amprentă>` | — |
| Un risultato del torneo tascabile è reale | La pagina verifica le firme Ed25519 di entrambi gli avversari | Chi perde i dati del browser perde la sua chiave |

## Che cosa non ha verificato nessuno

- Un torneo con persone e telefoni reali.
- Il relay di partita tra due reti diverse.
- L'implementazione di Ed25519 da parte di un auditor.
- Il comando `keygen` su Windows (compila, non è stato eseguito).
- Il suono, il telecronista e le vibrazioni, con giocatori che ne hanno bisogno.

I problemi aperti sono in [ISSUES.md](../ISSUES.md).
<!-- traducere: it=automat -->
