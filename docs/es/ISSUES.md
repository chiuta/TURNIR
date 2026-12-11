# Catorce problemas de arranque

Cada título de abajo se convierte en un issue en GitHub (el script `scripts/publish.sh` los crea).

1. **Un torneo real** — organiza un torneo pequeño con TURNIR y anota todo lo que no funcionó; el proyecto aún no se ha usado fuera de las pruebas.
2. **El relé, probado entre redes** — funciona en la misma máquina; falta una prueba real y una medición de la latencia. Un relé por WebSocket sería más rápido.
3. **El duelo con la sombra, equilibrado** — ni siquiera la sombra viva gana partidas; habría que probar una puntuación por tiempo o un fantasma aprendido de varias cintas.
4. **El sonido, probado por jugadores ciegos** — la asignación del estado al sonido es una primera propuesta que nadie ha escuchado.
5. **Un fantasma neuronal más fuerte sin bot** — el umbral de prudencia lo hace ganar, pero parte de su fuerza viene del bot estándar.
6. **Coma flotante en el intérprete WebAssembly** — los bots que usan f32/f64 no pueden ejecutarse en la línea de comandos.
7. **Auditoría de Ed25519** — el código no tiene ramas dependientes del secreto, pero no está auditado; la variante de Windows de `keygen` no se ha ejecutado.
8. **Traducciones revisadas por hablantes nativos** — los mensajes durante el partido, las ventanas de confirmación y los errores del servidor; el resto de las lenguas de las minorías nacionales; el húngaro revisado por un hablante nativo.
9. **El suizo informacional: ¿conservarlo o quitarlo?** — cuatro ponderaciones probadas, ninguna ventaja medida.
10. **El escáner QR, probado con teléfonos reales** — solo se ha probado con imágenes generadas y con una cámara simulada.
11. **Fantasmas que defienden algo** — en el trono, un fantasma aprendido de 1–3 partidos perdió los cuatro desafíos; habría que probar el fantasma neuronal prudente y más partidos de entrenamiento.
12. **Calendario equitativo, replanteado** — la regla «los más descansados primero» solo ayuda con 5 participantes y perjudica con 7; hay que buscar un orden que reduzca de forma demostrable la diferencia de descanso.
13. **El torneo de bolsillo, llevado hasta el final** — lectura de códigos con la cámara, formatos distintos de todos contra todos, repeticiones DUEL adjuntas a los resultados, un verificador en la línea de comandos.
14. **El locutor y las vibraciones, probados por personas** — los patrones táctiles y las frases solo se han verificado como datos; falta una prueba con jugadores ciegos o con sordoceguera.
<!-- traducere: es=automat -->
