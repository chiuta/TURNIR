# DUEL

Jek duelo 1 pe 1 ande jek arena le pritiscurenca. Sako khelutno si les trin dživdipena pe runda, jek fokuso the jek eškiva. I simulacija xasnil korkoro cele numera, vaš kava e jeke inputi den o jek meči pe sako aparato. Katar kava avena e replayi save šaj verifikinpe.

## Komandi

| | Khelutno A | Khelutno B |
|---|---|---|
| Mišcaripen | W A S D | e xarcia |
| Fokuso | F | K |
| Eškiva | G | L |

Pe telefon ikljen jek kruce le direkciengiri the duj butonura. Korkoro anglal o kompjutero, kerel buti o duj seti le tasteniengere.

## Modi

- **Pale o bot**, **duj khelutne pe jek tastatura**, **bot pale bot**.
- **Ande rrjeta:** jek hostil the lel jek kodo le kamerako, o aver del andre lesa. O phandipen si direkto maškar e browsera (WebRTC); te na kerel, o meči nakhel prekal o relej le serveroskoro TURNIR. O netcode si rollback: ćiro khelibe na užarel i rrjeta.
- **O duelo e savesa:** sako zapišil jek bandi, pale khelel jek manša pale i bandi le averesko. Na si nužno te san phandle ando jek vakti.
- **Baro ekrano:** o khelibe phirel pe proiektori, e telefonura si manete.

## Replayi

Palo sako meči šaj skines jek fišijo `.tdr` vaj šaj sikaves les sar jek ginipen QR kodengo. Putardo pale, o replay si pale simulisardo the odbijime te na del o rezultato savo phenel. Katar jek replay šaj:

- dikhes e momenti-čhave arakhle korkoro;
- **lel i kontrola:** čhives pauza the khelesa jek katar e riga katar okova kadro, pale e zapišime inputi le averesko;
- khelesa sa o meči pale i bandi jeke katar e khelutne;
- sikavesa jek **fantomo** (tabela vaj cikni rrjeta) savo irinel o stilo jekhe khelutnosko.

## Regule opcionalne

Handikapo (maj xarne dživdipena vaš jek rig), draft le regulengo (o našavno le rundako lel jek mutacija), štar mutaciji (sigle projektili, sigli eškiva, arena paruvdi, siglo fokuso) the o avantaži le egalosko, xasnisardo katar i licitacija le handikaposki.

## Pristupačnost

- **Zuvlo:** o protivniko the o projektili šunenpe pe stereo; i bari le zuvloski sikavel o than pe vertikala.
- **Pe korre:** bi kipo, korkoro pale šunibe.
- **Anunciatori:** komentaro vakerdo le mečesko (rumunikano, angličko, madžarikano), le glasosa le browserosko.
- **Taktilno:** jek puls vaš jek projektili katar o livo, duj vaš o čačo, maj lungo kana si paše.

Ni jek katar kala ješ ni sas probisardo katar nevidime khelutne vaj le surdokorrenca; si jek angluno propozicija.

## Boti

- **Skripto:** jek lista regulengi sago `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` sikavel i čhib; i pagina si la jek editori.
- **WebAssembly:** sako čhib savi kompilil ando WASM. O kontrakto si ando [BOT-WASM.md](../BOT-WASM.md).

## Linija le komandengiri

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

O UDP nane šifrimo the ni verifikil o protivniko: xasnisar les ando rrjeta le pačivako.
<!-- traducere: rmy=automat -->
