# Botët DUEL në WebAssembly

Një bot mund të shkruhet në çdo gjuhë që kompilohet në WebAssembly. Faqja DUEL e ngarkon
nga „Shkruaj botin tënd” → „Luaj kundër një boti .wasm…”.

## Kontrata

Moduli nuk lejohet të kërkojë asnjë import dhe duhet të eksportojë:

| Eksport | Nënshkrim | Roli |
| --- | --- | --- |
| `memory` | memorie lineare | faqja shkruan gjendjen në të |
| `state` | `() -> i32` | adresa e një zone me të paktën 1024 numra të plotë 32-bitësh (e shtrirë në 4) |
| `think` | `(n: i32, me: i32) -> i32` | merr sa numra të plotë janë shkruar dhe cili lojtar je (0 ose 1); kthen tastet |

Tastet janë një shumë bitesh: lart 1, poshtë 2, majtas 4, djathtas 8, zjarr 16, shmangie 32.
„Lart” do të thotë y më i vogël. Zjarri del në drejtimin ku shikon, pra drejtimin e fundit të lëvizjes.

## Gjendja (numra të plotë 32-bitësh)

| Indeksi | Përmbajtja |
| --- | --- |
| 0 | kuadri aktual |
| 1 | 1 nëse ndeshja ka mbaruar |
| 2 | fituesi (−1 në lojë, 2 baraspeshë) |
| 3–4 | rezultati i dy lojtarëve |
| 5 | kuadro të mbetura nga pauza mes raundeve (0 = luhet) |
| 6 | kuadri i raundit |
| 7 | sa raunde duhen fituar |
| 8 | raunde të luajtura |
| 9–16 | lojtari 0: x, y, drejtimi x, drejtimi y, jeta, pushimi i zjarrit, pushimi i shmangies, shmangia në vazhdim |
| 17–24 | lojtari 1, njësoj |
| 25 | mutacionet aktive (bite) |
| 26 | kush zgjedh mutacionin në pauzë (2 = askush) |
| 27 | ngjarjet e kuadrit |
| 28 | numri i pengesave, pasuar nga 4 numra të plotë për secilën (x0, y0, x1, y1) |
| pas pengesave | numri i predhave, pastaj (x, y, zotëruesi) për secilën |

Arena është 16000 × 9000 njësi. Gjendja pritet në 1024 numra të plotë.

## Izolimi

- Boti ekzekutohet në një fije të veçantë (Web Worker), në një modul pa importe: nuk mund të thërrasë asgjë nga shfletuesi.
- Skedari ka më së shumti 1 MB, ndërsa memoria e modulit më së shumti 16 MB.
- Nëse `think` nuk përgjigjet brenda 400 ms ose hedh një gabim, boti ndalon dhe qëndron në vend deri në fund të ndeshjes.
- Boti e sheh gjendjen me një kuadër vonesë (ndonjëherë më shumë), sepse përgjigjja vjen nga një fije tjetër.

Riluajtja e një ndeshjeje me bot .wasm është një riluajtje e zakonshme: ruan tastet, jo botin, ndaj verifikohet njësoj.

## Në vijën e komandës

Nga 0.9, `duel` ekzekuton botë .wasm me një interpretues të vet: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Çdo vendim ka një buxhet prej 2 000 000 udhëzimesh; boti që e tejkalon qëndron në vend deri në fund të ndeshjes. Rezultati është i njëjtë në çdo makinë.
- Interpretuesi nuk ka aritmetikë me presje lundruese: një bot që e përdor ndalon me një mesazh të qartë.
- Këtu boti e sheh gjendjen pa vonesë; në faqe, me një kuadër vonesë. I njëjti bot mund të luajë pak ndryshe në dy vendet.

## Shembull

`examples/bot-wasm` përmban një bot të shkruar në Rust (`no_std`, nën 600 bajte i kompiluar). Ndërtohet me `scripts/build-bot.sh`.

## Vështirësia përmes buxhetit

Në vijën e komandës, `bot.wasm@N` (për shembull `duel league 3 bot.wasm@4000 bot.wasm@200000`) i jep botit më së shumti N udhëzime për kuadër. Nën buxhetin e zakonshëm (2.000.000), tejkalimi nuk e ndalon më botin: humb vetëm atë kuadër dhe qëndron në vend. Kështu i njëjti bot bëhet më i dobët ose më i fortë pa ndryshuar asnjë rresht kodi, kurse `duel bot-hash` jep shenja gishtash të ndryshme për buxhete të ndryshme.
<!-- traducere: sq=automat -->
