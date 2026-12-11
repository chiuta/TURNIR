# DUEL

Manialı arenada birer-birer duel. Er oyuncınıñ raundda üç canı, bir ateşi ve bir qaçuvı bar. Simulâ yalnız bütün sayılarnı qullana, şuña köre aynı kirişler er cihazda aynı oyunnı bere. Tekşerile bilgen replaylar şundan kele.

## İdare

| | A oyuncısı | B oyuncısı |
|---|---|---|
| Areket | W A S D | oqlar |
| Ateş | F | K |
| Qaçuv | G | L |

Telefonda yönler haçı ve eki tuğme peyda ola. Kompüterde yalnız oynağanda eki tuş toplamı da işley.

## Rejimler

- **Botqa qarşı**, **bir klaviaturada eki oyuncı**, **bot botqa qarşı**.
- **Tarmaqta:** biri ev sahibi ola ve oda kodu ala, digeri onıñ ile kire. Bağlantı brauzerler arasında tikeley (WebRTC); olmasa, oyun TURNIR serveriniñ rölesi üzerinden keçe. Netcode rollback ola: oyunuñ tarmaqnı kütmey.
- **Kölge düeli:** er kes öz lentasını yaza, soñra digerniñ lentasına qarşı bir tur oyna. Aynı vaqıtta bağlı olmaq lâzim degil.
- **Büyük ekran:** oyun projektorda işley, telefonlar kontroller.

## Replaylar

Er oyundan soñ `.tdr` faylını indire bilesiñ yaki onı QR kodlar sırası olaraq köstere bilesiñ. Yañıdan açılğanda replay yañıdan simulâ etile ve da'va etken neticeni bermese redd etile. Replaydan şunı yapa bilesiñ:

- avtomatik tapılğan esas lâhzalarnı körmek;
- **idarenı almaq:** pauza qoyasıñ ve o kadrdan taraflardan birini oynaysıñ, digerniñ yazılğan kirişlerine qarşı;
- bütün oyunnı oyuncılardan biriniñ lentasına qarşı oynamaq;
- bir oyuncınıñ üslübini taqlit etken **hayalet** (cedvel yaki kiçik tarmaq) oqutmaq.

## İhtiyariy qaydalar

Handikap (bir taraf içün az can), qayda drafti (raundnı yeñilgen bir mutatsiya saylay), tört mutatsiya (tez mermiler, tez qaçuv, deñiştirilgen arena, tez ateş) ve handikap müzayedesinde qullanılğan beraberlik avantajı.

## Erişilebilirlik

- **Ses:** raqip ve mermiler stereoda işitile; sesniñ yüksekligi vertikal yerni köstere.
- **Kör rejimi:** resimsiz, yalnız qulaq ile.
- **Diktor:** oyunnıñ sesli şerhi (romen, ingliz, macar tilleri), brauzerniñ sesi ile.
- **Tuyuv:** soldaki mermi içün bir titreşim, sağdaki içün eki, yaqın olğanda daha uzun.

Bularnıñ hiç biri daha körmez yaki kör-keñ oyuncılar tarafından sınalmadı; bu birinci teklif.

## Botlar

- **Skript:** `când pericol și eschiva == 0 : lateral eschiva` kibi qayda cedveli. `duel script-help` lisanını añlata; sayfada redaktor bar.
- **WebAssembly:** WASM'ğa derlengen er lisan. Şartnâme [BOT-WASM.md](../BOT-WASM.md) içinde.

## Komanda satırı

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

UDP şifrelenmey ve raqipni tasdiqlamay: onı ışançlı tarmaqta qullan.

<!-- traducere: crh=automat -->
