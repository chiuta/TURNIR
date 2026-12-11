# Boty DUEL w WebAssembly

Bota można napisać w dowolnym języku, który kompiluje się do WebAssembly. Strona DUEL wczytuje go
przez „Scrie-ți propriul bot” → „Joacă contra unui bot .wasm…”.

## Kontrakt

Moduł nie może wymagać żadnego importu i musi eksportować:

| Export | Sygnatura | Rola |
| --- | --- | --- |
| `memory` | pamięć liniowa | strona zapisuje w niej stan |
| `state` | `() -> i32` | adres obszaru co najmniej 1024 liczb całkowitych 32-bitowych (wyrównany do 4) |
| `think` | `(n: i32, me: i32) -> i32` | dostaje liczbę zapisanych liczb i to, którym graczem jesteś (0 lub 1); zwraca klawisze |

Klawisze to suma bitów: góra 1, dół 2, lewo 4, prawo 8, ogień 16, unik 32.
„Góra” oznacza mniejsze y. Strzał leci w kierunku, w którym patrzysz, czyli w ostatnim kierunku ruchu.

## Stan (liczby całkowite 32-bitowe)

| Indeks | Zawartość |
| --- | --- |
| 0 | bieżąca klatka |
| 1 | 1, jeśli mecz się zakończył |
| 2 | zwycięzca (−1 w grze, 2 remis) |
| 3–4 | wynik obu graczy |
| 5 | pozostałe klatki przerwy między rundami (0 = gra trwa) |
| 6 | klatka rundy |
| 7 | ile rund trzeba wygrać |
| 8 | rozegrane rundy |
| 9–16 | gracz 0: x, y, kierunek x, kierunek y, życie, odnowienie ognia, odnowienie uniku, unik w toku |
| 17–24 | gracz 1, tak samo |
| 25 | aktywne mutacje (bity) |
| 26 | kto wybiera mutację w przerwie (2 = nikt) |
| 27 | zdarzenia klatki |
| 28 | liczba przeszkód, potem po 4 liczby dla każdej (x0, y0, x1, y1) |
| po przeszkodach | liczba pocisków, potem (x, y, właściciel) dla każdego |

Arena ma 16000 × 9000 jednostek. Stan jest obcinany do 1024 liczb całkowitych.

## Izolacja

- Bot działa w osobnym wątku (Web Worker), w module bez importów: nie może wywołać niczego z przeglądarki.
- Plik ma najwyżej 1 MB, a pamięć modułu najwyżej 16 MB.
- Jeśli `think` nie odpowie w 400 ms albo zgłosi błąd, bot zostaje zatrzymany i stoi w miejscu do końca meczu.
- Bot widzi stan z opóźnieniem jednej klatki (czasem większym), bo odpowiedź przychodzi z innego wątku.

Replay meczu z botem .wasm to zwykły replay: zachowuje klawisze, a nie bota, więc weryfikuje się tak samo.

## W wierszu poleceń

Od 0.9 `duel` uruchamia boty .wasm własnym interpreterem: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Każda decyzja ma budżet 2 000 000 instrukcji; bot, który go przekroczy, stoi w miejscu do końca meczu. Wynik jest taki sam na każdej maszynie.
- Interpreter nie ma arytmetyki zmiennoprzecinkowej: bot, który jej używa, zostaje zatrzymany z czytelnym komunikatem.
- Tutaj bot widzi stan bez opóźnienia; na stronie z opóźnieniem jednej klatki. Ten sam bot może więc grać w obu miejscach nieco inaczej.

## Przykład

`examples/bot-wasm` zawiera bota napisanego w Ruście (`no_std`, po kompilacji poniżej 600 bajtów). Buduje się go przez `scripts/build-bot.sh`.

## Trudność przez budżet

W wierszu poleceń `bot.wasm@N` (na przykład `duel league 3 bot.wasm@4000 bot.wasm@200000`) daje botowi co najwyżej N instrukcji na klatkę. Poniżej zwykłego budżetu (2.000.000) przekroczenie nie zatrzymuje już bota: traci tylko tę klatkę i stoi w miejscu. Ten sam bot staje się więc słabszy lub silniejszy bez zmiany ani jednej linii kodu, a `duel bot-hash` podaje różne odciski dla różnych budżetów.
<!-- traducere: pl=automat -->
