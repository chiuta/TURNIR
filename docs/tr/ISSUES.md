# On dört başlangıç sorunu

Aşağıdaki her başlık GitHub'da bir sorun olur (`scripts/publish.sh` betiği bunları oluşturur).

1. **Gerçek bir turnuva** — TURNIR ile küçük bir turnuva düzenle ve ters giden her şeyi not et; proje testler dışında henüz kullanılmadı.
2. **Ağlar arasında denenen röle** — aynı makinede çalışıyor; gerçek bir deneme ve bir gecikme ölçümü eksik. WebSocket üzerinden bir röle daha hızlı olurdu.
3. **Dengelenmiş gölge düellosu** — canlı gölge bile raund kazanamıyor; zamanlı bir skor ya da birkaç banttan öğrenilmiş bir hayalet denenebilir.
4. **Görme engelli oyuncularla denenen ses** — durumun sese eşlenmesi ilk öneridir, kimse dinlemedi.
5. **Botsuz daha güçlü sinirsel hayalet** — ihtiyat eşiği onu kazandırıyor, ama gücün bir kısmı standart bottan geliyor.
6. **WebAssembly yorumlayıcısında kayan nokta** — f32/f64 kullanan botlar komut satırında çalışamıyor.
7. **Ed25519 denetimi** — kodda gizliye bağlı dal yok, ama denetlenmedi; `keygen`'in Windows sürümü çalıştırılmadı.
8. **Ana dili konuşanlarca gözden geçirilen çeviriler** — maç sırasındaki iletiler, onay pencereleri ve sunucu hataları; ulusal azınlık dillerinin geri kalanı; Macarca bir ana dil konuşuru tarafından gözden geçirilmeli.
9. **Bilgilendirici İsviçre: kalsın mı, çıkarılsın mı?** — dört ağırlık denendi, ölçülen bir avantaj yok.
10. **Gerçek telefonlarla denenen QR tarayıcı** — yalnızca üretilmiş görüntülerde ve simüle edilmiş bir kamerayla denendi.
11. **Bir şeyi savunan hayaletler** — tahtta, 1–3 maçtan öğrenilmiş bir hayalet dört meydan okumanın hepsini kaybetti; ihtiyatlı sinirsel hayalet ve daha çok antrenman maçı denenebilir.
12. **Yeniden düşünülen adil program** — „en dinlenmişler önce” kuralı yalnızca 5 katılımcıda yardımcı oluyor, 7'de zarar veriyor; dinlenme farkını kanıtlanabilir biçimde azaltan bir sıralama aranmalı.
13. **Sonuna kadar götürülen cep turnuvası** — kodların kamerayla okunması, herkes-herkesle dışındaki biçimler, sonuçlara eklenen DUEL replay'leri, komut satırında bir doğrulayıcı.
14. **Oyuncularla denenen spiker ve titreşimler** — dokunsal desenler ve repliklerle yalnızca veri olarak doğrulandı; görme engelli veya işitme-görme engelli oyuncularla deneme eksik.
<!-- traducere: tr=automat -->
