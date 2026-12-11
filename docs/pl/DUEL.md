# DUEL

Pojedynek 1 na 1 na arenie z przeszkodami. Każdy gracz ma w rundzie trzy życia, strzał i unik. Symulacja używa wyłącznie liczb całkowitych, więc te same dane wejściowe dają ten sam mecz na każdym urządzeniu. Stąd biorą się weryfikowalne powtórki.

## Sterowanie

| | Gracz A | Gracz B |
|---|---|---|
| Ruch | W A S D | strzałki |
| Strzał | F | K |
| Unik | G | L |

Na telefonie pojawiają się krzyżak kierunków i dwa przyciski. Gdy grasz sam przy komputerze, działają oba zestawy klawiszy.

## Tryby

- **Przeciwko botowi**, **dwóch graczy przy jednej klawiaturze**, **bot przeciwko botowi**.
- **W sieci:** jeden zakłada grę i dostaje kod pokoju, drugi wchodzi z nim. Połączenie jest bezpośrednie między przeglądarkami (WebRTC); jeśli się nie uda, mecz idzie przez przekaźnik serwera TURNIR. Netcode to rollback: twoja gra nie czeka na sieć.
- **Pojedynek z cieniem:** każdy nagrywa swoje nagranie, potem gra jedną część przeciwko nagraniu drugiego. Nie musicie być online w tym samym czasie.
- **Duży ekran:** gra działa na projektorze, telefony są padami.

## Powtórki

Po każdym meczu możesz pobrać plik `.tdr` albo pokazać go jako ciąg kodów QR. Po ponownym otwarciu powtórka jest symulowana od nowa i odrzucana, jeśli nie daje wyniku, który deklaruje. Z powtórki możesz:

- zobaczyć automatycznie znalezione kluczowe momenty;
- **przejąć sterowanie:** zatrzymujesz i grasz jedną ze stron od tej klatki, przeciwko zapisanym danym wejściowym drugiej;
- zagrać cały mecz przeciwko nagraniu jednego z graczy;
- wytrenować **ducha** (tabelę lub małą sieć), który naśladuje styl gracza.

## Zasady opcjonalne

Handicap (mniej żyć dla jednej strony), draft zasad (przegrany rundy wybiera mutację), cztery mutacje (szybkie pociski, szybki unik, zmieniona arena, szybki strzał) i przewaga remisu, używana w licytacji handicapu.

## Dostępność

- **Dźwięk:** przeciwnika i pociski słychać w stereo; wysokość dźwięku wskazuje położenie w pionie.
- **Na ślepo:** bez obrazu, tylko na słuch.
- **Komentator:** głosowy komentarz meczu (rumuński, angielski, węgierski), głosem przeglądarki.
- **Dotykowy:** jeden puls dla pocisku z lewej, dwa dla prawej, dłuższe, gdy jest blisko.

Żadna z tych funkcji nie została jeszcze wypróbowana przez graczy niewidomych ani głuchoniewidomych; to pierwsza propozycja.

## Boty

- **Skrypt:** lista reguł w postaci `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` opisuje język; strona ma edytor.
- **WebAssembly:** dowolny język kompilujący się do WASM. Kontrakt jest w [BOT-WASM.md](../BOT-WASM.md).

## Wiersz poleceń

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

UDP nie jest szyfrowany i nie uwierzytelnia przeciwnika: używaj go w zaufanej sieci.

<!-- traducere: pl=automat -->
