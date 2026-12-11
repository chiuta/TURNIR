# Robotoj de DUEL en WebAssembly

Roboto povas esti skribita en iu ajn lingvo, kiu kompilas al WebAssembly. La paĝo DUEL ŝargas ĝin per „Skribu vian propran roboton” → „Ludi kontraŭ roboto .wasm…”.

## La kontrakto

La modulo ne rajtas peti iujn ajn importojn kaj devas eksporti:

| Export | Subskribo | Rolo |
| --- | --- | --- |
| `memory` | lineara memoro | la paĝo skribas la staton en ĝin |
| `state` | `() -> i32` | adreso de zono de almenaŭ 1024 32-bitaj entjeroj (ĝustigita al 4) |
| `think` | `(n: i32, me: i32) -> i32` | ricevas kiom da entjeroj estis skribitaj kaj kiu ludanto vi estas (0 aŭ 1); redonas la klavojn |

La klavoj estas sumo de bitoj: supren 1, malsupren 2, maldekstren 4, dekstren 8, fajro 16, deviĝo 32.
„Supren” signifas pli malgrandan y. La fajro iras en la direkto, kien vi rigardas, tio estas la lasta irdirekto.

## La stato (32-bitaj entjeroj)

| Indico | Enhavo |
| --- | --- |
| 0 | la nuna kadro |
| 1 | 1 se la matĉo finiĝis |
| 2 | la gajninto (−1 dum ludo, 2 egale) |
| 3–4 | la poentaro de la du ludantoj |
| 5 | kadroj restantaj el la paŭzo inter raŭndoj (0 = oni ludas) |
| 6 | la kadro de la raŭndo |
| 7 | kiom da raŭndoj necesas gajni |
| 8 | ludataj raŭndoj |
| 9–16 | ludanto 0: x, y, direkto x, direkto y, vivo, paŭzo de fajro, paŭzo de deviĝo, deviĝo daŭranta |
| 17–24 | ludanto 1, same |
| 25 | la aktivaj mutacioj (bitoj) |
| 26 | kiu elektas la mutacion en la paŭzo (2 = neniu) |
| 27 | la eventoj de la kadro |
| 28 | la nombro de obstakloj, sekvata de po 4 entjeroj por ĉiu (x0, y0, x1, y1) |
| post la obstakloj | la nombro de kugloj, poste (x, y, posedanto) por ĉiu |

La areno grandas 16000 × 9000 unuojn. La stato estas detranĉata je 1024 entjeroj.

## Izolado

- La roboto funkcias en aparta fadeno (Web Worker), en modulo sen importoj: ĝi ne povas voki ion ajn el la foliumilo.
- La dosiero havas maksimume 1 MB, kaj la memoro de la modulo maksimume 16 MB.
- Se `think` ne respondas en 400 ms aŭ ĵetas eraron, la roboto estas haltigita kaj restas surloke ĝis la fino de la matĉo.
- La roboto vidas la staton kun prokrasto de unu kadro (foje pli), ĉar la respondo venas el alia fadeno.

La reludo de matĉo kun roboto .wasm estas ordinara reludo: ĝi konservas la klavojn, ne la roboton, do ĝi estas kontrolata same.

## En la komandlinio

Ekde 0.9, `duel` rulas robotojn .wasm per propra interpretilo: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Ĉiu decido havas buĝeton de 2 000 000 da instrukcioj; la roboto, kiu superas ĝin, restas surloke ĝis la fino de la matĉo. La rezulto estas la sama sur ĉiu maŝino.
- La interpretilo ne havas glitkomaan aritmetikon: roboto, kiu uzas ĝin, estas haltigita kun klara mesaĝo.
- Ĉi tie la roboto vidas la staton sen prokrasto; en la paĝo, kun prokrasto de unu kadro. Sama roboto povas ludi iomete alie en la du lokoj.

## Ekzemplo

`examples/bot-wasm` enhavas roboton skribitan en Rust (`no_std`, malpli ol 600 bajtoj kompilita). Oni konstruas ĝin per `scripts/build-bot.sh`.

## Malfacileco per buĝeto

En la komandlinio, `bot.wasm@N` (ekzemple `duel league 3 bot.wasm@4000 bot.wasm@200000`) donas al la roboto maksimume N instrukciojn por kadro. Sub la kutima buĝeto (2.000.000), superado ne plu haltigas la roboton: ĝi perdas nur tiun kadron kaj restas surloke. Sama roboto tiel fariĝas pli malforta aŭ pli forta sen ŝanĝo de eĉ unu linio de kodo, kaj `duel bot-hash` donas malsamajn fingrospurojn por malsamaj buĝetoj.

<!-- traducere: eo=automat -->
