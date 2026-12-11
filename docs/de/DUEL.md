# DUEL

Ein 1-gegen-1-Duell in einer Arena mit Hindernissen. Jeder Spieler hat pro Runde drei Leben, einen Schuss und ein Ausweichen. Die Simulation benutzt nur ganze Zahlen, also ergeben dieselben Eingaben auf jedem Gerät dasselbe Match. Daher kommen die überprüfbaren Replays.

## Steuerung

| | Spieler A | Spieler B |
|---|---|---|
| Bewegung | W A S D | Pfeiltasten |
| Feuer | F | K |
| Ausweichen | G | L |

Auf dem Telefon erscheinen ein Richtungskreuz und zwei Tasten. Allein am Computer funktionieren beide Tastensets.

## Modi

- **Gegen den Bot**, **zwei Spieler an derselben Tastatur**, **Bot gegen Bot**.
- **Im Netzwerk:** Einer hostet und bekommt einen Raumcode, der andere tritt damit bei. Die Verbindung ist direkt zwischen den Browsern (WebRTC); klappt das nicht, läuft das Match über das Relay des TURNIR-Servers. Der Netcode ist Rollback: Dein Spiel wartet nicht auf das Netzwerk.
- **Schattenduell:** Jeder nimmt ein Band auf und spielt dann einen Durchgang gegen das Band des anderen. Ihr müsst nicht gleichzeitig online sein.
- **Große Leinwand:** Das Spiel läuft auf dem Beamer, die Telefone sind Controller.

## Replays

Nach jedem Match kannst du eine `.tdr`-Datei herunterladen oder sie als Folge von QR-Codes zeigen. Beim erneuten Öffnen wird das Replay neu simuliert und abgelehnt, wenn es nicht das Ergebnis liefert, das es behauptet. Aus einem Replay kannst du:

- die automatisch gefundenen Schlüsselmomente ansehen;
- **die Kontrolle übernehmen:** Du pausierst und spielst ab diesem Frame selbst eine der Seiten, gegen die aufgezeichneten Eingaben der anderen;
- das ganze Match gegen das Band eines der Spieler spielen;
- einen **Geist** (Tabelle oder kleines Netz) trainieren, der den Stil eines Spielers nachahmt.

## Optionale Regeln

Handicap (weniger Leben für eine Seite), Regel-Draft (der Verlierer der Runde wählt eine Mutation), vier Mutationen (schnelle Geschosse, schnelles Ausweichen, veränderte Arena, schnelles Feuer) und der Vorteil des Gleichstarken, den die Handicap-Auktion verwendet.

## Barrierefreiheit

- **Ton:** Gegner und Geschosse sind in Stereo zu hören; die Tonhöhe zeigt die Position in der Vertikalen.
- **Blind:** ohne Bild, nur nach Gehör.
- **Kommentator:** gesprochener Matchkommentar (Rumänisch, Englisch, Ungarisch), mit der Stimme des Browsers.
- **Haptik:** ein Puls für ein Geschoss von links, zwei für rechts, länger, wenn es nah ist.

Keine dieser Funktionen wurde bisher von blinden oder taubblinden Spielern ausprobiert; sie sind ein erster Vorschlag.

## Bots

- **Skript:** eine Liste von Regeln der Form `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` beschreibt die Sprache; die Seite hat einen Editor.
- **WebAssembly:** jede Sprache, die nach WASM kompiliert. Der Vertrag steht in [BOT-WASM.md](../BOT-WASM.md).

## Kommandozeile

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

UDP ist nicht verschlüsselt und authentifiziert den Gegner nicht: Nutze es in einem vertrauenswürdigen Netzwerk.
<!-- traducere: de=automat -->
