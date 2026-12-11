# DUEL

A 1v1 duel in an arena with obstacles. Each player has three lives per round, a shot and a dash. The simulation uses only integers, so the same inputs give the same match on any device. That is what makes the replays verifiable.

## Controls

| | Player A | Player B |
|---|---|---|
| Movement | W A S D | arrow keys |
| Fire | F | K |
| Dash | G | L |

On a phone you get a direction pad and two buttons. If you are alone at the computer, both sets of keys work.

## Modes

- **Against the bot**, **two players on the same keyboard**, **bot against bot**.
- **Over the network:** one player hosts and gets a room code, the other joins with it. The link is direct between the browsers (WebRTC); if that fails, the match goes through the TURNIR server's relay. The netcode is rollback: your game does not wait for the network.
- **Shadow duel:** each player records a tape, then plays one leg against the other's tape. You do not need to be connected at the same time.
- **Big screen:** the game runs on a projector, and the phones are the controllers.

## Replays

After any match you can download a `.tdr` file or show it as a series of QR codes. When it is opened again, the replay is re-simulated and rejected if it does not give the result it claims. From a replay you can:

- see the key moments, found automatically;
- **take control:** pause and play one of the sides from that frame, against the other side's recorded inputs;
- play the whole match against one of the players' tapes;
- train a **ghost** (a table or a small network) that imitates a player's style.

## Optional rules

Handicap (fewer lives for one side), rule draft (the round's loser picks a mutation), four mutations (fast projectiles, quick dash, changed arena, rapid fire) and the equal-footing advantage, used by the handicap auction.

## Accessibility

- **Sound:** the opponent and the projectiles are heard in stereo; the pitch of the sound shows the vertical position.
- **Blind:** no picture, by ear only.
- **Announcer:** spoken commentary of the match (Romanian, English, Hungarian), using the browser's voice.
- **Haptic:** one pulse for a projectile on the left, two for the right, longer when it is close.

None of these has yet been tried by blind or deafblind players; they are a first proposal.

## Bots

- **Script:** a list of rules of the form `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` describes the language; the page has an editor.
- **WebAssembly:** any language that compiles to WASM. The contract is in [BOT-WASM.md](../BOT-WASM.md).

## Command line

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

UDP is not encrypted and does not authenticate the opponent: use it on a trusted network.

<!-- traducere: en=automat -->
