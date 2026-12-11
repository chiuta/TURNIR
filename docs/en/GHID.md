# Organiser's guide

From an empty laptop to the tournament archive. Everything below works offline, on a local network.

## 1. Installation

Download the binaries for your system from the repository's releases page, or build them:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Create the tournament

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formats: `single`, `double`, `rr` (round robin), `swiss`, `groups` (groups, then play-offs). For a game other than DUEL, the participants report the scores; for DUEL, the score comes from the replay.

Optionally, a signing key for the referee log:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Start the server

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Address | Who it is for |
|---|---|
| `/?token=…` | referee: matches, participants, schedule, broadcast, log |
| `/joc` | participants, with their personal code (you can see it on the referee page) |
| `/pronostic` | spectators: committed predictions |
| `/pagina` | the tournament's public page |
| `/overlay?view=…` | sources for OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | the game |
| `/buzunar` | the pocket tournament (not connected to the tournament on the server) |
| `/arhiva` | the tournament as a single HTML file |

The server has no HTTPS. Use it on the venue's network, not on the internet.

## 4. The draw

When a participant opens `/joc` with their code, their phone submits a secret word on its own, as a fingerprint. Once everyone is in:

1. On the referee page, under **Participants**, press **Close submissions**. The phones reveal their words on their own.
2. Press **Apply the draw**. The seeds come out of all the words together; not even you can choose the order.
3. Press **Start the tournament**.

If someone never opens the page again, **Apply without the missing ones** makes the draw from the words that were revealed. If you do not want a draw, start the tournament directly, before closing submissions.

## 5. The matches

- **DUEL:** each participant taps the match link on their page. One hosts, the other joins with the room code. At the end, the replay is sent to the tournament on its own; the server re-simulates it and works out the score.
- **Another game:** each side enters the score. It becomes official when the reports match; if they differ, the match goes into dispute and you decide.
- **Someone is absent** (groups or Swiss, DUEL): press **X is absent** on the match card. The opponent plays against X's ghost. This only works if X has already played at least one match in the tournament.
- **Handicap auction:** either of the two can propose it from their page. Once both have submitted, the match rules are the ones that come out of the bids, and the server will not accept a replay played any other way. **Cancel the auction** deletes it.
- **Jury:** with `--jury N` when creating the tournament, a replay becomes a score only after N other participants have re-simulated it on their phones.

## 6. Schedule

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` puts the best-rested participants first in each round. `schedule-check` shows the conflicts and the shortest break between two matches of the same participant.

## 7. Broadcast

Each `overlay?view=…` is a browser source for OBS, with a transparent background. Under **Broadcast** you choose the match shown; **Show the match that matters most** picks the one whose result shifts the title odds the most. For a DUEL match played on a projector, with phones as controllers, open the **Big screen** link on the same page.

## 8. At the end

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

The archive is a single HTML file with the bracket, the log, the game and all the replays; anyone who opens it can re-simulate every match. See also [VERIFICARE.md](VERIFICARE.md).

## When something goes wrong

- **A phone cannot reach the server:** check `--bind 0.0.0.0` and that the phone is on the same network; the address is the laptop's IP, with the port.
- **Two players cannot connect directly:** after a few seconds, the match switches to the server's relay on its own.
- **A wrong score was confirmed:** **Reopen**, as long as no match that depends on it has a result.
- **A participant sees a red alert about the log or the key:** their phone has seen a different history from the current one. Stop and sort it out in front of everyone.

<!-- traducere: en=automat -->
