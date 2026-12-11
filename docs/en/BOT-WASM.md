# DUEL bots in WebAssembly

A bot can be written in any language that compiles to WebAssembly. The DUEL page loads it from "Write your own bot" → "Play against a .wasm bot…".

## The contract

The module must not require any imports and must export:

| Export | Signature | Role |
| --- | --- | --- |
| `memory` | linear memory | the page writes the state into it |
| `state` | `() -> i32` | address of an area of at least 1024 32-bit integers (4-byte aligned) |
| `think` | `(n: i32, me: i32) -> i32` | receives how many integers were written and which player you are (0 or 1); returns the keys |

The keys are a sum of bits: up 1, down 2, left 4, right 8, fire 16, dodge 32.
"Up" means a smaller y. Shots go in the direction you are facing, that is, the last direction you moved.

## The state (32-bit integers)

| Index | Contents |
| --- | --- |
| 0 | current frame |
| 1 | 1 if the match is over |
| 2 | the winner (−1 while playing, 2 for a draw) |
| 3–4 | the two players' scores |
| 5 | frames left in the pause between rounds (0 = playing) |
| 6 | frame of the round |
| 7 | how many rounds must be won |
| 8 | rounds played |
| 9–16 | player 0: x, y, direction x, direction y, health, fire cooldown, dodge cooldown, dodge in progress |
| 17–24 | player 1, same layout |
| 25 | active mutations (bits) |
| 26 | who picks the mutation during the pause (2 = nobody) |
| 27 | the frame's events |
| 28 | number of obstacles, followed by 4 integers for each (x0, y0, x1, y1) |
| after the obstacles | number of projectiles, then (x, y, owner) for each |

The arena is 16000 × 9000 units. The state is cut off at 1024 integers.

## Isolation

- The bot runs in a separate thread (Web Worker), in a module with no imports: it cannot call anything in the browser.
- The file is at most 1 MB, and the module's memory at most 16 MB.
- If `think` does not answer within 400 ms or throws an error, the bot is stopped and stands still until the end of the match.
- The bot sees the state one frame late (sometimes more), because the answer comes from another thread.

The replay of a match with a .wasm bot is an ordinary replay: it keeps the keys, not the bot, so it is verified the same way.

## On the command line

Since 0.9, `duel` runs .wasm bots with its own interpreter: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Each decision has a budget of 2,000,000 instructions; a bot that exceeds it stands still until the end of the match. The result is the same on any machine.
- The interpreter has no floating-point arithmetic: a bot that uses it is stopped with a clear message.
- Here the bot sees the state with no delay; on the page, one frame late. The same bot may play slightly differently in the two places.

## Example

`examples/bot-wasm` contains a bot written in Rust (`no_std`, under 600 bytes compiled). It is built with `scripts/build-bot.sh`.

## Difficulty through budget

On the command line, `bot.wasm@N` (for example `duel league 3 bot.wasm@4000 bot.wasm@200000`) gives the bot at most N instructions per frame. Below the usual budget (2,000,000), going over no longer stops the bot: it only loses that frame and stands still. The same bot thus becomes weaker or stronger without changing a single line of code, and `duel bot-hash` gives different fingerprints for different budgets.
<!-- traducere: en=automat -->
