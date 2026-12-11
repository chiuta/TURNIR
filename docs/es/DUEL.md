# DUEL

Un duelo 1 contra 1 en una arena con obstáculos. Cada jugador tiene tres vidas por ronda, un disparo y una esquiva. La simulación usa solo números enteros, así que las mismas entradas dan la misma partida en cualquier dispositivo. De ahí vienen las repeticiones verificables.

## Controles

| | Jugador A | Jugador B |
|---|---|---|
| Movimiento | W A S D | flechas |
| Disparo | F | K |
| Esquiva | G | L |

En el teléfono aparecen una cruz de direcciones y dos botones. Solo frente al ordenador, valen ambos juegos de teclas.

## Modos

- **Contra el bot**, **dos jugadores en el mismo teclado**, **bot contra bot**.
- **Por red:** uno aloja y recibe un código de sala, el otro entra con él. La conexión es directa entre navegadores (WebRTC); si no lo consigue, la partida pasa por el relé del servidor TURNIR. El netcode es rollback: tu juego no espera a la red.
- **Duelo con la sombra:** cada uno graba una cinta y luego juega una manga contra la cinta del otro. No hace falta que estéis conectados al mismo tiempo.
- **Pantalla grande:** el juego se ejecuta en el proyector, los teléfonos son mandos.

## Repeticiones

Tras cualquier partida puedes descargar un archivo `.tdr` o mostrarlo como una serie de códigos QR. Al abrirla de nuevo, la repetición se vuelve a simular y se rechaza si no da el resultado que afirma. A partir de una repetición puedes:

- ver los momentos clave encontrados automáticamente;
- **tomar el control:** pones pausa y juegas tú una de las partes desde ese fotograma, contra las entradas registradas de la otra;
- jugar la partida entera contra la cinta de uno de los jugadores;
- entrenar un **fantasma** (tabla o red pequeña) que imite el estilo de un jugador.

## Reglas opcionales

Hándicap (menos vidas para una parte), draft de reglas (quien pierde la ronda elige una mutación), cuatro mutaciones (proyectiles rápidos, esquiva rápida, arena cambiada, disparo rápido) y la ventaja del igual, usada por la subasta de hándicap.

## Accesibilidad

- **Sonido:** el rival y los proyectiles se oyen en estéreo; el tono del sonido indica la posición vertical.
- **A ciegas:** sin imagen, solo por el oído.
- **Locutor:** comentario hablado de la partida (rumano, inglés, húngaro), con la voz del navegador.
- **Háptico:** un pulso para un proyectil por la izquierda, dos por la derecha, más largos cuando está cerca.

Ninguna de estas opciones ha sido probada aún por jugadores ciegos o con sordoceguera; son una primera propuesta.

## Bots

- **Script:** una lista de reglas de la forma `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` describe el lenguaje; la página tiene un editor.
- **WebAssembly:** cualquier lenguaje que compile a WASM. El contrato está en [BOT-WASM.md](../BOT-WASM.md).

## Línea de comandos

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

UDP no está cifrado y no autentica al rival: úsalo en una red de confianza.
<!-- traducere: es=automat -->
