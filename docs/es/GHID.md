# Guía del organizador

Desde un portátil vacío hasta el archivo del torneo. Todo lo que sigue funciona sin internet, en una red local.

## 1. Instalación

Descarga los binarios para tu sistema desde la página de versiones del repositorio, o compila:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Creas el torneo

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formatos: `single`, `double`, `rr` (todos contra todos), `swiss`, `groups` (grupos y luego eliminatorias). Para un juego distinto de DUEL, los marcadores los informan los participantes; para DUEL, el marcador sale de la repetición.

Opcionalmente, una clave de firma para el registro de arbitraje:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Arrancas el servidor

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Dirección | Para quién |
|---|---|
| `/?token=…` | árbitro: partidas, participantes, programa, emisión, registro |
| `/joc` | participantes, con su código personal (lo ves en la página del árbitro) |
| `/pronostic` | espectadores: pronósticos comprometidos |
| `/pagina` | página pública del torneo |
| `/overlay?view=…` | fuentes para OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | el juego |
| `/buzunar` | el torneo de bolsillo (no tiene relación con el torneo del servidor) |
| `/arhiva` | el torneo en un solo archivo HTML |

El servidor no tiene HTTPS. Úsalo en la red del local, no en internet.

## 4. El sorteo

Cuando un participante abre `/joc` con su código, su teléfono entrega solo una palabra secreta, como huella. Cuando han entrado todos:

1. En la página del árbitro, en **Participantes**, pulsas **Cerrar envíos**. Los teléfonos revelan solos sus palabras.
2. Pulsas **Aplicar el sorteo**. Los cabezas de serie salen de todas las palabras; ni tú puedes elegir el orden.
3. Pulsas **Iniciar el torneo**.

Si alguien ya no abre la página, **Aplicar sin los ausentes** hace el sorteo con las palabras reveladas. Si no quieres sorteo, inicias directamente el torneo antes de cerrar los envíos.

## 5. Las partidas

- **DUEL:** cada participante pulsa el enlace de la partida en su página. Uno aloja, el otro entra con el código de la sala. Al final, la repetición se envía sola al torneo; el servidor la vuelve a simular y obtiene el marcador.
- **Otro juego:** cada parte escribe el marcador. Se vuelve oficial cuando los informes coinciden; si difieren, la partida entra en disputa y decides tú.
- **Alguien no está** (grupos o suizo, DUEL): pulsas **X no está** en la tarjeta de la partida. El rival juega contra el fantasma de X. Solo funciona si X ya tiene al menos una partida jugada en el torneo.
- **Subasta de hándicap:** cualquiera de los dos puede proponerla desde su página. Cuando ambos han enviado su oferta, las reglas de la partida son las que salen de las ofertas, y el servidor ya no acepta otra clase de repetición. **Cancelar la subasta** la borra.
- **Jurado:** con `--jury N` al crear el torneo, una repetición se convierte en marcador solo después de que N otros participantes la hayan vuelto a simular en sus teléfonos.

## 6. Programa

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` pone primero, en cada fase, a los más descansados. `schedule-check` muestra los conflictos y el descanso más corto entre dos partidas del mismo participante.

## 7. Emisión

Cada `overlay?view=…` es una fuente de navegador para OBS, con fondo transparente. En **Realización** eliges la partida que se muestra; **Mostrar la partida que más importa** elige aquella cuyo resultado mueve más las probabilidades de título. Para una partida de DUEL jugada en el proyector, con los teléfonos como mandos, abres el enlace **Pantalla grande** de la misma página.

## 8. Al final

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

El archivo es un único archivo HTML con el cuadro, el registro, el juego y todas las repeticiones; cualquiera que lo abra puede volver a simular cada partida. Consulta también [VERIFICARE.md](VERIFICARE.md).

## 9. Retiradas, indicios y temporadas

- **Mientras `turnir serve` está en marcha:** las órdenes de terminal que escriben en el archivo del torneo se niegan a hacerlo; detén el servidor o usa la página del árbitro. Si aun así el archivo cambia en el disco (copia, edición), el servidor lo vuelve a leer y rechaza la acción, para que puedas repetirla.
- **Antes del evento:** `turnir doctor` comprueba el puerto, la dirección en la red local (la que escriben los teléfonos), el reloj, la escritura en disco y si tienes una clave de firma. `turnir serve` ahora muestra también la dirección real del ordenador.
- **Un jugador se va o es descalificado:** `turnir withdraw turneu.turnir „Nume”` (o **Retirar** junto a su nombre, en la pestaña Participantes). Sus partidas restantes se pierden por incomparecencia: el rival recibe el marcador ganador mínimo y el jugador retirado se queda en la clasificación con lo que haya jugado hasta entonces. La retirada entra en el registro y se reconstruye con `turnir verify`. No se puede deshacer desde el programa; si fue un error, usa la copia del archivo hecha antes (haz una antes de cada retirada). Si los dos rivales de una partida están retirados, el marcador lo pone el árbitro.
- **Indicios de abandono o de partida amañada:** `turnir audit turneu.turnir` lee las repeticiones guardadas y muestra las partidas en las que un jugador no pulsa nada, no dispara en absoluto, mantiene la misma pulsación o en las que los dos tienen entradas idénticas. Son indicios, no veredictos: las partidas sin repetición (marcador comunicado por personas) no se pueden examinar.
- **Qué ha cambiado entre dos archivos:** `turnir diff a.turnir b.turnir` muestra si un estado continúa al otro o dónde se separan las historias, y después los participantes y las partidas que difieren.
- **Temporada:** `turnir season --registry sezon.json t1.turnir t2.turnir …` verifica cada torneo reproduciendo las operaciones y lleva la valoración Glicko-2 de un torneo al siguiente; el archivo de registro guarda las valoraciones para la temporada siguiente.

## Cuando algo no funciona

- **Un teléfono no llega al servidor:** comprueba `--bind 0.0.0.0` y que el teléfono esté en la misma red; la dirección es la IP del portátil, con el puerto.
- **Dos jugadores no pueden conectarse directamente:** pasados unos segundos, la partida pasa sola por el relé del servidor.
- **Se confirmó un marcador equivocado:** **Reabrir**, mientras ninguna partida que dependa de él tenga resultado.
- **El participante ve una alarma roja sobre el registro o la clave:** su teléfono vio una historia distinta de la actual. Detente y acláralo delante de todos.
<!-- traducere: es=automat -->
