# Qué puedes verificar tú mismo

TURNIR está hecho para que no haga falta creer a nadie: ni al organizador, ni al servidor, ni a este documento.

| Afirmación | Cómo lo verificas | Qué no cubre |
|---|---|---|
| El marcador de una partida de DUEL es el que se jugó | `duel verify meci.tdr`, o abres la repetición en la página del juego; el archivo tiene el botón **Verificar de nuevo todo el torneo** | No prueba quién sujetó el mando |
| El registro de arbitraje no se ha reescrito | `turnir verify cupa.json`; los teléfonos de los participantes comparan solos la huella | Un registro sin firmar puede rehacerse de principio a fin por quien tenga el archivo |
| El registro es del organizador | `turnir verify cupa.json --pubkey <cheia anunțată>` | La clave debe anunciarse por un canal distinto del archivo |
| El cuadro se deriva de lo ocurrido | `turnir verify` rehace el torneo a partir de las operaciones y lo compara | La verificación existe solo en la línea de comandos, no en el archivo |
| El sorteo no fue amañado | `turnir verify` recalcula el orden a partir de las palabras reveladas | Quien no revela su palabra puede quedar fuera, a la vista de todos |
| El fantasma del ausente jugó limpio | El servidor compara cada fotograma con el modelo guardado en el archivo | El fantasma es tan bueno como las repeticiones de las que aprendió |
| Se respetó la subasta de hándicap | La repetición lleva las reglas; el servidor rechaza la que se jugó de otro modo | — |
| Un pronóstico no se cambió después de la partida | La huella entregada antes debe corresponder a la revelación | Los nombres no son cuentas: el primero que llega se lo queda |
| Una liga de bots es la publicada | `duel league … --expect <amprentă>` | — |
| Un resultado de torneo de bolsillo es real | La página verifica las firmas Ed25519 de ambos rivales | Quien pierde los datos de su navegador pierde su clave |

## Lo que nadie ha verificado

- Un torneo con personas y teléfonos reales.
- El relé de partida entre dos redes distintas.
- La implementación de Ed25519 por un auditor.
- El comando `keygen` en Windows (compila, no se ha ejecutado).
- El sonido, el locutor y las vibraciones, con jugadores que los necesitan.

Los problemas abiertos están en [ISSUES.md](../ISSUES.md).
<!-- traducere: es=automat -->
