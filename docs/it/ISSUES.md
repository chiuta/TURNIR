# Quattordici problemi iniziali

Ogni titolo qui sotto diventa una issue su GitHub (lo script `scripts/publish.sh` le crea).

1. **Un torneo vero** — organizza un piccolo torneo con TURNIR e annota tutto ciò che non ha funzionato; il progetto non è ancora stato usato al di fuori dei test.
2. **Il relay, provato tra reti diverse** — funziona sulla stessa macchina; mancano una prova reale e una misura della latenza. Un relay tramite WebSocket sarebbe più veloce.
3. **Il duello con l'ombra, bilanciato** — nemmeno l'ombra viva vince manche; da provare un punteggio sul tempo o un fantasma appreso da più nastri.
4. **Il suono, provato da giocatori non vedenti** — la mappatura dello stato in suono è una prima proposta, che nessuno ha ascoltato.
5. **Fantasma neurale più forte senza bot** — la soglia di prudenza lo fa vincere, ma una parte della forza viene dal bot standard.
6. **Virgola mobile nell'interprete WebAssembly** — i bot che usano f32/f64 non possono girare da riga di comando.
7. **Audit per Ed25519** — il codice non ha rami dipendenti dal segreto, ma non è stato sottoposto ad audit; la variante Windows di `keygen` non è stata eseguita.
8. **Traduzioni riviste da madrelingua** — i messaggi durante la partita, le finestre di conferma e gli errori del server; le altre lingue delle minoranze nazionali; l'ungherese rivisto da un madrelingua.
9. **Lo svizzero informazionale: tenerlo o toglierlo?** — quattro pesi provati, nessun vantaggio misurato.
10. **Lo scanner QR, provato con telefoni veri** — è stato provato solo su immagini generate e con una fotocamera simulata.
11. **Fantasmi che difendono qualcosa** — al trono, un fantasma appreso da 1–3 partite ha perso tutte e quattro le sfide; da provare il fantasma neurale prudente e più partite di allenamento.
12. **Calendario equo, ripensato** — la regola «i più riposati per primi» aiuta solo con 5 partecipanti e peggiora con 7; da cercare un ordinamento che riduca dimostrabilmente la differenza di riposo.
13. **Il torneo tascabile, portato a termine** — lettura dei codici con la fotocamera, formati diversi dal tutti-contro-tutti, replay DUEL allegati ai risultati, un verificatore da riga di comando.
14. **Il telecronista e le vibrazioni, provati da persone** — i pattern tattili e le battute sono stati verificati solo come dati; manca una prova con giocatori non vedenti o sordociechi.

<!-- traducere: it=automat -->
