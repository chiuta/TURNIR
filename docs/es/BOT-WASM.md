# Bots DUEL en WebAssembly

Un bot puede escribirse en cualquier lenguaje que compile a WebAssembly. La página DUEL lo
carga desde «Escribe tu propio bot» → «Juega contra un bot .wasm…».

## El contrato

El módulo no puede pedir ninguna importación y debe exportar:

| Export | Firma | Función |
| --- | --- | --- |
| `memory` | memoria lineal | la página escribe el estado en ella |
| `state` | `() -> i32` | dirección de una zona de al menos 1024 enteros de 32 bits (alineada a 4) |
| `think` | `(n: i32, me: i32) -> i32` | recibe cuántos enteros se han escrito y qué jugador eres (0 o 1); devuelve las teclas |

Las teclas son una suma de bits: arriba 1, abajo 2, izquierda 4, derecha 8, disparo 16, esquiva 32.
«Arriba» significa y menor. El disparo sale en la dirección en la que miras, es decir, la última dirección de movimiento.

## El estado (enteros de 32 bits)

| Índice | Contenido |
| --- | --- |
| 0 | fotograma actual |
| 1 | 1 si el partido ha terminado |
| 2 | el ganador (−1 en juego, 2 empate) |
| 3–4 | la puntuación de los dos jugadores |
| 5 | fotogramas restantes de la pausa entre rondas (0 = se juega) |
| 6 | fotograma de la ronda |
| 7 | cuántas rondas hay que ganar |
| 8 | rondas jugadas |
| 9–16 | jugador 0: x, y, dirección x, dirección y, vida, espera de disparo, espera de esquiva, esquiva en curso |
| 17–24 | jugador 1, igual |
| 25 | mutaciones activas (bits) |
| 26 | quién elige la mutación en la pausa (2 = nadie) |
| 27 | eventos del fotograma |
| 28 | número de obstáculos, seguido de 4 enteros por cada uno (x0, y0, x1, y1) |
| después de los obstáculos | número de proyectiles, luego (x, y, propietario) por cada uno |

La arena mide 16000 × 9000 unidades. El estado se recorta a 1024 enteros.

## Aislamiento

- El bot se ejecuta en un hilo aparte (Web Worker), en un módulo sin importaciones: no puede llamar a nada del navegador.
- El archivo tiene como máximo 1 MB y la memoria del módulo como máximo 16 MB.
- Si `think` no responde en 400 ms o lanza un error, el bot se detiene y se queda quieto hasta el final del partido.
- El bot ve el estado con un fotograma de retraso (a veces más), porque la respuesta llega desde otro hilo.

La repetición de un partido con un bot .wasm es una repetición normal: guarda las teclas, no el bot, así que se verifica igual.

## En la línea de comandos

Desde la 0.9, `duel` ejecuta bots .wasm con un intérprete propio: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Cada decisión tiene un presupuesto de 2 000 000 de instrucciones; el bot que lo supera se queda quieto hasta el final del partido. El resultado es el mismo en cualquier máquina.
- El intérprete no tiene aritmética de coma flotante: un bot que la use se detiene con un mensaje claro.
- Aquí el bot ve el estado sin retraso; en la página, con un fotograma de retraso. El mismo bot puede jugar algo distinto en los dos sitios.

## Ejemplo

`examples/bot-wasm` contiene un bot escrito en Rust (`no_std`, menos de 600 bytes compilado). Se construye con `scripts/build-bot.sh`.

## Dificultad mediante presupuesto

En la línea de comandos, `bot.wasm@N` (por ejemplo `duel league 3 bot.wasm@4000 bot.wasm@200000`) le da al bot como máximo N instrucciones por fotograma. Por debajo del presupuesto habitual (2.000.000), superarlo ya no detiene el bot: solo pierde ese fotograma y se queda quieto. Así, el mismo bot se vuelve más débil o más fuerte sin cambiar ni una línea de código, y `duel bot-hash` da huellas distintas para presupuestos distintos.
<!-- traducere: es=automat -->
