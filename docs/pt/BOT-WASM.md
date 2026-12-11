# Bots DUEL em WebAssembly

Um bot pode ser escrito em qualquer linguagem que compile para WebAssembly. A página DUEL
carrega-o a partir de «Escreve o teu próprio bot» → «Joga contra um bot .wasm…».

## O contrato

O módulo não pode pedir nenhuma importação e tem de exportar:

| Export | Assinatura | Função |
| --- | --- | --- |
| `memory` | memória linear | a página escreve o estado nela |
| `state` | `() -> i32` | endereço de uma zona de pelo menos 1024 inteiros de 32 bits (alinhada a 4) |
| `think` | `(n: i32, me: i32) -> i32` | recebe quantos inteiros foram escritos e que jogador és (0 ou 1); devolve as teclas |

As teclas são uma soma de bits: cima 1, baixo 2, esquerda 4, direita 8, tiro 16, esquiva 32.
«Cima» significa y menor. O tiro sai na direção para onde olhas, ou seja, a última direção de movimento.

## O estado (inteiros de 32 bits)

| Índice | Conteúdo |
| --- | --- |
| 0 | fotograma atual |
| 1 | 1 se o jogo terminou |
| 2 | o vencedor (−1 em jogo, 2 empate) |
| 3–4 | a pontuação dos dois jogadores |
| 5 | fotogramas restantes da pausa entre rondas (0 = joga-se) |
| 6 | fotograma da ronda |
| 7 | quantas rondas é preciso ganhar |
| 8 | rondas jogadas |
| 9–16 | jogador 0: x, y, direção x, direção y, vida, espera de tiro, espera de esquiva, esquiva em curso |
| 17–24 | jogador 1, igual |
| 25 | mutações ativas (bits) |
| 26 | quem escolhe a mutação na pausa (2 = ninguém) |
| 27 | eventos do fotograma |
| 28 | número de obstáculos, seguido de 4 inteiros para cada um (x0, y0, x1, y1) |
| depois dos obstáculos | número de projéteis, depois (x, y, proprietário) para cada um |

A arena tem 16000 × 9000 unidades. O estado é cortado aos 1024 inteiros.

## Isolamento

- O bot corre numa thread separada (Web Worker), num módulo sem importações: não pode chamar nada do navegador.
- O ficheiro tem no máximo 1 MB e a memória do módulo no máximo 16 MB.
- Se `think` não responder em 400 ms ou lançar um erro, o bot é parado e fica quieto até ao fim do jogo.
- O bot vê o estado com um fotograma de atraso (por vezes mais), porque a resposta vem de outra thread.

A repetição de um jogo com um bot .wasm é uma repetição normal: guarda as teclas, não o bot, por isso verifica-se da mesma forma.

## Na linha de comandos

Desde a 0.9, o `duel` executa bots .wasm com um interpretador próprio: `duel league bot.wasm 3`, `duel demo --a bot.wasm`, `duel tape --pilot bot.wasm`.

- Cada decisão tem um orçamento de 2 000 000 de instruções; o bot que o ultrapassa fica quieto até ao fim do jogo. O resultado é o mesmo em qualquer máquina.
- O interpretador não tem aritmética de vírgula flutuante: um bot que a use é parado com uma mensagem clara.
- Aqui o bot vê o estado sem atraso; na página, com um fotograma de atraso. O mesmo bot pode jogar de forma ligeiramente diferente nos dois sítios.

## Exemplo

`examples/bot-wasm` contém um bot escrito em Rust (`no_std`, menos de 600 bytes compilado). Constrói-se com `scripts/build-bot.sh`.

## Dificuldade através do orçamento

Na linha de comandos, `bot.wasm@N` (por exemplo `duel league 3 bot.wasm@4000 bot.wasm@200000`) dá ao bot no máximo N instruções por fotograma. Abaixo do orçamento habitual (2.000.000), ultrapassá-lo já não pára o bot: perde apenas esse fotograma e fica quieto. Assim, o mesmo bot fica mais fraco ou mais forte sem mudar uma única linha de código, e `duel bot-hash` dá impressões digitais diferentes para orçamentos diferentes.
<!-- traducere: pt=automat -->
