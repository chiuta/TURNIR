# DUEL

Un duello 1 contro 1 in un'arena con ostacoli. Ogni giocatore ha tre vite per round, un colpo e uno scatto. La simulazione usa solo numeri interi, quindi gli stessi input danno la stessa partita su qualsiasi dispositivo. Da qui vengono i replay verificabili.

## Comandi

| | Giocatore A | Giocatore B |
|---|---|---|
| Movimento | W A S D | frecce |
| Fuoco | F | K |
| Scatto | G | L |

Sul telefono compaiono una croce direzionale e due pulsanti. Da solo davanti al computer funzionano entrambi i set di tasti.

## Modalità

- **Contro il bot**, **due giocatori sulla stessa tastiera**, **bot contro bot**.
- **In rete:** uno ospita e riceve un codice stanza, l'altro entra con quello. Il collegamento è diretto tra i browser (WebRTC); se non riesce, la partita passa dal relay del server TURNIR. Il netcode è a rollback: il tuo gioco non aspetta la rete.
- **Duello con l'ombra:** ognuno registra un nastro, poi gioca una manche contro il nastro dell'altro. Non dovete essere online nello stesso momento.
- **Grande schermo:** il gioco gira sul proiettore, i telefoni sono controller.

## Replay

Dopo qualsiasi partita puoi scaricare un file `.tdr` oppure mostrarlo come sequenza di codici QR. Riaperto, il replay viene risimulato e rifiutato se non dà il risultato che dichiara. Da un replay puoi:

- vedere i momenti chiave trovati automaticamente;
- **prendere il controllo:** metti in pausa e giochi tu una delle due parti da quel fotogramma, contro gli input registrati dell'altra;
- giocare l'intera partita contro il nastro di uno dei giocatori;
- addestrare un **fantasma** (tabella o piccola rete) che imita lo stile di un giocatore.

## Regole facoltative

Handicap (meno vite per una parte), draft delle regole (chi perde il round sceglie una mutazione), quattro mutazioni (proiettili veloci, scatto rapido, arena cambiata, fuoco rapido) e il vantaggio del pari, usato dall'asta dell'handicap.

## Accessibilità

- **Suono:** l'avversario e i proiettili si sentono in stereo; l'altezza del suono indica la posizione in verticale.
- **Alla cieca:** senza immagine, solo a orecchio.
- **Telecronista:** commento parlato della partita (rumeno, inglese, ungherese), con la voce del browser.
- **Tattile:** un impulso per un proiettile da sinistra, due per destra, più lunghi quando è vicino.

Nessuna di queste funzioni è ancora stata provata da giocatori ciechi o sordociechi; sono una prima proposta.

## Bot

- **Script:** un elenco di regole della forma `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` descrive il linguaggio; la pagina ha un editor.
- **WebAssembly:** qualsiasi linguaggio che compili in WASM. Il contratto è in [BOT-WASM.md](../BOT-WASM.md).

## Riga di comando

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

L'UDP non è cifrato e non autentica l'avversario: usalo in una rete fidata.
<!-- traducere: it=automat -->
