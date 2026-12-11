# Cum contribui

Mulțumim că vrei să ajuți. TURNIR și DUEL sunt software liber (Apache-2.0), scrise clean-room.

## Înainte de un pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI rulează exact aceste trei comenzi.

## Reguli

1. **Clean-room.** Implementezi doar din comportament documentat public, standarde și lucrări publicate. Nu aduci cod, texte de interfață, asset-uri sau formate din alte produse. Citește `PROVENANCE.md` și adaugă acolo sursa oricărui algoritm nou.
2. **Fără dependențe noi fără discuție.** Motorul (`turnir-core`) depinde doar de `serde`, iar `duel-core` de nimic. Deschide întâi o problemă dacă ai nevoie de altceva.
3. **Determinism în `duel-core`.** Fără virgulă mobilă, fără `HashMap` iterat, fără timp sau hazard din afară în simulare. Orice schimbare de reguli schimbă replay-urile: menționeaz-o în descriere.
4. **Teste.** Fiecare comportament nou vine cu un test derivat din specificație, nu din rezultatul altui program.
5. **Limba.** Mesajele pentru utilizator sunt în română; identificatorii din cod, în engleză.
6. **Compatibilitate.** Fișierele de turneu mai vechi trebuie să se deschidă în continuare: câmpurile noi primesc `#[serde(default)]`.

## Unde să începi

Vezi `docs/ISSUES.md` pentru zece probleme de pornire.
