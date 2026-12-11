# What you can check yourself

TURNIR is built so that you do not have to trust anyone: not the organiser, not the server, not this document.

| Claim | How to check | What it does not cover |
|---|---|---|
| A DUEL match's score is the one that was played | `duel verify meci.tdr`, or open the replay in the game page; the archive has a **Re-verify the whole tournament** button | It does not prove who held the controller |
| The referee log has not been rewritten | `turnir verify cupa.json`; the participants' phones compare the fingerprint on their own | An unsigned log can be rebuilt from start to finish by whoever has the file |
| The log belongs to the organiser | `turnir verify cupa.json --pubkey <cheia anunțată>` | The key must be announced through a channel other than the file |
| The bracket follows from what happened | `turnir verify` rebuilds the tournament from the operations and compares it | The check exists only on the command line, not in the archive |
| The draw was not rigged | `turnir verify` recomputes the order from the revealed words | Anyone who does not reveal their word can be left out, in plain sight |
| The absentee's ghost played fairly | The server compares every frame with the model kept in the file | The ghost is only as good as the replays it learned from |
| The handicap auction was respected | The replay carries the rules; the server refuses one played any other way | — |
| A prediction was not changed after the match | The fingerprint submitted beforehand must match the reveal | Names are not accounts: first come, first served |
| A bot league is the one that was published | `duel league … --expect <amprentă>` | — |
| A pocket tournament result is real | The page checks the Ed25519 signatures of both opponents | Whoever loses their browser data loses their key |

## What nobody has verified

- A tournament with real people and real phones.
- The match relay between two different networks.
- The Ed25519 implementation, by an auditor.
- The `keygen` command on Windows (it compiles, but has not been run).
- The sound, the announcer and the vibrations, with players who need them.

Open issues are in [ISSUES.md](../ISSUES.md).

<!-- traducere: en=automat -->
