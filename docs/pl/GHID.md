# Przewodnik organizatora

Od pustego laptopa do archiwum turnieju. Wszystko poniżej działa bez internetu, w sieci lokalnej.

## 1. Instalacja

Pobierz pliki binarne dla swojego systemu ze strony wydań repozytorium albo skompiluj:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Tworzysz turniej

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formaty: `single`, `double`, `rr` (każdy z każdym), `swiss`, `groups` (grupy, potem play-offy). W grze innej niż DUEL wyniki zgłaszają uczestnicy; w DUEL wynik pochodzi z powtórki.

Opcjonalnie klucz podpisujący dziennik sędziowski:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Uruchamiasz serwer

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adres | Dla kogo |
|---|---|
| `/?token=…` | sędzia: mecze, uczestnicy, harmonogram, transmisja, dziennik |
| `/joc` | uczestnicy, z osobistym kodem (widzisz go na stronie sędziego) |
| `/pronostic` | widzowie: złożone typy |
| `/pagina` | publiczna strona turnieju |
| `/overlay?view=…` | źródła dla OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | gra |
| `/buzunar` | turniej kieszonkowy (nie jest powiązany z turniejem na serwerze) |
| `/arhiva` | turniej w jednym pliku HTML |

Serwer nie ma HTTPS. Używaj go w sieci sali, nie w internecie.

## 4. Losowanie

Gdy uczestnik otwiera `/joc` ze swoim kodem, telefon sam składa tajne słowo, w postaci odcisku. Gdy wejdą wszyscy:

1. Na stronie sędziego, w zakładce **Uczestnicy**, naciskasz **Zamknij zgłoszenia**. Telefony same ujawniają swoje słowa.
2. Naciskasz **Zastosuj losowanie**. Rozstawieni wychodzą ze wszystkich słów; nawet ty nie możesz wybrać kolejności.
3. Naciskasz **Rozpocznij turniej**.

Jeśli ktoś nie otworzy już strony, **Zastosuj bez nieobecnych** robi losowanie z ujawnionych słów. Jeśli nie chcesz losowania, rozpoczynasz turniej od razu, przed zamknięciem zgłoszeń.

## 5. Mecze

- **DUEL:** każdy uczestnik klika link do meczu na swojej stronie. Jeden zakłada grę, drugi wchodzi z kodem pokoju. Na koniec powtórka sama trafia do turnieju; serwer symuluje ją ponownie i wyciąga wynik.
- **Inna gra:** każda strona wpisuje wynik. Staje się oficjalny, gdy zgłoszenia się zgadzają; jeśli się różnią, mecz trafia do sporu i ty decydujesz.
- **Ktoś jest nieobecny** (grupy lub system szwajcarski, DUEL): naciskasz **X jest nieobecny** na karcie meczu. Przeciwnik gra z duchem gracza X. Działa tylko wtedy, gdy X ma już rozegrany w turnieju co najmniej jeden mecz.
- **Licytacja handicapu:** każdy z dwojga może ją zaproponować ze swojej strony. Gdy obaj złożą oferty, zasady meczu są takie, jakie wynikły z ofert, a serwer nie przyjmie już powtórki innego rodzaju. **Anuluj licytację** ją usuwa.
- **Jury:** z `--jury N` przy tworzeniu turnieju powtórka staje się wynikiem dopiero wtedy, gdy N innych uczestników zasymulowało ją ponownie na swoich telefonach.

## 6. Harmonogram

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` stawia na początku każdego etapu najbardziej wypoczętych. `schedule-check` pokazuje konflikty i najkrótszą przerwę między dwoma meczami tego samego uczestnika.

## 7. Transmisja

Każdy `overlay?view=…` to źródło przeglądarkowe dla OBS, z przezroczystym tłem. W zakładce **Transmisja** wybierasz wyświetlany mecz; **Pokaż mecz, który waży najwięcej** wybiera ten, którego wynik najbardziej zmienia szanse na tytuł. Dla meczu DUEL granego na projektorze, z telefonami jako padami, otwierasz link **Duży ekran** z tej samej strony.

## 8. Na koniec

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Archiwum to jeden plik HTML z drabinką, dziennikiem, grą i wszystkimi powtórkami; każdy, kto je otworzy, może ponownie zasymulować każdy mecz. Zobacz też [VERIFICARE.md](VERIFICARE.md).

## 9. Wycofania, wskazówki i sezony

- **Gdy działa `turnir serve`:** polecenia z terminala, które zapisują do pliku turnieju, odmawiają działania; zatrzymaj serwer albo użyj strony sędziego. Jeśli plik mimo to zmieni się na dysku (kopia, edycja), serwer wczytuje go ponownie i odrzuca działanie, żeby można było je powtórzyć.
- **Przed wydarzeniem:** `turnir doctor` sprawdza port, adres w sieci lokalnej (ten, który wpisują telefony), zegar, zapis na dysk i to, czy masz klucz podpisu. `turnir serve` wyświetla teraz także prawdziwy adres komputera.
- **Gracz odchodzi lub zostaje zdyskwalifikowany:** `turnir withdraw turneu.turnir „Nume”` (albo **Wycofaj** obok jego nazwiska, w zakładce Uczestnicy). Jego pozostałe mecze kończą się walkowerem: przeciwnik dostaje minimalny zwycięski wynik, a wycofany gracz zostaje w tabeli z tym, co do tej pory rozegrał. Wycofanie trafia do dziennika i jest odtwarzane przy `turnir verify`. Nie można go cofnąć z poziomu programu; jeśli to pomyłka, użyj kopii pliku zrobionej wcześniej (rób kopię przed każdym wycofaniem). Jeśli wycofani są obaj przeciwnicy meczu, wynik wpisuje sędzia.
- **Wskazówki o poddaniu lub ustawionym meczu:** `turnir audit turneu.turnir` czyta zachowane powtórki i pokazuje mecze, w których gracz niczego nie naciska, w ogóle nie strzela, trzyma to samo wciśnięcie albo w których obaj mają identyczne wejścia. To wskazówki, nie wyroki: meczów bez powtórki (wynik zgłoszony przez ludzi) nie da się zbadać.
- **Co zmieniło się między dwoma plikami:** `turnir diff a.turnir b.turnir` pokazuje, czy jeden stan jest kontynuacją drugiego, czy gdzie historie się rozchodzą, a potem uczestników i mecze, które się różnią.
- **Sezon:** `turnir season --registry sezon.json t1.turnir t2.turnir …` weryfikuje każdy turniej przez ponowne odtworzenie operacji i przenosi ranking Glicko-2 z jednego turnieju na następny; plik rejestru przechowuje rankingi na przyszły sezon.

## Gdy coś nie działa

- **Telefon nie łączy się z serwerem:** sprawdź `--bind 0.0.0.0` i czy telefon jest w tej samej sieci; adres to IP laptopa, razem z portem.
- **Dwaj gracze nie mogą połączyć się bezpośrednio:** po kilku sekundach mecz sam przechodzi przez przekaźnik serwera.
- **Potwierdzono błędny wynik:** **Otwórz ponownie**, o ile żaden mecz zależny od niego nie ma jeszcze wyniku.
- **Uczestnik widzi czerwony alarm o dzienniku lub kluczu:** jego telefon widział inną historię niż obecna. Zatrzymaj się i wyjaśnij to na oczach wszystkich.

<!-- traducere: pl=automat -->
