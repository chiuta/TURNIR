# Guida dell'organizzatore

Da un portatile vuoto all'archivio del torneo. Tutto quello che segue funziona senza internet, in una rete locale.

## 1. Installazione

Scarica i binari per il tuo sistema dalla pagina delle versioni del repository, oppure compila:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Crei il torneo

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formati: `single`, `double`, `rr` (tutti contro tutti), `swiss`, `groups` (gironi, poi eliminatorie). Per un gioco diverso da DUEL, i punteggi li segnalano i partecipanti; per DUEL, il punteggio viene dal replay.

Facoltativo, una chiave di firma per il registro arbitrale:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Avvii il server

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Indirizzo | Per chi |
|---|---|
| `/?token=…` | arbitro: partite, partecipanti, programma, trasmissione, registro |
| `/joc` | partecipanti, con il codice personale (lo vedi nella pagina dell'arbitro) |
| `/pronostic` | spettatori: pronostici impegnati |
| `/pagina` | pagina pubblica del torneo |
| `/overlay?view=…` | sorgenti per OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | il gioco |
| `/buzunar` | il torneo tascabile (non ha legami con il torneo sul server) |
| `/arhiva` | il torneo in un solo file HTML |

Il server non ha HTTPS. Usalo nella rete della sala, non su internet.

## 4. Il sorteggio

Quando un partecipante apre `/joc` con il suo codice, il telefono deposita da solo una parola segreta, sotto forma di impronta. Quando sono entrati tutti:

1. Nella pagina dell'arbitro, in **Partecipanti**, premi **Chiudi i depositi**. I telefoni rivelano da soli le loro parole.
2. Premi **Applica il sorteggio**. Le teste di serie escono da tutte le parole; nemmeno tu puoi scegliere l'ordine.
3. Premi **Avvia il torneo**.

Se qualcuno non apre più la pagina, **Applica senza gli assenti** fa il sorteggio con le parole rivelate. Se non vuoi il sorteggio, avvii direttamente il torneo prima di chiudere i depositi.

## 5. Le partite

- **DUEL:** ogni partecipante preme sul link della partita nella propria pagina. Uno ospita, l'altro entra con il codice della stanza. Alla fine, il replay parte da solo verso il torneo; il server lo risimula e ricava il punteggio.
- **Altro gioco:** ogni parte scrive il punteggio. Diventa ufficiale quando i resoconti coincidono; se differiscono, la partita va in contestazione e decidi tu.
- **Qualcuno è assente** (gironi o svizzero, DUEL): premi **X è assente** sulla scheda della partita. L'avversario gioca contro il fantasma di X. Funziona solo se X ha già almeno una partita giocata nel torneo.
- **Asta dell'handicap:** uno dei due può proporla dalla propria pagina. Dopo che hanno offerto entrambi, le regole della partita sono quelle uscite dalle offerte, e il server non accetta più un replay di altro tipo. **Annulla l'asta** la cancella.
- **Giuria:** con `--jury N` alla creazione del torneo, un replay diventa punteggio solo dopo che N altri partecipanti l'hanno risimulato sui propri telefoni.

## 6. Programma

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` mette per primi, in ogni fase, i più riposati. `schedule-check` mostra i conflitti e la pausa più breve tra due partite dello stesso partecipante.

## 7. Trasmissione

Ogni `overlay?view=…` è una sorgente browser per OBS, con sfondo trasparente. Da **Regia** scegli la partita mostrata; **Mostra la partita che conta di più** sceglie quella il cui risultato sposta di più le probabilità di titolo. Per una partita DUEL giocata sul proiettore, con i telefoni come controller, apri il link **Grande schermo** della stessa pagina.

## 8. Alla fine

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

L'archivio è un unico file HTML con il tabellone, il registro, il gioco e tutti i replay; chiunque lo apra può risimulare ogni partita. Vedi anche [VERIFICARE.md](VERIFICARE.md).

## 9. Ritiri, indizi e stagioni

- **Mentre `turnir serve` è in esecuzione:** i comandi da terminale che scrivono nel file del torneo si rifiutano di farlo; ferma il server o usa la pagina dell'arbitro. Se il file cambia comunque sul disco (copia, modifica), il server lo rilegge e rifiuta l'azione, così puoi ripeterla.
- **Prima dell'evento:** `turnir doctor` controlla la porta, l'indirizzo nella rete locale (quello che digitano i telefoni), l'orologio, la scrittura su disco e se hai una chiave di firma. `turnir serve` ora mostra anche l'indirizzo reale del computer.
- **Un giocatore se ne va o viene squalificato:** `turnir withdraw turneu.turnir „Nume”` (oppure **Ritira** accanto al suo nome, nella scheda Partecipanti). Le sue partite rimaste si perdono a tavolino: l'avversario riceve il punteggio vincente minimo, mentre il giocatore ritirato resta in classifica con quanto ha giocato fino a quel momento. Il ritiro entra nel registro e si ricostruisce con `turnir verify`. Non si può annullare dal programma; se era un errore, usa la copia del file fatta prima (falla prima di ogni ritiro). Se entrambi gli avversari di una partita sono ritirati, il punteggio lo inserisce l'arbitro.
- **Indizi di abbandono o di partita truccata:** `turnir audit turneu.turnir` legge i replay conservati e mostra le partite in cui un giocatore non preme nulla, non spara affatto, tiene la stessa pressione o in cui i due hanno input identici. Sono indizi, non verdetti: le partite senza replay (punteggio riferito da persone) non si possono esaminare.
- **Cosa è cambiato tra due file:** `turnir diff a.turnir b.turnir` mostra se uno stato continua l'altro o dove le storie si separano, poi i partecipanti e le partite che differiscono.
- **Stagione:** `turnir season --registry sezon.json t1.turnir t2.turnir …` verifica ogni torneo rieseguendo le operazioni e porta il rating Glicko-2 da un torneo al successivo; il file di registro conserva i rating per la stagione seguente.

## Quando qualcosa non va

- **Un telefono non raggiunge il server:** controlla `--bind 0.0.0.0` e che il telefono sia nella stessa rete; l'indirizzo è l'IP del portatile, con la porta.
- **Due giocatori non riescono a collegarsi direttamente:** dopo qualche secondo, la partita passa da sola dal relay del server.
- **È stato confermato un punteggio sbagliato:** **Riapri**, finché nessuna partita che ne dipende ha un risultato.
- **Il partecipante vede un allarme rosso sul registro o sulla chiave:** il suo telefono ha visto una storia diversa da quella attuale. Fermati e chiarisci davanti a tutti.
<!-- traducere: it=automat -->
