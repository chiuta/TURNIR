# O que podes verificar por ti próprio

O TURNIR foi feito para que não seja preciso acreditar em ninguém: nem no organizador, nem no servidor, nem neste documento.

| Afirmação | Como verificas | O que não cobre |
|---|---|---|
| O resultado de uma partida DUEL é o que foi jogado | `duel verify meci.tdr`, ou abres o replay na página do jogo; o arquivo tem o botão **Reverificar todo o torneio** | Não prova quem segurou o comando |
| O registo de arbitragem não foi reescrito | `turnir verify cupa.json`; os telemóveis dos participantes comparam sozinhos a impressão | Um registo não assinado pode ser refeito de ponta a ponta por quem tiver o ficheiro |
| O registo é do organizador | `turnir verify cupa.json --pubkey <cheia anunțată>` | A chave tem de ser anunciada por outra via que não o ficheiro |
| O quadro decorre do que aconteceu | `turnir verify` refaz o torneio a partir das operações e compara-o | A verificação existe só na linha de comandos, não no arquivo |
| O sorteio não foi arranjado | `turnir verify` recalcula a ordem a partir das palavras reveladas | Quem não revela a sua palavra pode ser deixado de fora, à vista de todos |
| O fantasma do ausente jogou com honestidade | O servidor compara cada fotograma com o modelo guardado no ficheiro | O fantasma é tão bom quanto os replays de que aprendeu |
| O leilão de handicap foi respeitado | O replay leva as regras; o servidor recusa o que foi jogado de outra forma | — |
| Um prognóstico não foi alterado depois da partida | A impressão submetida antes tem de corresponder à revelação | Os nomes não são contas: quem chega primeiro fica com eles |
| Uma liga de bots é a que foi publicada | `duel league … --expect <amprentă>` | — |
| Um resultado de torneio de bolso é real | A página verifica as assinaturas Ed25519 de ambos os adversários | Quem perde os dados do navegador perde a chave |

## O que ninguém verificou

- Um torneio com pessoas e telemóveis reais.
- O relé de partida entre duas redes diferentes.
- A implementação do Ed25519 por um auditor.
- O comando `keygen` no Windows (compila, não foi executado).
- O som, o locutor e as vibrações, com jogadores que precisam deles.

Os problemas em aberto estão em [../ISSUES.md](../ISSUES.md).

<!-- traducere: pt=automat -->
