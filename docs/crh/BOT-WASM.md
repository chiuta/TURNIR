# WebAssembly ile DUEL botları

Bot, WebAssembly'ge kompilâ olunğan er ne tilde yazılabilir. DUEL saifesi onı
„Öz botuñnı yaz” → „.wasm botuna qarşı oyna…” yolundan yükley.

## Mukavele

Modul hiç bir import talap etmeyip, şunı export etmeli:

| Export | İmza | Vazife |
| --- | --- | --- |
| `memory` | lineer hafıza | saife vaziyetni oña yazadır |
| `state` | `() -> i32` | az degende 1024 adet 32 bitlik tam sannıñ sahasınıñ adresi (4'ke tizilgen) |
| `think` | `(n: i32, me: i32) -> i32` | qaç tam sannıñ yazılğanını ve qaysı oyuncı olğanıñnı (0 yaki 1) ala; tuşlarnı qaytara |

Tuşlar bit yığımıdır: yuqarı 1, aşağı 2, sol 4, sağ 8, ateş 16, qaçış 32.
„Yuqarı” daha küçük y demek. Ateş baqqan yönüñe, yani soñki yürgen yönüñe çıqa.

## Vaziyet (32 bitlik tam sanlar)

| Indeks | Mündericesi |
| --- | --- |
| 0 | cari kadr |
| 1 | maç bitken olsa 1 |
| 2 | ğalib (oyunda −1, beraberlikte 2) |
| 3–4 | eki oyuncınıñ hesabı |
| 5 | raundlar arasındaki aradan qalğan kadrlar (0 = oynala) |
| 6 | raundnıñ kadrı |
| 7 | qaç raund qazanılmalı |
| 8 | oynalğan raundlar |
| 9–16 | oyuncı 0: x, y, x yönü, y yönü, can, ateş beklemesi, qaçış beklemesi, devam etken qaçış |
| 17–24 | oyuncı 1, aynı usul |
| 25 | faal mutatsiyalar (bit) |
| 26 | aranıñ içinde mutatsiyanı kim saylay (2 = hiç kim) |
| 27 | kadrnıñ vaqialarına |
| 28 | manialar sanı, soñra er biri içün 4 tam san (x0, y0, x1, y1) |
| manialardan soñ | mermiler sanı, soñra er biri içün (x, y, sahip) |

Arena 16000 × 9000 birimdir. Vaziyet 1024 tam sanda kesile.

## İzolatsiya

- Bot ayrı bir akımda (Web Worker), importsız modulde çalışa: brauzerden hiç bir şeyni çağıra bilmey.
- Fayl en çoq 1 MB, modulnıñ hafızası en çoq 16 MB ola bile.
- `think` 400 ms içinde cevap bermese yaki hata atsa, bot toqtatıla ve maçnıñ soñuna qadar yerinde tura.
- Cevap başqa bir akımdan kelgeni içün bot vaziyetni bir kadr keçikme ile (bazı daa ziyade) köre.

.wasm botlu maçnıñ replay'i adiy bir replay'dir: botnı degil, tuşlarnı saqlay, onıñ içün aynı usul ile tekşerile.

## Komanda satırında

0.9'dan berli `duel` .wasm botlarını öz yorumlayıcısı ile çalıştıra: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Er qarar içün 2 000 000 komandalıq bir bütçe bar; bütçeni aşqan bot maçnıñ soñuna qadar yerinde tura. Netice er makinede aynıdır.
- Yorumlayıcıda yüzücü noqtalı aritmetika yoq: onı qullanğan bot açıq bir haber ile toqtatıla.
- Bu yerde bot vaziyetni keçiksiz köre; saifede bir kadr keçikme ile. Aynı bot eki yerde azcıq başqaça oynay bile.

## Misal

`examples/bot-wasm` Rust ile yazılğan bir botnı ihtiva ete (`no_std`, kompilâ olunğanda 600 baytan az). `scripts/build-bot.sh` ile qurula.

## Bütçe ile zorluq

Komanda satırında `bot.wasm@N` (meselâ `duel league 3 bot.wasm@4000 bot.wasm@200000`) bota kadr başına en çoq N komanda bere. Adet bütçeniñ (2.000.000) altında aşım botnı artıq toqtatmay: tek o kadrnı yoğalta ve yerinde tura. Boylece aynı bot bir satır kod deñişmeden zayıfraq yaki küçlüraq ola; `duel bot-hash` farqlı bütçeler içün farqlı barmaq izlerini bere.
<!-- traducere: crh=automat -->
