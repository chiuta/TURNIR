# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md)

**Torneios de e-sports onde nada se aceita de palavra.**

O TURNIR organiza torneios para os jogos que já jogas: inscrições, quadros, resultados confirmados pelas duas partes, classificações, ratings e grafismos para a transmissão. Com o DUEL, o seu próprio jogo um contra um, cada resultado é recalculado a partir do replay, em qualquer telemóvel. Implementação clean-room em Rust, sem contas nem servidores de jogo. Licença: Apache-2.0.

![DUEL](site/img/duel.png)

## O que podes verificar por ti

- O resultado de uma partida: o replay é simulado de novo
- O registo de arbitragem: encadeado por impressões e assinado com Ed25519
- O quadro: reconstruído a partir das operações registadas
- O sorteio: feito com as palavras secretas de todos os participantes
- Um jogador ausente: jogado por um fantasma verificado fotograma a fotograma
- Os prognósticos dos espectadores: comprometidos antes da partida, avaliados com a pontuação de Brier

## Início rápido

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
```

## Limites

Ainda não foi usado num torneio com pessoas e telemóveis reais. O servidor não tem HTTPS e foi pensado para uma rede local. A documentação completa, as medições e os limites conhecidos estão em romeno no README principal.

- [Página de apresentação](https://chiuta.github.io/TURNIR/)
- [Guia do organizador](docs/GHID.md)
- [README completo (romeno)](README.md)
