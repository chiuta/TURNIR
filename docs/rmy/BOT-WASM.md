# DUEL botura ko WebAssembly

Jekh bot šaj avel ćhindo ko vaćerdi save kompilinel ko WebAssembly. O sikhlipen DUEL les ikalel katar „Ćhin ćiro aun bot” → „Khel pr bot .wasm…”.

## O kontrakto

O modulo našti mangel ni jekh import thaj ela te exportinel:

| Export | Semnătura | Buti |
| --- | --- | --- |
| `memory` | linearo memoria | o sikhlipen ćhinel ando late e stari |
| `state` | `() -> i32` | adresa jekhe zonako katar kamoni 1024 sa numere pe 32 biturja (alinime ko 4) |
| `think` | `(n: i32, me: i32) -> i32` | lel sode numere si ćhine thaj save khelno san (0 vaj 1); irinel e tastenge |

E tastenge si jekh suma e biturenge: opre 1, tele 2, ćhordo 4, ćiro 8, jag 16, eschiva 32.
„Opre” dikhel y maj cino. E jag džal kotar dikhes, kado si o palutno drom kotar phirdan.

## E stari (numere pe 32 biturja)

| Indexo | Ando |
| --- | --- |
| 0 | o kadro akanutno |
| 1 | 1 te agorisardjas o meči |
| 2 | o pobedako (−1 ando khelipen, 2 barabar) |
| 3–4 | o skori e duje khelnengo |
| 5 | kadrurja ačhile andar e pauza maškar e raundurja (0 = khelel pes) |
| 6 | o kadro e raundosko |
| 7 | sode raundurja trubul te lel pes |
| 8 | raundurja khelde |
| 9–16 | khelno 0: x, y, direkcia x, direkcia y, dživdipen, pauza jag, pauza eschiva, eschiva ando drom |
| 17–24 | khelno 1, sar o avero |
| 25 | e mutacie aktive (biturja) |
| 26 | save alol e mutacia ando pauza (2 = ni kon) |
| 27 | e evenimentura e kadroskere |
| 28 | o numero e opreperimasko, pala lende 4 numere vaš sakone (x0, y0, x1, y1) |
| pala e opreperimata | o numero e proiektilengo, pale (x, y, patrin) vaš sakone |

E arena si 16000 × 9000 unitatenge. E stari ćhinel pes ko 1024 numere.

## Izolacia

- O bot phirel ando avero fir (Web Worker), ando modulo bi importurengo: našti vilil khanči andar o browser.
- O file si maj but 1 MB, thaj e memoria e modulosko maj but 16 MB.
- Te `think` ni dela duma ando 400 ms vaj shudel jekh greșala, o bot ačhol avri thaj terdžol ando than dži ko agor e mečosko.
- O bot dikhel e stari jekhe kadrosa pale (varekana maj but), vaš kaj o gindipen avel andar avera fir.

O replay e mečosko jekhe .wasm botosa si jekh replay sar sa o avere: ikalel e tasten, na o bot, vaj kontrolinel pes sar sa.

## Ando komanda-linia

Katar 0.9, `duel` phirarel botura .wasm jekhe interpretorosa pesko: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Sakova hotărîre si les jekh buget katar 2 000 000 instrukcie; o bot save les pherel terdžol ando than dži ko agor e mečosko. O rezultato si o isto ko sakova mašina.
- O interpretoro nas les aritmetika ando virgula mobila: o bot save la lel si ačhado jekhe sikhado mesajosa.
- Kathe o bot dikhel e stari bi pale; ando sikhlipen, jekhe kadrosa pale. O isto bot šaj khelel cikno aver ando duj thana.

## Eksemplo

`examples/bot-wasm` si jekh bot ćhindo ando Rust (`no_std`, tela 600 bajturja kompilime). Keravel pes jekha `scripts/build-bot.sh`.

## Zorali pal o buget

Ando komanda-linia, `bot.wasm@N` (sar `duel league 3 bot.wasm@4000 bot.wasm@200000`) del e botoske maj but N instrukcie pr kadro. Tela o buget sar sa (2.000.000), te phari pes, o bot na ačhol maj avri: našalel numaj kodova kadro thaj terdžol. O isto bot ovel avri maj slabo vaj maj zoralo bi te parudo ni jekh rind kodosko, thaj `duel bot-hash` del aver amprenturja vaš aver buge.

<!-- traducere: rmy=automat -->
