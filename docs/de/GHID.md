# Der Leitfaden für Veranstalter

Vom leeren Laptop bis zum Turnierarchiv. Alles Folgende funktioniert ohne Internet, in einem lokalen Netzwerk.

## 1. Installation

Lade die Binärdateien für dein System von der Releases-Seite des Repositorys herunter oder kompiliere selbst:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Das Turnier anlegen

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formate: `single`, `double`, `rr` (jeder gegen jeden), `swiss`, `groups` (Gruppen, danach Play-offs). Bei einem anderen Spiel als DUEL melden die Teilnehmer die Ergebnisse; bei DUEL kommt das Ergebnis aus dem Replay.

Optional ein Signaturschlüssel für das Schiedsrichterprotokoll:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Den Server starten

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adresse | Für wen |
|---|---|
| `/?token=…` | Schiedsrichter: Matches, Teilnehmer, Spielplan, Übertragung, Protokoll |
| `/joc` | Teilnehmer, mit dem persönlichen Code (du siehst ihn auf der Schiedsrichterseite) |
| `/pronostic` | Zuschauer: verbindliche Tipps |
| `/pagina` | öffentliche Turnierseite |
| `/overlay?view=…` | Quellen für OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | das Spiel |
| `/buzunar` | das Taschenturnier (hat nichts mit dem Turnier auf dem Server zu tun) |
| `/arhiva` | das Turnier in einer einzigen HTML-Datei |

Der Server hat kein HTTPS. Nutze ihn im Netzwerk der Halle, nicht im Internet.

## 4. Die Auslosung

Sobald ein Teilnehmer `/joc` mit seinem Code öffnet, hinterlegt das Telefon von selbst ein geheimes Wort als Fingerabdruck. Wenn alle drin sind:

1. Auf der Schiedsrichterseite drückst du bei **Teilnehmer** auf **Abgaben schließen**. Die Telefone decken ihre Wörter von selbst auf.
2. Du drückst auf **Auslosung anwenden**. Die Setzplätze ergeben sich aus allen Wörtern; nicht einmal du kannst die Reihenfolge wählen.
3. Du drückst auf **Turnier starten**.

Wenn jemand die Seite nicht mehr öffnet, macht **Ohne die Fehlenden anwenden** die Auslosung aus den aufgedeckten Wörtern. Wenn du keine Auslosung willst, startest du das Turnier direkt, bevor du die Abgaben schließt.

## 5. Die Matches

- **DUEL:** Jeder Teilnehmer klickt auf der eigenen Seite auf den Match-Link. Einer hostet, der andere tritt mit dem Raumcode bei. Am Ende geht das Replay von selbst ans Turnier; der Server simuliert es neu und ermittelt das Ergebnis.
- **Anderes Spiel:** Jede Seite schreibt das Ergebnis. Es wird offiziell, wenn die Meldungen übereinstimmen; weichen sie ab, gerät das Match in den Streit und du entscheidest.
- **Jemand fehlt** (Gruppen oder Schweizer System, DUEL): Du drückst auf der Match-Karte auf **X fehlt**. Der Gegner spielt gegen den Geist von X. Das klappt nur, wenn X im Turnier schon mindestens ein Match gespielt hat.
- **Handicap-Auktion:** Jeder der beiden kann sie auf seiner Seite vorschlagen. Nachdem beide geboten haben, gelten für das Match die Regeln, die sich aus den Geboten ergeben, und der Server nimmt kein andersartiges Replay mehr an. **Auktion abbrechen** löscht sie.
- **Jury:** Mit `--jury N` beim Anlegen des Turniers wird ein Replay erst zum Ergebnis, wenn N andere Teilnehmer es auf ihren Telefonen neu simuliert haben.

