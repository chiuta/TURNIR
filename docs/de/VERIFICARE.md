# Was du selbst überprüfen kannst

TURNIR ist so gebaut, dass du niemandem glauben musst: weder dem Veranstalter noch dem Server noch diesem Dokument.

| Behauptung | So prüfst du | Was es nicht abdeckt |
|---|---|---|
| Das Ergebnis eines DUEL-Matches ist das gespielte | `duel verify meci.tdr`, oder du öffnest das Replay auf der Spielseite; das Archiv hat die Schaltfläche **Das ganze Turnier erneut prüfen** | Es beweist nicht, wer den Controller gehalten hat |
| Das Schiedsrichterprotokoll wurde nicht umgeschrieben | `turnir verify cupa.json`; die Telefone der Teilnehmer vergleichen den Fingerabdruck selbst | Ein unsigniertes Protokoll kann von jedem, der die Datei hat, komplett neu gebaut werden |
| Das Protokoll stammt vom Veranstalter | `turnir verify cupa.json --pubkey <cheia anunțată>` | Der Schlüssel muss auf anderem Weg bekannt gegeben werden als über die Datei |
| Der Turnierbaum folgt aus dem, was geschehen ist | `turnir verify` baut das Turnier aus den Operationen neu auf und vergleicht es | Die Prüfung gibt es nur auf der Kommandozeile, nicht im Archiv |
| Die Auslosung wurde nicht manipuliert | `turnir verify` berechnet die Reihenfolge aus den aufgedeckten Wörtern neu | Wer sein Wort nicht aufdeckt, kann sichtbar ausgeschlossen werden |
| Der Geist des Abwesenden hat ehrlich gespielt | Der Server vergleicht jeden Frame mit dem in der Datei gespeicherten Modell | Der Geist ist nur so gut wie die Replays, aus denen er gelernt hat |
| Die Handicap-Auktion wurde eingehalten | Das Replay trägt die Regeln; der Server lehnt ein anders gespieltes ab | — |
| Ein Tipp wurde nach dem Match nicht geändert | Der vorher hinterlegte Fingerabdruck muss zur Aufdeckung passen | Namen sind keine Konten: Wer zuerst kommt, nimmt ihn |
| Eine Bot-Liga ist die veröffentlichte | `duel league … --expect <amprentă>` | — |
| Ein Ergebnis aus einem Taschenturnier ist echt | Die Seite prüft die Ed25519-Signaturen beider Gegner | Wer seine Browserdaten verliert, verliert seinen Schlüssel |

## Was niemand überprüft hat

- Ein Turnier mit echten Menschen und Telefonen.
- Das Match-Relay zwischen zwei verschiedenen Netzwerken.
- Die Ed25519-Implementierung durch einen Auditor.
- Der Befehl `keygen` unter Windows (kompiliert, wurde nicht ausgeführt).
- Ton, Kommentator und Vibrationen, mit Spielern, die sie brauchen.

Die offenen Probleme stehen in [ISSUES.md](../ISSUES.md).
<!-- traducere: de=automat -->
