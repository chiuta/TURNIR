# DUEL

Engelli bir arenada birebir düello. Her oyuncunun raunt başına üç canı, bir ateşi ve bir kaçışı vardır. Simülasyon yalnızca tam sayılar kullanır, yani aynı girdiler her cihazda aynı maçı verir. Doğrulanabilir tekrarlar buradan gelir.

## Kontroller

| | A oyuncusu | B oyuncusu |
|---|---|---|
| Hareket | W A S D | ok tuşları |
| Ateş | F | K |
| Kaçış | G | L |

Telefonda bir yön tuşu çarpı ve iki düğme belirir. Bilgisayarın başında tek başınayken iki tuş takımı da çalışır.

## Modlar

- **Bota karşı**, **aynı klavyede iki oyuncu**, **bot bota karşı**.
- **Ağ üzerinden:** biri maçı açar ve bir oda kodu alır, diğeri onunla girer. Bağlantı tarayıcılar arasında doğrudandır (WebRTC); olmazsa maç TURNIR sunucusunun rölesinden geçer. Netcode rollback'tir: oyunun ağı beklemez.
- **Gölge düellosu:** her biri bir bant kaydeder, sonra diğerinin bandına karşı bir manş oynar. Aynı anda çevrimiçi olmanız gerekmez.
- **Büyük ekran:** oyun projektörde çalışır, telefonlar kumandadır.

## Tekrarlar

Her maçtan sonra bir `.tdr` dosyası indirebilir ya da onu bir QR kod dizisi olarak gösterebilirsin. Yeniden açıldığında tekrar yeniden simüle edilir ve iddia ettiği sonucu vermezse reddedilir. Bir tekrardan şunları yapabilirsin:

- otomatik bulunan kilit anları görmek;
- **kontrolü devralmak:** duraklatırsın ve o kareden itibaren taraflardan birini, diğerinin kayıtlı girdilerine karşı kendin oynarsın;
- tüm maçı oyunculardan birinin bandına karşı oynamak;
- bir oyuncunun tarzını taklit eden bir **hayalet** (tablo veya küçük bir ağ) eğitmek.

## İsteğe bağlı kurallar

Handikap (bir taraf için daha az can), kural draftı (raundu kaybeden bir mutasyon seçer), dört mutasyon (hızlı mermiler, hızlı kaçış, değişen arena, hızlı ateş) ve handikap müzayedesinde kullanılan eşitin avantajı.

## Erişilebilirlik

- **Ses:** rakip ve mermiler stereo duyulur; sesin yüksekliği dikey konumu gösterir.
- **Körlemesine:** görüntü yok, yalnızca kulakla.
- **Spiker:** maçın sesli anlatımı (Rumence, İngilizce, Macarca), tarayıcının sesiyle.
- **Dokunsal:** soldan gelen mermi için bir, sağdan gelen için iki titreşim; yakınken daha uzun.

Bunların hiçbiri henüz görme engelli ya da hem görme hem işitme engelli oyuncular tarafından denenmedi; ilk bir öneridir.

## Botlar

- **Script:** `când pericol și eschiva == 0 : lateral eschiva` biçiminde bir kural listesi. `duel script-help` dili anlatır; sayfada bir düzenleyici vardır.
- **WebAssembly:** WASM'a derlenen her dil. Sözleşme [BOT-WASM.md](../BOT-WASM.md) içindedir.

## Komut satırı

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

UDP şifrelenmez ve rakibin kimliğini doğrulamaz: güvenilir bir ağda kullan.
<!-- traducere: tr=automat -->