## 6. Spielplan

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` setzt in jeder Runde die am besten Ausgeruhten zuerst. `schedule-check` zeigt die Konflikte und die kürzeste Pause zwischen zwei Matches desselben Teilnehmers.

## 7. Übertragung

Jedes `overlay?view=…` ist eine Browserquelle für OBS mit transparentem Hintergrund. Unter **Übertragung** wählst du das angezeigte Match; **Das wichtigste Match zeigen** wählt das, dessen Ergebnis die Titelchancen am stärksten verschiebt. Für ein DUEL-Match auf dem Beamer, mit den Telefonen als Controllern, öffnest du den Link **Große Leinwand** auf derselben Seite.

## 8. Zum Schluss

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Das Archiv ist eine einzige HTML-Datei mit dem Turnierbaum, dem Protokoll, dem Spiel und allen Replays; jeder, der sie öffnet, kann jedes Match neu simulieren. Siehe auch [VERIFICARE.md](VERIFICARE.md).

## 9. Rückzüge, Hinweise und Saisons

- **Solange `turnir serve` läuft:** Terminalbefehle, die in die Turnierdatei schreiben, verweigern den Dienst; halte den Server an oder nutze die Schiedsrichterseite. Ändert sich die Datei trotzdem auf der Platte (Kopie, Bearbeitung), liest der Server sie neu ein und lehnt die Aktion ab, damit du sie wiederholen kannst.
- **Vor der Veranstaltung:** `turnir doctor` prüft den Port, die Adresse im lokalen Netzwerk (die, die die Telefone eintippen), die Uhr, das Schreiben auf die Platte und ob du einen Signierschlüssel hast. `turnir serve` zeigt jetzt auch die echte Adresse des Rechners an.
- **Ein Spieler geht oder wird disqualifiziert:** `turnir withdraw turneu.turnir „Nume”` (oder **Zurückziehen** neben seinem Namen, im Tab Teilnehmer). Seine übrigen Matches gehen am grünen Tisch verloren: Der Gegner bekommt das knappste Siegergebnis, und der zurückgezogene Spieler bleibt mit dem bisher Gespielten in der Rangliste. Der Rückzug kommt ins Protokoll und wird bei `turnir verify` neu aufgebaut. Er lässt sich im Programm nicht rückgängig machen; war es ein Fehler, nimm die vorher gemachte Kopie der Datei (mach vor jedem Rückzug eine). Sind beide Gegner eines Matches zurückgezogen, trägt der Schiedsrichter das Ergebnis ein.
- **Hinweise auf Aufgabe oder abgesprochenes Match:** `turnir audit turneu.turnir` liest die gespeicherten Replays und zeigt Matches, in denen ein Spieler nichts drückt, gar nicht schießt, dieselbe Taste gedrückt hält oder in denen beide identische Eingaben haben. Das sind Hinweise, keine Urteile: Matches ohne Replay (von Menschen gemeldetes Ergebnis) lassen sich nicht prüfen.
- **Was sich zwischen zwei Dateien geändert hat:** `turnir diff a.turnir b.turnir` zeigt, ob der eine Stand den anderen fortsetzt oder wo die Verläufe auseinandergehen, danach die Teilnehmer und Matches, die sich unterscheiden.
- **Saison:** `turnir season --registry sezon.json t1.turnir t2.turnir …` prüft jedes Turnier durch erneutes Abspielen der Operationen und trägt die Glicko-2-Wertung von einem Turnier ins nächste; die Registerdatei bewahrt die Wertungen für die nächste Saison auf.

## Wenn etwas nicht klappt

- **Ein Telefon erreicht den Server nicht:** Prüfe `--bind 0.0.0.0` und ob das Telefon im selben Netzwerk ist; die Adresse ist die IP des Laptops, mit dem Port.
- **Zwei Spieler können sich nicht direkt verbinden:** Nach einigen Sekunden läuft das Match von selbst über das Relay des Servers.
- **Ein falsches Ergebnis wurde bestätigt:** **Wieder öffnen**, solange kein Match, das davon abhängt, ein Ergebnis hat.
- **Der Teilnehmer sieht einen roten Alarm zu Protokoll oder Schlüssel:** Sein Telefon hat eine andere Geschichte gesehen als die jetzige. Halte an und kläre es vor allen.
<!-- traducere: de=automat -->
