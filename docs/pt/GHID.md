# Guia do organizador

De um portátil vazio até ao arquivo do torneio. Tudo o que se segue funciona sem internet, numa rede local.

## 1. Instalação

Descarrega os binários para o teu sistema na página de versões do repositório, ou compila:

```sh
cargo build --release          # binarele: target/release/turnir și target/release/duel
```

## 2. Crias o torneio

```sh
turnir games                                   # profilele de joc disponibile
turnir new cupa.json --name "Cupa clubului" --game duel --format groups --groups 2 --bo 3
turnir add cupa.json "Ana"
turnir add cupa.json "Bogdan"                  # … și ceilalți
```

Formatos: `single`, `double`, `rr` (todos contra todos), `swiss`, `groups` (grupos, depois eliminatórias). Para um jogo que não seja o DUEL, os resultados são reportados pelos participantes; para o DUEL, o resultado vem do replay.

Opcionalmente, uma chave de assinatura para o registo de arbitragem:

```sh
turnir keygen arbitru.key          # ține fișierul doar la tine; cheia publică se tipărește
export TURNIR_KEY=arbitru.key      # de acum fiecare salvare semnează jurnalul
```

## 3. Arrancas o servidor

```sh
turnir serve cupa.json --bind 0.0.0.0 --port 7878 --token un-cod-lung-de-arbitru
```

| Endereço | Para quem |
|---|---|
| `/?token=…` | árbitro: partidas, participantes, programa, emissão, registo |
| `/joc` | participantes, com o código pessoal (vês-o na página do árbitro) |
| `/pronostic` | espectadores: prognósticos comprometidos |
| `/pagina` | a página pública do torneio |
| `/overlay?view=…` | fontes para o OBS: `scoreboard`, `standings`, `bracket`, `schedule`, `moment`, `odds`, `predictions`, `ticker` |
| `/duel` | o jogo |
| `/buzunar` | o torneio de bolso (não tem ligação com o torneio do servidor) |
| `/arhiva` | o torneio num único ficheiro HTML |

O servidor não tem HTTPS. Usa-o na rede da sala, não na internet.

## 4. O sorteio

Quando um participante abre `/joc` com o seu código, o telemóvel submete sozinho uma palavra secreta, sob a forma de impressão. Quando já entraram todos:

1. Na página do árbitro, em **Participantes**, carregas em **Fechar submissões**. Os telemóveis revelam sozinhos as suas palavras.
2. Carregas em **Aplicar o sorteio**. Os cabeças de série saem de todas as palavras; nem tu podes escolher a ordem.
3. Carregas em **Iniciar o torneio**.

Se alguém deixar de abrir a página, **Aplicar sem os ausentes** faz o sorteio a partir das palavras reveladas. Se não queres sorteio, inicias diretamente o torneio antes de fechar as submissões.

## 5. As partidas

- **DUEL:** cada participante carrega na ligação da partida na sua página. Um hospeda, o outro entra com o código da sala. No fim, o replay segue sozinho para o torneio; o servidor volta a simulá-lo e tira o resultado.
- **Outro jogo:** cada parte escreve o resultado. Torna-se oficial quando os relatórios coincidem; se diferirem, a partida entra em disputa e decides tu.
- **Alguém está ausente** (grupos ou suíço, DUEL): carregas em **X está ausente** no cartão da partida. O adversário joga contra o fantasma de X. Só funciona se X já tiver pelo menos uma partida jogada no torneio.
- **Leilão de handicap:** qualquer um dos dois o pode propor a partir da sua página. Depois de ambos submeterem, as regras da partida são as que saem das ofertas, e o servidor deixa de aceitar outro tipo de replay. **Cancelar o leilão** apaga-o.
- **Júri:** com `--jury N` na criação do torneio, um replay só se torna resultado depois de N outros participantes o terem simulado de novo nos seus telemóveis.

## 6. Programa

