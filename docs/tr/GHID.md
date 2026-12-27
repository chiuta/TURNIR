# Organizatör kılavuzu

Boş bir dizüstü bilgisayardan turnuva arşivine kadar. Aşağıdakilerin hepsi internetsiz, yerel ağda çalışır.

## 1. Kurulum

Sistemin için ikili dosyaları deponun sürümler sayfasından indir ya da derle:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Turnuvayı oluşturma

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Biçimler: `single`, `double`, `rr` (herkes herkesle), `swiss`, `groups` (gruplar, ardından eleme maçları). DUEL dışındaki bir oyunda skorları katılımcılar bildirir; DUEL'de skor tekrardan gelir.

İsteğe bağlı olarak, hakem kayıt defteri için bir imza anahtarı:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Sunucuyu başlatma

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adres | Kimin için |
|---|---|
| `/?token=…` | hakem: maçlar, katılımcılar, program, yayın, kayıt defteri |
| `/joc` | katılımcılar, kişisel kodla (hakem sayfasında görürsün) |
| `/pronostic` | seyirciler: taahhütlü tahminler |
| `/pagina` | turnuvanın herkese açık sayfası |
| `/overlay?view=…` | OBS kaynakları: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | oyun |
| `/buzunar` | cep turnuvası (sunucudaki turnuvayla bağlantısı yoktur) |
| `/arhiva` | tek bir HTML dosyasında turnuva |

Sunucuda HTTPS yok. Salonun ağında kullan, internette değil.

## 4. Kura

Bir katılımcı kendi koduyla `/joc` sayfasını açtığında, telefonu gizli bir kelimeyi parmak izi olarak kendiliğinden gönderir. Herkes girdikten sonra:

1. Hakem sayfasında, **Katılımcılar** bölümünde **Gönderimleri kapat** düğmesine basarsın. Telefonlar kelimelerini kendiliğinden açıklar.
2. **Kurayı uygula** düğmesine basarsın. Seri başları tüm kelimelerden çıkar; sırayı sen bile seçemezsin.
3. **Turnuvayı başlat** düğmesine basarsın.

Biri sayfayı artık açmazsa, **Gelmeyenler olmadan uygula** kurayı açıklanan kelimelerden yapar. Kura istemiyorsan, gönderimleri kapatmadan önce turnuvayı doğrudan başlatırsın.

## 5. Maçlar

- **DUEL:** her katılımcı kendi sayfasındaki maç bağlantısına basar. Biri maçı açar, diğeri oda koduyla girer. Sonunda tekrar turnuvaya kendiliğinden gider; sunucu onu yeniden simüle eder ve skoru çıkarır.
- **Başka bir oyun:** her taraf skoru yazar. Bildirimler uyuştuğunda resmî olur; farklıysa maç itiraza düşer ve sen karar verirsin.
- **Biri gelmedi** (gruplar veya İsviçre sistemi, DUEL): maç kartında **X yok** düğmesine basarsın. Rakip, X'in hayaletine karşı oynar. Yalnızca X'in turnuvada en az bir maçı oynanmışsa çalışır.
- **Handikap müzayedesi:** ikisinden biri kendi sayfasından önerebilir. İkisi de teklif verdikten sonra maçın kuralları tekliflerden çıkanlardır ve sunucu başka türlü bir tekrar kabul etmez. **Müzayedeyi iptal et** onu siler.
- **Jüri:** turnuva oluşturulurken `--jury N` ile, bir tekrar ancak N başka katılımcı onu kendi telefonlarında yeniden simüle ettikten sonra skora dönüşür.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair`, her aşamada en dinlenmiş olanları öne koyar. `schedule-check`, uyumsuzlukları ve aynı katılımcının iki maçı arasındaki en kısa molayı gösterir.

## 7. Yayın

Her `overlay?view=…`, OBS için şeffaf arka planlı bir tarayıcı kaynağıdır. **Yayın** bölümünden gösterilen maçı seçersin; **En önemli maçı göster**, sonucu şampiyonluk şanslarını en çok değiştiren maçı seçer. Projektörde oynanan, telefonların kumanda olduğu bir DUEL maçı için aynı sayfadaki **Büyük ekran** bağlantısını açarsın.

## 8. Sonunda

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Arşiv; tabloyu, kayıt defterini, oyunu ve tüm tekrarları içeren tek bir HTML dosyasıdır; açan herkes her maçı yeniden simüle edebilir. Bkz. [VERIFICARE.md](VERIFICARE.md).

## 9. Çekilmeler, ipuçları ve sezonlar

- **`turnir serve` çalışırken:** turnuva dosyasına yazan terminal komutları çalışmayı reddeder; sunucuyu durdur veya hakem sayfasını kullan. Dosya diskte yine de değişirse (kopyalama, düzenleme), sunucu onu yeniden okur ve işlemi reddeder, böylece işlemi tekrarlayabilirsin.
- **Etkinlikten önce:** `turnir doctor` portu, yerel ağdaki adresi (telefonların yazdığı adres), saati, diske yazmayı ve bir imza anahtarın olup olmadığını kontrol eder. `turnir serve` artık bilgisayarın gerçek adresini de gösterir.
- **Bir oyuncu ayrılıyor veya diskalifiye ediliyor:** `turnir withdraw turneu.turnir „Nume”` (veya Katılımcılar sekmesinde adının yanındaki **Çekil**). Kalan maçları hükmen kaybedilir: rakip kazanmak için gereken en düşük skoru alır, çekilen oyuncu o ana kadar oynadıklarıyla sıralamada kalır. Çekilme kayda girer ve `turnir verify` sırasında yeniden kurulur. Programdan geri alınamaz; yanlışlık olduysa öncesinde aldığın dosya kopyasını kullan (her çekilmeden önce bir kopya al). Bir maçın iki rakibi de çekilmişse skoru hakem girer.
- **Terk veya anlaşmalı maç ipuçları:** `turnir audit turneu.turnir` saklanan tekrarları okur ve bir oyuncunun hiçbir tuşa basmadığı, hiç ateş etmediği, aynı tuşu basılı tuttuğu veya ikisinin girdilerinin aynı olduğu maçları gösterir. Bunlar ipucudur, hüküm değil: tekrarı olmayan maçlar (skoru insanların bildirdiği) incelenemez.
- **İki dosya arasında ne değişti:** `turnir diff a.turnir b.turnir` iki durumdan birinin diğerinin devamı olup olmadığını ya da geçmişlerin nerede ayrıldığını, ardından farklı olan katılımcıları ve maçları gösterir.
- **Sezon:** `turnir season --registry sezon.json t1.turnir t2.turnir …` her turnuvayı işlemleri yeniden oynatarak doğrular ve Glicko-2 reytingini bir turnuvadan sonrakine taşır; kayıt dosyası reytingleri gelecek sezon için saklar.

## Bir şey yolunda gitmediğinde

- **Bir telefon sunucuya ulaşamıyor:** `--bind 0.0.0.0` değerini ve telefonun aynı ağda olduğunu kontrol et; adres, dizüstü bilgisayarın IP'si ve port numarasıdır.
- **İki oyuncu doğrudan bağlanamıyor:** birkaç saniye sonra maç kendiliğinden sunucunun rölesinden geçer.
- **Yanlış bir skor onaylandı:** ona bağlı hiçbir maçın sonucu yokken **Yeniden aç**.
- **Katılımcı kayıt defteri veya anahtar hakkında kırmızı bir alarm görüyor:** telefonu şimdikinden başka bir geçmiş görmüş. Dur ve herkesin önünde açıklığa kavuştur.
<!-- traducere: tr=automat -->
