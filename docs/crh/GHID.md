# Teşkilâtçı rehberi

Boş laptoptan turnir arhivine qadar. Aşağıdaki er şey internetsiz, yerli tarmaqta işley.

## 1. Kurulış

Sistemiñ içün ikili fayllarnı deponıñ neşirler sayfasından indir, yaki derle:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Turnirni yaratasıñ

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formatlar: `single`, `double`, `rr` (er kes er kes ile), `swiss`, `groups` (gruplar, soñra eleme oyunları). DUEL'den başqa oyun içün hesaplarnı qatnaşıcılar bildire; DUEL içün hesap replaydan kele.

İhtiyariy, hakem jurnalı içün imzalav açarı:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Serverni başlatasıñ

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Adres | Kim içün |
|---|---|
| `/?token=…` | hakem: oyunlar, qatnaşıcılar, program, yayın, jurnal |
| `/joc` | qatnaşıcılar, şahsiy kod ile (onı hakem sayfasında köresiñ) |
| `/pronostic` | temaşacılar: taahhüt etilgen tahminler |
| `/pagina` | turnirniñ umumiy sayfası |
| `/overlay?view=…` | OBS içün menbalar: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | oyun |
| `/buzunar` | cep turniri (serverdeki turnir ile bağı yoq) |
| `/arhiva` | bir tek HTML faylında turnir |

Serverde HTTPS yoq. Onı zal tarmağında qullan, internette degil.

## 4. Jereb

Qatnaşıcı `/joc` sayfasını öz kodu ile açqanda, telefon kendi bir gizli sözni parmaq izi olaraq yolla. Er kes kirgende:

1. Hakem sayfasında, **Qatnaşıcılar** bölümünde, **Yollamalarnı qapat** basasıñ. Telefonlar sözlerini kendi açıqlaylar.
2. **Jerebni tatbiq et** basasıñ. Seriya başları bütün sözlerden çıqa; sen de sıranı saylay bilmeysiñ.
3. **Turnirni başla** basasıñ.

Birev sayfanı bir daa açmasa, **Yoq olğanlarsız tatbiq et** jerebni açıqlanğan sözlerden yapa. Jereb istemeseñ, yollamalarnı qapatmadan evel turnirni tikeley başlatasıñ.

## 5. Oyunlar

- **DUEL:** er qatnaşıcı öz sayfasındaki oyun bağlantısına basa. Biri ev sahibi ola, digeri oda kodu ile kire. Soñunda replay turnirge kendi yollana; server onı yañıdan simulâ ete ve hesapnı çıqara.
- **Başqa oyun:** er taraf hesapnı yaza. Bildirimler uyğun kelgende resmiy ola; farqlı olsa, oyun mubahasağa kire ve sen qarar beresiñ.
- **Birew yoq** (gruplar yaki isveçre, DUEL): oyun kartasında **X yoq** basasıñ. Raqip X'niñ hayaletine qarşı oynay. Yalnız X'niñ turnirde evelden eñ az bir oynağan oyunı olsa işley.
- **Handikap müzayedesi:** eki oyuncınıñ er biri onı öz sayfasından teklif ete bile. Ekisi de yollağandan soñ, oyunnıñ qaydaları tekliflerden çıqqanı ola, ve server başqa türlü replay qabul etmey. **Müzayedeni ilğa et** onı sile.
- **Jüri:** turnir yaratqanda `--jury N` ile, replay N diger qatnaşıcı onı öz telefonlarında yañıdan simulâ etkenden soñ ğana hesap ola.

