# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

**E-sports tournaments where nothing is taken on trust.**

TURNIR runs tournaments for the games you already play: sign-ups, brackets, scores confirmed by both sides, standings, ratings and broadcast overlays. With DUEL, its own one-on-one game, every score is recomputed from the replay, on any phone. Clean-room implementation in Rust, no accounts, no game servers. Licence: Apache-2.0.

![DUEL](site/img/duel.png)

## What you can check yourself

- A match score: the replay is re-simulated
- The referee log: hash-chained and signed with Ed25519
- The bracket: rebuilt from the recorded operations
- The draw: made from the secret words of all participants
- An absent player: played by a ghost checked frame by frame
- Spectator predictions: committed before the match, scored with the Brier score

## Quick start

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
```

## Limits

It has not yet been used at a tournament with real people and phones. The server has no HTTPS and is meant for a local network. The full documentation, measurements and known limits are in Romanian in the main README.

- [Presentation page](https://chiuta.github.io/TURNIR/)
- [Organiser's guide](docs/GHID.md)
- [Full README (Romanian)](README.md)
