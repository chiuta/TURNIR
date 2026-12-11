# Fourteen starter issues

Each title below becomes an issue on GitHub (the script `scripts/publish.sh` creates them).

1. **A real tournament** — run a small tournament with TURNIR and note everything that went wrong; the project has not yet been used outside tests.
2. **The relay, tried across networks** — it works on the same machine; a real test and a latency measurement are missing. A relay over WebSocket would be faster.
3. **The shadow duel, balanced** — even the live shadow does not win games; try a time-based score or a ghost learned from several tapes.
4. **Sound, tried by blind players** — the mapping from state to sound is a first proposal that nobody has listened to.
5. **A stronger neural ghost without the bot** — the caution threshold makes it win, but part of its strength comes from the standard bot.
6. **Floating point in the WebAssembly interpreter** — bots that use f32/f64 cannot run on the command line.
7. **Audit for Ed25519** — the code has no secret-dependent branches, but it is not audited; the Windows build of `keygen` has not been run.
8. **Translations reviewed by native speakers** — the in-match messages, confirmation dialogs and server errors; the rest of the national minority languages; Hungarian reviewed by a native speaker.
9. **The informational Swiss: keep or remove?** — four weightings tried, no measured advantage.
10. **The QR scanner, tried with real phones** — it was tested only on generated images and with a simulated camera.
11. **Ghosts that defend something** — at the throne, a ghost learned from 1–3 matches lost all four challenges; try the cautious neural ghost and more training matches.
12. **Fair schedule, rethought** — the "most rested first" rule helps only with 5 participants and hurts with 7; look for an ordering that provably reduces the rest gap.
13. **The pocket tournament, taken to the end** — reading codes with the camera, formats other than round-robin, DUEL replays attached to results, a command-line verifier.
14. **The announcer and vibrations, tried by people** — the tactile patterns and lines were checked only as data; a test with blind or deafblind players is missing.
<!-- traducere: en=automat -->