## 6. Program

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` er safhada eñ çoq istirahat etkenlerni evelge qoya. `schedule-check` uyumsızlıqlarnı ve aynı qatnaşıcınıñ eki oyunu arasındaki eñ qısqa fasılanı köstere.

## 7. Yayın

Er `overlay?view=…` OBS içün şeffaf fonlu brauzer menbasıdır. **Yayın** bölümünden körsetilgen oyunnı saylaysıñ; **Eñ ehemiyetli oyunnı köster** netice unvan şanslarını eñ çoq deñiştirgen oyunnı saylay. Projektorda oynalğan DUEL oyunı içün, telefonlar kontroller olaraq, aynı sayfadaki **Büyük ekran** bağlantısını açasıñ.

## 8. Soñunda

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

Arhiv cedvel, jurnal, oyun ve bütün replaylarnen bir tek HTML faylıdır; kim açsa er oyunnı yañıdan simulâ ete bile. [VERIFICARE.md](VERIFICARE.md) de baq.

## 9. Çekilmeler, işaretler ve mevsimler

- **`turnir serve` çalışqanda:** turnir faylına yazğan terminal emirleri red eteler; serverni toqtat yaki hakem sayfasını qullan. Fayl diskte yine de deñişse (nusqa, taqrirlev), server onı yañıdan oquy ve areketni red ete, sen onı tekrarlay bilesiñ diye.
- **Tedbirden evel:** `turnir doctor` portnı, yerli tarmaqtaki adresni (telefonlar yazğanını), saatni, diskke yazuvnı ve imzalama açarıñ barmı-yoqmı tekşere. `turnir serve` endi kompyuterniñ aqiqiy adresini de kösterir.
- **Bir oyuncı kete yaki diskvalifikasiya ola:** `turnir withdraw turneu.turnir „Nume”` (yaki İştirakçiler sekmesinde onıñ adı yanındaki **Çekil**). Qalğan oyunları qaraman yutqızıla: reqip eñ az yeñüv hesabını ala, çekilgen oyuncı şu vaqıtqa qadar oynağanı ile cedvelde qala. Çekilme jurnalğa kire ve `turnir verify` vaqtında yañıdan quruła. Programdan keri alına bilmey; yañlışlıq olsa, evelden alğan fayl nusqañnı qullan (er çekilmeden evel bir nusqa al). Oyunnıñ eki reqibi de çekilgen olsa, hesabnı hakem yaza.
- **Terk yaki kelişilgen oyun işaretleri:** `turnir audit turneu.turnir` saqlanğan replaylarnı oquy ve oyuncınıñ hiç bir tuşqa basmağanı, hiç atmağanı, bir tuşnı basılı tutqanı yaki ekisiniñ kirişleri bir-birinen ayırılmağan oyunlarnı köstere. Bular işaretlerdir, hükümler degil: replaysız oyunlar (hesabnı insanlar bildirgen) tekşerilip olmay.
- **Eki fayl arasında ne deñişti:** `turnir diff a.turnir b.turnir` eki alnıñ biri digerniñ devamı olğanını yaki tarihlerniñ qayda ayırılğanını, soñra farqlı iştirakçilerni ve oyunlarnı köstere.
- **Mevsim:** `turnir season --registry sezon.json t1.turnir t2.turnir …` er turnirni amellerni yañıdan oynap tekşere ve Glicko-2 reytingini bir turnirden soñrakine alıp bara; registr fayl reytinglerni kelecek mevsim içün saqlay.

## Bir şey işlemegende

- **Telefon serverge irişmey:** `--bind 0.0.0.0` ve telefonnıñ aynı tarmaqta olğanını tekşer; adres laptopnıñ IP'sidir, portu ile.
- **Eki oyuncı tikeley bağlana bilmey:** bir qaç saniyeden soñ oyun kendi serverniñ rölesi üzerinden keçe.
- **Yañlış hesap tasdiqlandı:** **Yañıdan aç**, oña bağlı hiç bir oyunnıñ neticesi olmağan vaqıtqa qadar.
- **Qatnaşıcı jurnal yaki açar aqqında qırmızı alarm köre:** onıñ telefonı şimdikinden başqa tarih körgen. Toqta ve er kesniñ közü aldında açıqla.

<!-- traducere: crh=automat -->
