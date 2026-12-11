# DUEL-Bots in WebAssembly

Ein Bot kann in jeder Sprache geschrieben werden, die zu WebAssembly kompiliert. Die DUEL-Seite
lädt ihn unter „Schreib deinen eigenen Bot“ → „Gegen einen .wasm-Bot spielen…“.

## Der Vertrag

Das Modul darf keine Imports anfordern und muss Folgendes exportieren:

| Export | Signatur | Aufgabe |
| --- | --- | --- |
| `memory` | lineares Memory | die Seite schreibt den Zustand hinein |
| `state` | `() -> i32` | Adresse eines Bereichs von mindestens 1024 32-Bit-Ganzzahlen (auf 4 ausgerichtet) |
| `think` | `(n: i32, me: i32) -> i32` | erhält, wie viele Ganzzahlen geschrieben wurden und welcher Spieler du bist (0 oder 1); liefert die Tasten zurück |

Die Tasten sind eine Bitsumme: oben 1, unten 2, links 4, rechts 8, Feuer 16, Ausweichen 32.
„Oben“ bedeutet kleineres y. Der Schuss geht in Blickrichtung, also in die letzte Laufrichtung.

## Der Zustand (32-Bit-Ganzzahlen)

| Index | Inhalt |
| --- | --- |
| 0 | aktueller Frame |
| 1 | 1, wenn das Match beendet ist |
| 2 | der Gewinner (−1 im Spiel, 2 unentschieden) |
| 3–4 | Punktestand der beiden Spieler |
| 5 | verbleibende Frames der Pause zwischen den Runden (0 = es wird gespielt) |
| 6 | Frame der Runde |
| 7 | wie viele Runden gewonnen werden müssen |
| 8 | gespielte Runden |
| 9–16 | Spieler 0: x, y, Richtung x, Richtung y, Leben, Feuer-Cooldown, Ausweich-Cooldown, Ausweichen läuft |
| 17–24 | Spieler 1, genauso |
| 25 | aktive Mutationen (Bits) |
| 26 | wer in der Pause die Mutation wählt (2 = niemand) |
| 27 | Ereignisse des Frames |
| 28 | Anzahl der Hindernisse, gefolgt von je 4 Ganzzahlen für jedes (x0, y0, x1, y1) |
| nach den Hindernissen | Anzahl der Projektile, dann (x, y, Besitzer) für jedes |

Die Arena misst 16000 × 9000 Einheiten. Der Zustand wird bei 1024 Ganzzahlen abgeschnitten.

## Isolierung

- Der Bot läuft in einem eigenen Thread (Web Worker), in einem Modul ohne Imports: Er kann nichts im Browser aufrufen.
- Die Datei darf höchstens 1 MB groß sein, der Speicher des Moduls höchstens 16 MB.
- Antwortet `think` nicht innerhalb von 400 ms oder wirft einen Fehler, wird der Bot gestoppt und bleibt bis zum Ende des Matches stehen.
- Der Bot sieht den Zustand mit einem Frame Verzögerung (manchmal mehr), weil die Antwort aus einem anderen Thread kommt.

Das Replay eines Matches mit .wasm-Bot ist ein gewöhnliches Replay: Es speichert die Tasten, nicht den Bot, und lässt sich daher genauso überprüfen.

## In der Kommandozeile

Seit 0.9 führt `duel` .wasm-Bots mit einem eigenen Interpreter aus: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Jede Entscheidung hat ein Budget von 2 000 000 Instruktionen; ein Bot, der es überschreitet, bleibt bis zum Ende des Matches stehen. Das Ergebnis ist auf jedem Rechner dasselbe.
- Der Interpreter hat keine Gleitkommaarithmetik: Ein Bot, der sie benutzt, wird mit einer klaren Meldung gestoppt.
- Hier sieht der Bot den Zustand ohne Verzögerung; auf der Seite mit einem Frame Verzögerung. Derselbe Bot kann an beiden Orten etwas unterschiedlich spielen.

## Beispiel

`examples/bot-wasm` enthält einen in Rust geschriebenen Bot (`no_std`, kompiliert unter 600 Byte). Er wird mit `scripts/build-bot.sh` gebaut.

## Schwierigkeit über das Budget

In der Kommandozeile gibt `bot.wasm@N` (zum Beispiel `duel league 3 bot.wasm@4000 bot.wasm@200000`) dem Bot höchstens N Instruktionen pro Frame. Unterhalb des üblichen Budgets (2.000.000) stoppt eine Überschreitung den Bot nicht mehr: Er verliert nur diesen Frame und bleibt stehen. So wird derselbe Bot schwächer oder stärker, ohne dass eine Codezeile geändert wird, und `duel bot-hash` liefert für verschiedene Budgets unterschiedliche Fingerabdrücke.

<!-- traducere: de=automat -->
