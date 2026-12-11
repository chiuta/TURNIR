# Kendin neleri doğrulayabilirsin

TURNIR, kimseye inanmana gerek kalmayacak biçimde yapılmıştır: ne organizatöre, ne sunucuya, ne de bu belgeye.

| İddia | Nasıl doğrularsın | Neyi kapsamaz |
|---|---|---|
| Bir DUEL maçının skoru oynanan skordur | `duel verify meci.tdr`, ya da tekrarı oyun sayfasında açarsın; arşivde **Tüm turnuvayı yeniden doğrula** düğmesi vardır | Kumandayı kimin tuttuğunu kanıtlamaz |
| Hakem kayıt defteri yeniden yazılmadı | `turnir verify cupa.json`; katılımcıların telefonları parmak izini kendiliğinden karşılaştırır | İmzasız bir kayıt defterini, dosyaya sahip olan baştan sona yeniden yapabilir |
| Kayıt defteri organizatöre aittir | `turnir verify cupa.json --pubkey <cheia anunțată>` | Anahtar, dosyadan başka bir yoldan duyurulmalıdır |
| Tablo olanlardan çıkar | `turnir verify` turnuvayı işlemlerden yeniden kurar ve karşılaştırır | Doğrulama yalnızca komut satırında vardır, arşivde yoktur |
| Kura ayarlanmadı | `turnir verify` sırayı açıklanan kelimelerden yeniden hesaplar | Kelimesini açıklamayan, açıkça dışarıda bırakılabilir |
| Gelmeyenin hayaleti dürüst oynadı | Sunucu her kareyi dosyada saklanan modelle karşılaştırır | Hayalet, öğrendiği tekrarlar kadar iyidir |
| Handikap müzayedesine uyuldu | Tekrar kuralları taşır; sunucu başka türlü oynananı reddeder | — |
| Bir tahmin maçtan sonra değiştirilmedi | Önceden gönderilen parmak izi, açıklamayla örtüşmelidir | Adlar hesap değildir: ilk gelen alır |
| Bir bot ligi yayımlananla aynıdır | `duel league … --expect <amprentă>` | — |
| Bir cep turnuvası sonucu gerçektir | Sayfa her iki rakibin Ed25519 imzalarını doğrular | Tarayıcı verilerini kaybeden anahtarını da kaybeder |

## Kimsenin doğrulamadıkları

- İnsanlarla ve gerçek telefonlarla yapılan bir turnuva.
- İki farklı ağ arasındaki maç rölesi.
- Ed25519 gerçeklemesinin bir denetçi tarafından incelenmesi.
- Windows'ta `keygen` komutu (derleniyor, çalıştırılmadı).
- Ses, spiker ve titreşimler, onlara ihtiyacı olan oyuncularla.

Açık sorunlar [ISSUES.md](../ISSUES.md) içindedir.
<!-- traducere: tr=automat -->