```sh
turnir schedule-auto cupa.json --start "2026-12-20 10:00" --slot 30 --stations 2 --pause 15 --fair
turnir schedule-check cupa.json
```

`--fair` coloca primeiro, em cada fase, os mais descansados. `schedule-check` mostra os conflitos e a pausa mais curta entre duas partidas do mesmo participante.

## 7. Emissão

Cada `overlay?view=…` é uma fonte de navegador para o OBS, com fundo transparente. Em **Emissão** escolhes a partida mostrada; **Mostrar a partida que mais conta** escolhe aquela cujo resultado mais move as hipóteses de título. Para uma partida de DUEL jogada no projetor, com os telemóveis como comandos, abres a ligação **Ecrã grande** da mesma página.

## 8. No fim

```sh
turnir verify cupa.json            # jurnalul, semnătura, tabloul refăcut din operații, tragerea
turnir archive cupa.json cupa.html
turnir rating cupa.json            # ratinguri Elo și Glicko-2
```

O arquivo é um único ficheiro HTML com o quadro, o registo, o jogo e todos os replays; qualquer pessoa o pode abrir e voltar a simular cada partida. Vê também [VERIFICARE.md](VERIFICARE.md).

## 9. Desistências, indícios e épocas

- **Enquanto o `turnir serve` está a correr:** os comandos do terminal que escrevem no ficheiro do torneio recusam-se a fazê-lo; para o servidor ou usa a página do árbitro. Se mesmo assim o ficheiro mudar no disco (cópia, edição), o servidor volta a lê-lo e recusa a ação, para que a possas repetir.
- **Antes do evento:** `turnir doctor` verifica a porta, o endereço na rede local (o que os telemóveis escrevem), o relógio, a escrita no disco e se tens uma chave de assinatura. O `turnir serve` mostra agora também o endereço real do computador.
- **Um jogador sai ou é desqualificado:** `turnir withdraw turneu.turnir „Nume”` (ou **Desistir** ao lado do nome dele, no separador Participantes). Os jogos que lhe restam perdem-se por falta de comparência: o adversário recebe o resultado vencedor mínimo e o jogador que desistiu fica na classificação com o que jogou até então. A desistência entra no registo e é refeita com `turnir verify`. Não se pode anular a partir do programa; se foi um erro, usa a cópia do ficheiro feita antes (faz uma antes de cada desistência). Se os dois adversários de uma partida desistiram, o resultado é lançado pelo árbitro.
- **Indícios de abandono ou de partida combinada:** `turnir audit turneu.turnir` lê os replays guardados e mostra as partidas em que um jogador não carrega em nada, não dispara de todo, mantém o mesmo toque ou em que os dois têm entradas idênticas. São indícios, não veredictos: as partidas sem replay (resultado comunicado por pessoas) não podem ser examinadas.
- **O que mudou entre dois ficheiros:** `turnir diff a.turnir b.turnir` mostra se um estado continua o outro ou onde os históricos se separam, e depois os participantes e as partidas que diferem.
- **Época:** `turnir season --registry sezon.json t1.turnir t2.turnir …` verifica cada torneio repetindo as operações e leva a classificação Glicko-2 de um torneio para o seguinte; o ficheiro de registo guarda as classificações para a época seguinte.

## Quando algo não funciona

- **Um telemóvel não chega ao servidor:** verifica `--bind 0.0.0.0` e se o telemóvel está na mesma rede; o endereço é o IP do portátil, com a porta.
- **Dois jogadores não conseguem ligar-se diretamente:** ao fim de alguns segundos, a partida passa sozinha pelo relé do servidor.
- **Um resultado errado foi confirmado:** **Reabrir**, enquanto nenhuma partida que dependa dele tiver resultado.
- **O participante vê um alarme vermelho sobre o registo ou a chave:** o telemóvel dele viu uma história diferente da atual. Pára e esclarece à frente de todos.

<!-- traducere: pt=automat -->
