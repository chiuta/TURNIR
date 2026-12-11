# WebAssembly ile DUEL botları

Bot, WebAssembly'ye derlenen herhangi bir dille yazılabilir. DUEL sayfası botu
„Kendi botunu yaz” → „Bir .wasm botuna karşı oyna…” yolundan yükler.

## Sözleşme

Modül hiçbir import isteyemez ve şunları export etmelidir:

| Export | İmza | Görev |
| --- | --- | --- |
| `memory` | doğrusal bellek | sayfa durumu bunun içine yazar |
| `state` | `() -> i32` | en az 1024 adet 32 bitlik tam sayılık bir alanın adresi (4'e hizalı) |
| `think` | `(n: i32, me: i32) -> i32` | kaç tam sayının yazıldığını ve hangi oyuncu olduğunu (0 veya 1) alır; tuşları döndürür |

Tuşlar bit toplamıdır: yukarı 1, aşağı 2, sol 4, sağ 8, ateş 16, kaçış 32.
„Yukarı”, daha küçük y demektir. Ateş, baktığın yöne, yani son yürüdüğün yöne gider.

## Durum (32 bitlik tam sayılar)

| Dizin | İçerik |
| --- | --- |
| 0 | geçerli kare |
| 1 | maç bittiyse 1 |
| 2 | kazanan (oyunda −1, berabere 2) |
| 3–4 | iki oyuncunun skoru |
| 5 | raundlar arası aradan kalan kare sayısı (0 = oynanıyor) |
| 6 | raundun karesi |
| 7 | kaç raund kazanılması gerektiği |
| 8 | oynanan raund sayısı |
| 9–16 | oyuncu 0: x, y, x yönü, y yönü, can, ateş bekleme süresi, kaçış bekleme süresi, süren kaçış |
| 17–24 | oyuncu 1, aynı şekilde |
| 25 | etkin mutasyonlar (bit) |
| 26 | aradayken mutasyonu kimin seçtiği (2 = kimse) |
| 27 | karenin olayları |
| 28 | engel sayısı, ardından her biri için 4 tam sayı (x0, y0, x1, y1) |
| engellerden sonra | mermi sayısı, ardından her biri için (x, y, sahip) |

Arena 16000 × 9000 birimdir. Durum 1024 tam sayıda kesilir.

## İzolasyon

- Bot ayrı bir iş parçacığında (Web Worker), importsuz bir modülde çalışır: tarayıcıdan hiçbir şeyi çağıramaz.
- Dosya en çok 1 MB, modülün belleği en çok 16 MB olabilir.
- `think` 400 ms içinde yanıt vermezse veya hata fırlatırsa bot durdurulur ve maç sonuna kadar olduğu yerde durur.
- Yanıt başka bir iş parçacığından geldiği için bot durumu bir kare gecikmeyle (bazen daha fazla) görür.

.wasm botlu bir maçın replay'i sıradan bir replay'dir: botu değil tuşları saklar, bu yüzden aynı şekilde doğrulanır.

## Komut satırında

0.9'dan beri `duel`, .wasm botlarını kendi yorumlayıcısıyla çalıştırır: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Her karar için 2 000 000 komutluk bir bütçe vardır; bütçeyi aşan bot maç sonuna kadar olduğu yerde durur. Sonuç her makinede aynıdır.
- Yorumlayıcıda kayan noktalı aritmetik yoktur: bunu kullanan bot açık bir mesajla durdurulur.
- Burada bot durumu gecikmesiz görür; sayfada bir kare gecikmeyle. Aynı bot iki yerde biraz farklı oynayabilir.

## Örnek

`examples/bot-wasm`, Rust ile yazılmış bir bot içerir (`no_std`, derlenmiş hâli 600 bayttan az). `scripts/build-bot.sh` ile derlenir.

## Bütçeyle zorluk

Komut satırında `bot.wasm@N` (örneğin `duel league 3 bot.wasm@4000 bot.wasm@200000`) bota kare başına en çok N komut verir. Olağan bütçenin (2.000.000) altında, aşım artık botu durdurmaz: yalnızca o kareyi kaybeder ve olduğu yerde durur. Böylece aynı bot tek satır kod değişmeden daha zayıf veya daha güçlü olur; `duel bot-hash` farklı bütçeler için farklı parmak izleri verir.
<!-- traducere: tr=automat -->
