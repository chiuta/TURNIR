# DUEL

Um duelo 1 contra 1 numa arena com obstáculos. Cada jogador tem três vidas por ronda, um disparo e uma esquiva. A simulação usa apenas números inteiros, por isso as mesmas entradas dão a mesma partida em qualquer dispositivo. Daqui vêm os replays verificáveis.

## Controlos

| | Jogador A | Jogador B |
|---|---|---|
| Movimento | W A S D | setas |
| Disparo | F | K |
| Esquiva | G | L |

No telemóvel aparecem uma cruz de direções e dois botões. Sozinho diante do computador, funcionam os dois conjuntos de teclas.

## Modos

- **Contra o bot**, **dois jogadores no mesmo teclado**, **bot contra bot**.
- **Em rede:** um hospeda e recebe um código de sala, o outro entra com ele. A ligação é direta entre navegadores (WebRTC); se não resultar, a partida passa pelo relé do servidor TURNIR. O netcode é rollback: o teu jogo não espera pela rede.
- **Duelo da sombra:** cada um grava uma fita e depois joga uma manga contra a fita do outro. Não precisam de estar ligados ao mesmo tempo.
- **Ecrã grande:** o jogo corre no projetor, os telemóveis são comandos.

## Replays

Depois de qualquer partida podes descarregar um ficheiro `.tdr` ou mostrá-lo como uma sequência de códigos QR. Aberto de novo, o replay é simulado outra vez e rejeitado se não der o resultado que afirma. A partir de um replay podes:

- ver os momentos-chave encontrados automaticamente;
- **assumir o controlo:** pões em pausa e jogas tu uma das partes a partir desse fotograma, contra as entradas gravadas da outra;
- jogar a partida inteira contra a fita de um dos jogadores;
- treinar um **fantasma** (tabela ou rede pequena) que imita o estilo de um jogador.

## Regras opcionais

Handicap (menos vidas para uma das partes), draft de regras (quem perde a ronda escolhe uma mutação), quatro mutações (projéteis rápidos, esquiva rápida, arena alterada, disparo rápido) e a vantagem do empate, usada pelo leilão de handicap.

## Acessibilidade

- **Som:** o adversário e os projéteis ouvem-se em estéreo; a altura do som indica a posição na vertical.
- **Às cegas:** sem imagem, só pelo som.
- **Locutor:** comentário falado da partida (romeno, inglês, húngaro), com a voz do navegador.
- **Tátil:** um pulso para um projétil à esquerda, dois para a direita, mais longos quando está perto.

Nenhuma destas funções foi ainda experimentada por jogadores cegos ou com surdocegueira; são uma primeira proposta.

## Bots

- **Script:** uma lista de regras da forma `când pericol și eschiva == 0 : lateral eschiva`. `duel script-help` descreve a linguagem; a página tem um editor.
- **WebAssembly:** qualquer linguagem que compile para WASM. O contrato está em [../BOT-WASM.md](../BOT-WASM.md).

## Linha de comandos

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

O UDP não é cifrado e não autentica o adversário: usa-o numa rede de confiança.

<!-- traducere: pt=automat -->
