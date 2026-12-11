# Bot DUEL in WebAssembly

Un bot può essere scritto in qualsiasi linguaggio che compili in WebAssembly. La pagina DUEL lo
carica da «Scrivi il tuo bot» → «Gioca contro un bot .wasm…».

## Il contratto

Il modulo non può richiedere alcun import e deve esportare:

| Export | Firma | Ruolo |
| --- | --- | --- |
| `memory` | memoria lineare | la pagina vi scrive lo stato |
| `state` | `() -> i32` | indirizzo di un'area di almeno 1024 interi a 32 bit (allineata a 4) |
| `think` | `(n: i32, me: i32) -> i32` | riceve quanti interi sono stati scritti e quale giocatore sei (0 o 1); restituisce i tasti |

I tasti sono una somma di bit: su 1, giù 2, sinistra 4, destra 8, fuoco 16, schivata 32.
«Su» significa y più piccola. Il fuoco parte nella direzione in cui guardi, cioè l'ultima direzione di movimento.

## Lo stato (interi a 32 bit)

| Indice | Contenuto |
| --- | --- |
| 0 | frame corrente |
| 1 | 1 se la partita è finita |
| 2 | il vincitore (−1 in gioco, 2 pareggio) |
| 3–4 | punteggio dei due giocatori |
| 5 | frame rimanenti della pausa tra i round (0 = si gioca) |
| 6 | frame del round |
| 7 | quanti round bisogna vincere |
| 8 | round giocati |
| 9–16 | giocatore 0: x, y, direzione x, direzione y, vita, attesa fuoco, attesa schivata, schivata in corso |
| 17–24 | giocatore 1, uguale |
| 25 | mutazioni attive (bit) |
| 26 | chi sceglie la mutazione in pausa (2 = nessuno) |
| 27 | eventi del frame |
| 28 | numero di ostacoli, seguito da 4 interi per ciascuno (x0, y0, x1, y1) |
| dopo gli ostacoli | numero di proiettili, poi (x, y, proprietario) per ciascuno |

L'arena misura 16000 × 9000 unità. Lo stato viene troncato a 1024 interi.

## Isolamento

- Il bot gira in un thread separato (Web Worker), in un modulo senza import: non può chiamare nulla del browser.
- Il file è di al massimo 1 MB e la memoria del modulo di al massimo 16 MB.
- Se `think` non risponde entro 400 ms o genera un errore, il bot viene fermato e resta immobile fino alla fine della partita.
- Il bot vede lo stato con un frame di ritardo (a volte di più), perché la risposta arriva da un altro thread.

Il replay di una partita con un bot .wasm è un replay normale: conserva i tasti, non il bot, quindi si verifica allo stesso modo.

## Da riga di comando

Dalla 0.9, `duel` esegue i bot .wasm con un interprete proprio: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Ogni decisione ha un budget di 2 000 000 di istruzioni; il bot che lo supera resta immobile fino alla fine della partita. Il risultato è lo stesso su qualsiasi macchina.
- L'interprete non ha aritmetica in virgola mobile: un bot che la usa viene fermato con un messaggio chiaro.
- Qui il bot vede lo stato senza ritardo; nella pagina, con un frame di ritardo. Lo stesso bot può giocare in modo leggermente diverso nei due posti.

## Esempio

`examples/bot-wasm` contiene un bot scritto in Rust (`no_std`, meno di 600 byte compilato). Si costruisce con `scripts/build-bot.sh`.

## Difficoltà tramite il budget

Da riga di comando, `bot.wasm@N` (per esempio `duel league 3 bot.wasm@4000 bot.wasm@200000`) dà al bot al massimo N istruzioni per frame. Sotto il budget normale (2.000.000), un superamento non ferma più il bot: perde solo quel frame e resta immobile. Lo stesso bot diventa così più debole o più forte senza cambiare una riga di codice, e `duel bot-hash` dà impronte diverse per budget diversi.

<!-- traducere: it=automat -->
