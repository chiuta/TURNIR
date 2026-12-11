# Özüñ neni tekşere bilesiñ

TURNIR hiç kimge inanmaq kerek olmasın dep yapılğan: ne teşkilâtçığa, ne serverge, ne bu vesiqağa.

| Da'va | Nasıl tekşeresiñ | Neni qapsamay |
|---|---|---|
| DUEL oyunınıñ hesabı oynalğanı ola | `duel verify meci.tdr`, yaki replayni oyun sayfasında açasıñ; arhivde **Bütün turnirni yañıdan tekşer** tuğmesi bar | Kontrollerni kim tutqanını isbatlamay |
| Hakem jurnalı yañıdan yazılmadı | `turnir verify cupa.json`; qatnaşıcılarnıñ telefonları parmaq izini kendi sınaştıra | İmzasız jurnalnı faylğa saip olğan kes başından soñuna qadar yañıdan yapa bile |
| Jurnal teşkilâtçığa ait | `turnir verify cupa.json --pubkey <cheia anunțată>` | Açar fayldan başqa yol ile ilân etilmeli |
| Cedvel olğan şeylerden çıqa | `turnir verify` turnirni amellerden yañıdan qura ve sınaştıra | Tekşerüv yalnız komanda satırında bar, arhivde yoq |
| Jereb aranjirlenmedi | `turnir verify` sıranı açıqlanğan sözlerden yañıdan esapla | Sözünü açıqlamağan kes açıqtan-açıq tış qaldırıla bile |
| Yoq olğannıñ hayaleti adil oynadı | Server er kadrnı faylda saqlanğan model ile sınaştıra | Hayalet öğrengen replaylar qadar ğana yahşı |
| Handikap müzayedesine riayet etildi | Replay qaydalarnı taşıy; server başqa türlü oynalğanını redd ete | — |
| Tahmin oyundan soñ deñiştirilmedi | Evelden yollanğan parmaq izi açıqlavğa uyğun kelmeli | Adlar hesap degil: birinci kelgen onı ala |
| Botlar ligası neşir etilgen ile aynı | `duel league … --expect <amprentă>` | — |
| Cep turniri neticesi aqiqiy | Sayfa eki raqipniñ de Ed25519 imzalarnı tekşere | Brauzer verisini yoqatqan kes açarnı da yoqata |

## Kimse tekşermegenler

- Aqiqiy insanlar ve telefonlar ile turnir.
- Eki başqa tarmaq arasındaki oyun röle.
- Ed25519 tatbiqıñ bir denetçi tarafından tekşerilmesi.
- Windows'ta `keygen` komandası (derlene, amma çalıştırılmadı).
- Ses, diktor ve titreşimler, olarğa muhtac oyuncılar ile.

Açıq meseleler [ISSUES.md](../ISSUES.md) içinde.

<!-- traducere: crh=automat -->
