# Nexus 1.5.0

Companion independente para League of Legends no Windows 11 x64. Este produto não é endossado pela Riot Games e não representa a Riot Games nem seus funcionários. League of Legends e Riot Games são marcas da Riot Games, Inc.

**Risco de penalidade.** A [LCU](https://developer.riotgames.com/docs/lol#league-client-api) não tem suporte oficial nem garantia de estabilidade. A Riot pede o registro do produto e a descrição dos endpoints utilizados. Reveja as [políticas](https://developer.riotgames.com/policies/general) e obtenha a autorização pertinente antes de usar ou distribuir. Aceitar partidas e tomar ações na seleção podem violar regras mesmo quando a chamada funciona. O bloqueio por versão é uma proteção operacional e não constitui autorização.

## Instalar e atualizar

Baixe o instalador x64 nos [lançamentos oficiais deste repositório](https://github.com/dhvjg5cd4v-oss/Nexus/releases/latest). A chave de atualização mudou na versão 0.2.0. Para migrar de qualquer versão 0.1.x, faça a instalação manual. Saia do Nexus pelo menu da bandeja antes de executar o novo instalador. O identificador do aplicativo e o banco SQLite foram mantidos. Confira os controles salvos antes de liberar ações.

A partir da 0.1.1, em **Configurações → Verificar atualizações**, o aplicativo consulta o manifesto público latest.json no GitHub. Se houver versão mais nova, confirme a instalação para baixar, validar e reiniciar. O aplicativo bloqueia o início da instalação durante fila ou partida detectada. A assinatura do atualizador Tauri valida o pacote e a versão. O instalador não possui assinatura Authenticode e o Windows pode mostrar um alerta. Não há consulta automática em segundo plano.

## Executar

Use Node.js 24, npm, Git e Rust stable. No Windows instale o Rust com host x86_64-pc-windows-msvc, Visual Studio Build Tools com desenvolvimento desktop C++ e Windows SDK, e WebView2 Runtime. Execute na raiz do pacote extraído.

```powershell
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

Para explorar sem cliente, rode apenas `npm ci` e `npm run dev` e abra o endereço local exibido. A prévia web usa fases manuais e Ahri como exemplo. Não envia ações nem persiste configurações. Requer internet para o catálogo. No desktop use Configurações → Simulação. Esse modo suspende novos comandos, mas preserva alterações de configuração no SQLite. Requisições já enviadas não podem ser canceladas. Encerre a simulação para retomar o monitor.

Para gerar o instalador no Windows x64, rode `npm run tauri build -- --bundles nsis`. Procure o EXE em `src-tauri/target/release/bundle/nsis/`. Há um workflow manual em .github/workflows/windows.yml. O código-fonte não inclui chave privada nem instalador pré-compilado.

## Primeira utilização

1. Inicie com todas as automações desligadas. Abra o LoL. A descoberta busca os caminhos de LeagueClient.exe e LeagueClientUx.exe em execução pelo Windows, o arquivo RiotClientInstalls.json em ProgramData, Arquivos de Programas e pastas padrão nos volumes C a Z. Em instalações personalizadas, informe a pasta absoluta que contém LeagueClient.exe. O lockfile sozinho não confirma conexão.
2. Confira **Diagnósticos** no Dashboard. O monitor confirma a conexão pela leitura autenticada da fase via HTTPS. Se falhar o WebSocket, prossegue por consultas periódicas. Se a LCU não fornecer uma versão reconhecível, o Nexus consulta o recurso de versão dos executáveis locais do jogo e do cliente pela API do Windows. Sem uma versão válida, o modo é somente leitura e uma nova consulta de versão ocorre após 15 segundos. Uma versão diferente da revisada bloqueia os envios até liberação explícita. Sem autorização, mantenha o bloqueio.
3. Em **Script**, clique em Top, Jungle, Mid, ADC ou Sup no mapa. Selecione **Pick** para definir os campeões de Pré-pick e Auto Pick ou **Ban** para configurar o Auto Ban. Clique nos retratos para montar cada lista. A seta sobe a prioridade e a lixeira remove o campeão. A busca e o filtro de classe usam o catálogo online do Data Dragon.
4. Ative cada função no **Dashboard** e revise a versão do cliente antes de liberar ações. A instalação nova começa com tudo desligado. A migração mantém rotas e Auto Accept. As antigas opções de escolha e confirmação são ignoradas.
5. Fechar a janela envia para a bandeja. Use o menu da bandeja para reabrir ou sair. A inicialização com o Windows é opcional.

## Runas, feitiços e atrasos

1. Abra o LoL e, em **Script → rota → Pick**, adicione um campeão. Expanda **Runas · Feitiços** abaixo dele. Cada par de rota e campeão tem sua própria configuração. Retirar o campeão da lista suspende a aplicação e preserva o perfil para quando ele voltar.
2. Selecione uma página válida já salva no cliente. A lista pode levar cerca de 45 segundos para atualizar. Auto Runas ativa a página por ID e nome, sem criar, editar ou excluir runas. Se a página for renomeada, selecione-a novamente.
3. Escolha dois feitiços diferentes para D e F. Na Jungle, inclua Golpear. Feitiços ausentes do inventário ou pares incompletos bloqueiam o envio. A configuração de feitiços é compartilhada entre contas. Confira os perfis antes de ativar.
4. No **Dashboard**, ligue Auto Runas e Auto Spells de forma independente. Ambos começam desligados. O Nexus aguarda a confirmação do campeão na seleção, inclusive manual, e verifica o turno concluído. Faz uma tentativa por recurso, campeão e partida. Mudanças posteriores no LoL não são reaplicadas continuamente. Consulte os eventos e confira o resultado no cliente antes do carregamento.
5. Os atrasos de Auto Pick e Auto Ban vão de 0 a 10.000 ms desde a primeira observação do turno ativo. O pré-pick permanece imediato. A medição é aproximada. Um atraso alto pode ultrapassar o tempo restante.

## Nexus 1.5.0 • Overlay avançado

Em **Personalização → Widgets**, marque as informações que deseja mostrar. A atualização preserva a lista anterior. **Destacar** abre uma janela independente quando o overlay está visível. Arraste a janela com a trava e a passagem de cliques desativadas. **Agrupar** devolve o widget ao painel. O Nexus guarda posições por widget. Centralizar restaura a distribuição inicial. Ctrl + Shift + F10 e os modos de exibição controlam o conjunto. No OBS, capture cada janela destacada separadamente.

O gráfico de LP usa a diferença desde a primeira leitura disponível nas últimas 24 horas, 7 ou 30 dias. São necessárias duas leituras. As metas começam em 3 vitórias e +50 LP, podem ser editadas e usam os totais da fila selecionada em Progresso, separados por conta e reiniciados à meia-noite local. A meta de elo continua independente. Escolha um tema ou ajuste as cores de fundo, texto e destaque.

Em **Personalização → Transferir overlay**, exporte o JSON na pasta Downloads. Ele leva posições, widgets, metas, aparência, preferências de exibição e o apelido de transmissão. Não inclui credenciais, histórico de jogos, identificadores da conta ou configurações de automação. Importe o arquivo no outro computador e clique em Aplicar layout. O modo Streamer já ativo no destino é preservado. Posições fora dos monitores disponíveis voltam à distribuição inicial.

## Nexus 1.4.0 • Calendário de partidas

Em Progresso → Calendário, consulte o mês atual e os 11 anteriores por conta e fila. Verde indica ganho de LP, vermelho indica perda. Dias neutros ou sem leituras ficam sem destaque. Selecione um dia para consultar o placar, o aproveitamento, a duração e o saldo de LP. A semana vai de segunda a domingo e pode atravessar o mês. Os totais usam os registros locais disponíveis. Um asterisco indica dados parciais conhecidos. Cada sessão é um dia local com partidas. A melhor e a pior sessão do mês usam os saldos completos de LP.

A migração mantém os resultados salvos e preenche durações antigas quando a partida volta a aparecer no cliente. Dias apagados antes da atualização podem não ser recuperáveis. As mudanças de divisão e elo passam a ser registradas na 1.4.0 por horário de observação. Entre duas leituras, mudanças intermediárias podem passar despercebidas. Reinícios de temporada também podem aparecer como mudanças de elo.

## Nexus 1.3.0 • Análise de desempenho

Progresso → Desempenho mostra até 10 jogos recentes por fila. Cada nota abre o relatório Pós-partida. As faixas de quatro horas e os dias da semana usam a hora local de início. A lista de adversários conta as derrotas por campeão em todas as rotas, apenas com times adversários completos. A presença de um campeão não demonstra a causa da derrota.

A nota local de 0 a 10 usa KDA, CS, dano a campeões, ouro e visão. Exceto pelo KDA, os indicadores são por minuto. Para cada indicador, a referência é a média de pelo menos 3 valores nas 10 partidas anteriores da mesma fila, podendo misturar rotas. A diferença relativa é (valor − média) / máximo(valor, média), ou zero se ambos forem zero. Com pelo menos 3 indicadores válidos, a nota é 5 + 5 × média das diferenças relativas. Destaques exigem diferença relativa absoluta de pelo menos 0,10. A nota não é oficial da Riot.

As leituras locais GET /lol-match-history/v1/games/{gameId} e /lol-match-history/v1/game-timelines/{gameId} complementam os resumos em segundo plano fora da seleção e da partida. O cache em memória é separado por conta. O farm soma tropas e monstros do participante identificado em registros de 10, 20 e 30 minutos com tolerância de 5 segundos. Dados ausentes ficam de fora da média.

## Nexus 1.2.0 • Assistente de seleção

O Dashboard compara as equipes durante a seleção 5x5. Usa intenções aliadas e campeões visíveis dos adversários. Os perfis locais de dano, tanque, controle forte e linha de frente são estimativas independentes da build. Perfis desconhecidos ficam fora da contagem.

A partir de três fontes de um mesmo tipo de dano que superem as demais fontes de dano combinadas, o painel sinaliza excesso. Para sugerir picks, exclui sua própria posição da análise e prioriza as lacunas dos aliados, mantendo a ordem do Script nos empates. Exibe vitórias, derrotas e taxa de vitória na amostra recente de Solo/Duo e Flex. Não altera automações. A consulta de disponibilidade é independente e só exibe opções da rota confirmadas pelo cliente, sem bans nem conflito com escolhas visíveis. Na simulação, uma lista de exemplo aparece se Mid estiver vazio.

## Nexus 1.1.1 • Correções na Pesquisa

- O placar mantém o espaço dos retratos mesmo quando as imagens falham. Nomes, KDA, itens e estatísticas continuam nas colunas corretas.
- A busca reconhece mais formatos de histórico e consulta os detalhes de partidas com resumos incompletos. O Nexus exige a identificação do jogador ao recuperar detalhes.
- Quando o cliente não confirma as derrotas, o Nexus consulta a classificação da mesma fila. Se o total ainda for incerto, a taxa de vitória da temporada fica oculta.
- Falhas de leitura, restrições de acesso e resultados vazios têm mensagens distintas. Use **Tentar novamente** para repetir uma consulta incompleta.

A disponibilidade dos dados depende do cliente do LoL. O Nexus não importa estatísticas do OP.GG.

A Pesquisa trata um zero no campo de derrotas de terceiros como inconclusivo. Para exibir a porcentagem, exige um valor positivo na consulta inicial ou uma confirmação positiva da classificação com a mesma conta, fila e quantidade de vitórias. Essa cautela também pode ocultar uma sequência invicta legítima. A taxa das partidas recentes é calculada separadamente. A recuperação de resumos tem orçamento de quatro segundos e no máximo três consultas simultâneas. Acesso negado e limites de consulta interrompem a leitura da lista.

## Nexus 1.1.0 • Pesquisa de jogadores

- Abra **Pesquisa**, digite o Riot ID completo no formato **Nome#TAG** e clique em **Buscar**. O Nexus usa o servidor do cliente conectado, sem chave de API adicional.
- Consulte ícone, nível, elo, LP, vitórias, derrotas e aproveitamento em Solo/Duo e Flex.
- Filtre até 20 partidas recentes por fila e confira sequências, campeões, rotas, KDA, farm por minuto e dano médio.
- Abra uma partida para conferir participantes, itens, KDA, dano, farm e visão. Clique em um Riot ID disponível para pesquisar esse jogador.
- A estrela salva favoritos. As oito buscas recentes ficam no computador, separadas por perfil. O modo Streamer oculta essas listas e suspende o registro de pesquisas. Os nomes pesquisados continuam visíveis nos resultados.

A consulta depende do cliente aberto e dos dados que ele disponibiliza. Perfis privados, jogadores de outros servidores ou partidas incompletas podem limitar a consulta. Para conhecer a tela em simulação, selecione o exemplo Lótus Azul#BR1.

O filtro considera somente as partidas retornadas na consulta. Os cartões de elo usam os contadores da ranqueada. Para as médias, cada jogo com dados disponíveis tem o mesmo peso. KDA usa (abates + assistências) dividido pelo maior valor entre mortes e 1. A sequência cobre o início da lista em ordem decrescente de data. Use **Limpar** para remover buscas recentes e a estrela para remover um favorito. O histórico de terceiros fica em memória, separado dos seus recordes, metas e saldo diário.

## Nexus 1.0.0 • Nova interface, desempenho e estabilidade

- O **Dashboard** reúne fase da partida, atalhos, automações e diagnósticos. O cartão **Hoje** mostra percentual de vitórias, placar e saldo diário de LP. Selecione Solo/Duo ou Flex e clique em **Ver progresso** para abrir a mesma fila.
- Em **Script**, consulte o primeiro pick e ban de todas as rotas e abra uma lista diretamente pela tabela ou pelo mapa.
- **Progresso** mostra elo e evolução de LP lado a lado em telas largas. **Personalização** ganhou uma nova prévia. **Configurações** organiza atualizações, perfis, notificações e opções do aplicativo.
- A interface reaproveita o catálogo de campeões da mesma versão. O placar ao vivo recebe atualizações independentes do histórico. Eventos e relatórios inalterados deixam de ser reenviados a cada consulta.
- Se o salvamento falhar, o Nexus restaura os últimos ajustes confirmados. Depois de uma interrupção, a interface tenta restabelecer a comunicação automaticamente. A janela do overlay tenta se centralizar quando o monitor anterior fica indisponível.

A atualização mantém os perfis, as prioridades do Script, os ajustes do overlay e o histórico local da versão 0.8.0.

Use **Dashboard → Automações → Ajustar atrasos** para editar os tempos. A barra lateral indica o perfil e respeita o modo Streamer. O seletor do cartão Hoje também determina a fila do overlay.

## Nexus 0.8.0 • Sessão diária, perfis e notificações

- **Hoje** no Progresso e no overlay acumula vitórias, derrotas e saldo de LP por conta e fila. Os totais sobrevivem ao relog e à reinicialização do Nexus. A virada acontece à meia-noite local do Windows. Partidas contam no dia em que terminam.
- **Progresso → Calendário → Resultados diários** mostra as datas disponíveis dos últimos 30 dias, com jogos, placar, percentual de vitórias e saldo de LP. O histórico depende do cliente. O Nexus sinaliza saldo parcial quando faltou uma leitura de elo antes da primeira partida.
- **Perfis por conta** separam escolhas, banimentos, runas, feitiços, automações, atrasos e liberação de versão. A primeira conta identificada herda os ajustes anteriores. As demais começam com automações desligadas. Confira a conta ao atualizar.
- **Configurações → Notificações do Windows** permite ativar avisos de partida encontrada, seleção de campeões, turno de pick e fim de partida. Os avisos começam desligados e há um botão de teste.

O perfil ativo aparece no Dashboard, em Script e nas Configurações. Sem conexão, as edições valem para o último perfil carregado. Caminho do cliente, ajustes do overlay e notificações são compartilhados. O SQLite associa perfis ao PUUID localmente. O Nexus verifica a identidade antes de avaliar ações do lobby. Avisos dependem da permissão de notificações do Windows e da detecção da fase pelo cliente. A simulação não dispara avisos automáticos.

## Nexus 0.7.0 • Overlay e troca de ordem

- **Auto Pick** reconhece o pré-pick do Nexus quando uma troca de ordem muda a ação de seleção. O Nexus confere o turno atual e preserva uma escolha manual diferente.
- **Personalização** substitui a janela compacta por um overlay independente. Escolha Minimalista, Completo ou Streamer e ajuste largura, fonte, cor, opacidade e fundo.
- Selecione perfil, elo e LP, últimos dez jogos, sequência de vitórias, sessão, meta e estatísticas ao vivo. A fila segue a aba Progresso.
- **Modo Streamer** substitui o nick e a tag por um apelido e oculta o ícone no overlay e no perfil de Progresso.
- **Ctrl + Shift + F10** mostra ou oculta a janela. A bandeja também permite centralizá-la. A posição fica salva, com opções para travar e repassar cliques ao jogo.

O overlay começa oculto em modo manual. Para jogar, prefira janela sem bordas. A tela cheia exclusiva pode cobrir o overlay.


Em **Personalização → Exibição**, escolha modo manual, sempre, em partida, fora da partida ou seleção de campeões. Os modos por fase dependem da conexão ou da simulação. A alternância manual vale até a condição de exibição mudar. Para arrastar, desmarque a trava e a passagem de cliques. No OBS, escolha a janela **Nexus • Overlay** e confira a prévia antes de transmitir. O modo Streamer permanece ativo ao mudar de modelo até você desmarcá-lo.

## Progresso e fila

Selecione Solo/Duo ou Flex em **Progresso**. O overlay compartilha essa escolha e fica acima de janelas comuns. Tela cheia exclusiva pode ocultá-la. A seção ao vivo acompanha a partida atual independentemente do filtro do histórico.

### Pós-partida e recordes

Em **Progresso → Visão geral → Partidas recentes**, cada partida mostra a data e a hora local de início. Clique nela ou abra **Pós-partida** para analisar o último jogo disponível. O seletor permite consultar até dez partidas da fila. Os dados podem demorar a aparecer até o cliente atualizar o histórico.

O relatório compara KDA, farm total, CS por minuto, dano a campeões, ouro obtido e visão com as médias de até dez jogos anteriores da mesma fila. Cada indicador conta só as leituras válidas, sem incluir o jogo selecionado. Farm soma tropas e monstros. Para calcular o KDA sem mortes, o divisor é 1. A diferença é o valor da partida menos a média, sem ajuste de duração exceto no CS/min.

Em **Recordes**, o Nexus mantém as melhores marcas observadas por conta e fila, incluindo a maior sequência visível no histórico e o maior aumento de LP entre leituras. O aumento pode incluir mais de uma partida. O histórico inicial normalmente cobre 60 partidas de todos os modos e pode buscar mais páginas para cobrir o dia. O SQLite guarda apenas o melhor valor, o horário e o campeão quando disponíveis para cada recorde. As marcas persistem entre sessões e temporadas. O relatório usa o histórico disponível em memória.

### Meta de elo

Em **Progresso → Definir meta**, escolha o elo, a divisão, o LP alvo e o ganho esperado por vitória. O valor inicial sugerido é 20 LP e pode ser ajustado. A estimativa arredonda para cima o LP restante dividido pelo ganho informado. Ela pressupõe vitórias consecutivas e ganho constante. A barra mede o avanço desde a definição do alvo. Acima de Mestre, defina a meta em LP, pois os cortes de Grão-Mestre e Desafiante variam.

O SQLite mantém cada meta por conta e fila até sua alteração ou remoção. As metas da simulação ficam em memória. Se o elo atual estiver indisponível, a estimativa fica suspensa.

### Champion Pool

A tabela agrupa as partidas válidas da fila selecionada entre até 60 jogos recentes de todos os modos. Ordene por jogos, taxa de vitória ou KDA e filtre por mínimo de 1, 3, 5 ou 10 partidas. O KDA soma abates e assistências e divide pelas mortes acumuladas. Se não houver mortes, a tabela sinaliza isso e usa divisor 1 para ordenar. Dados ausentes aparecem como travessão. O resumo e a lista de partidas recentes permanecem limitados a dez jogos.

### Fontes de dados

O perfil e o elo usam GET em /lol-summoner/v1/current-summoner e /lol-ranked/v1/current-ranked-stats. O histórico usa /lol-match-history/v1/products/lol/{current-summoner ou PUUID}/matches em três páginas iniciais, com extensão até 15 páginas se ainda houver partidas recentes. O painel mostra até dez partidas da fila. O sinal + marca o limite inferior da sequência quando todas as partidas disponíveis são vitórias. O resultado depende da cobertura e do atraso do histórico local.

A sessão diária identifica os resultados pelo ID de cada partida antes de limitar a lista visual a dez. O SQLite guarda por conta e fila o mês atual e os 11 anteriores, mais seis dias para completar a primeira semana, com IDs, resultados, durações disponíveis e horários de término (início quando falta a duração), além de leituras de abertura e fechamento de elo. Remakes identificados são excluídos. A cada atualização, o Nexus tenta recuperar os jogos disponíveis no cliente e preserva os resultados já registrados. O saldo compara a leitura atual com o último elo conhecido do dia anterior quando não há jogos intermediários conhecidos ou com a primeira leitura do dia. Sem leitura anterior à primeira partida, o saldo é parcial. O histórico de partidas isoladamente não informa o ganho individual de LP. A virada é detectada na atualização seguinte do cliente. O saldo considera 100 LP por divisão até Mestre. Reinícios de temporada podem distorcer o saldo. O SQLite guarda o PUUID, a fila e leituras de pontos com horário. A cada atualização da fila, mantém até 31 dias de leituras e preserva as últimas 11 mesmo que mais antigas. O gráfico mostra o saldo desde a primeira leitura nas últimas 24 horas, 7 dias ou 30 dias. Cada mudança de pontos e a primeira leitura após 24 horas sem registro geram uma amostra. Dados anteriores à 0.4.0 não têm horário e aparecem somente nas variações. Cada variação pode cobrir várias partidas. O perfil e o placar ao vivo ficam em memória.

Durante InProgress, o Nexus consulta por HTTPS a Live Client Data API local na porta 2999 em /liveclientdata/allgamedata, com cliente separado sem credenciais da LCU. Somente os dados do jogador ativo são exibidos. Sem identificação única ou conexão válida, o painel aguarda dados. A consulta é independente da seleção de campeões.

## Comportamento

- **Auto Accept** aceita uma partida pendente após o atraso configurado de 0 a 10.000 ms, uma vez por fase observada.
- **Pré-pick** indica o primeiro campeão disponível na fase PLANNING, sem confirmar.
- **Auto Ban** bane no turno local e pula campeões indicados ou escolhidos pela equipe.
- **Auto Pick** confirma no turno local, mesmo com pré-pick desligado. Se o campeão indicado pelo Nexus ficar indisponível, tenta a próxima opção elegível. Uma indicação manual diferente bloqueia a ação.
- Sem rota configurada, dados necessários ou opções elegíveis, a seleção fica manual. O Nexus relê a sessão antes do envio, mas ainda pode haver mudanças entre a leitura e a escrita. O controle de repetição fica em memória e reinicia com o aplicativo.

## Solução de problemas

- **Cliente detectado** indica processo ou arquivo de conexão encontrado. **Conectado** exige resposta da API local. O Riot Client sozinho não basta. Verifique a mensagem em Diagnósticos no Dashboard antes de trocar a pasta.
- Se houver erro de acesso, confirme a pasta do LoL e execute os dois programas com a mesma conta e nível de acesso. Se a porta estiver fechada ou a autenticação for recusada, feche o cliente normalmente e reabra. O monitor tentará novamente. Não copie nem compartilhe o lockfile.
- Em erro de TLS, confira data e hora do Windows e anote o código exibido. Não desative a validação de certificados.

## Integração e dados

O monitor usa HTTPS em loopback com a [CA da Riot](https://static.developer.riotgames.com/docs/lol/riotgames.pem) e eventos WebSocket quando disponíveis. As credenciais ficam no Rust. O catálogo consulta Data Dragon para versões, nomes e retratos. O armazenamento local da interface conserva os metadados de campeões da última versão consultada. Os retratos continuam remotos. A pasta local do aplicativo contém nexus.db com configurações e até 300 eventos.

- Pesquisa usa GET em /riotclient/region-locale, /lol-summoner/v1/alias/lookup, /lol-summoner/v2/summoners/puuid/{puuid}, /lol-summoner/v1/summoners, /lol-ranked/v1/ranked-stats/{puuid}, /lol-ranked/v1/league-ladders/{puuid}, /lol-match-history/v1/products/lol/{puuid}/matches e /lol-match-history/v1/games/{gameId}. O comando aceita apenas região, Riot ID ou partida da última consulta. A interface recebe campos selecionados, sem PUUID ou ID de conta do jogador. Os itens usam metadados e imagens remotas do Data Dragon.
- GET em /lol-patch/v1/game-version, /lol-gameflow/v1/gameflow-phase, /lol-matchmaking/v1/ready-check e /lol-champ-select/v1/{session,pickable-champion-ids,bannable-champion-ids}.
- Se a lista principal de banimentos estiver vazia ou retornar HTTP 404, o monitor consulta /lol-lobby-team-builder/champ-select/v1/bannable-champion-ids. Se ambas as listas estiverem vazias ou ausentes, consulta /lol-champ-select/v1/all-grid-champions e verifica bloqueios, seleções e intenções. Só IDs positivos são elegíveis. Consulte os eventos de Auto Ban no Dashboard para identificar bloqueios ou recusas.
- POST em /lol-matchmaking/v1/ready-check/accept e PATCH em /lol-champ-select/v1/session/actions/{id}.

- GET em /lol-perks/v1/pages e /lol-collections/v1/inventories/{summonerId}/spells. PUT em /lol-perks/v1/currentpage e PATCH em /lol-champ-select/v1/session/my-selection para os dois feitiços.

## Estado da validação

Na 1.5.0 passaram 63 testes Rust e 14 testes com `node --experimental-strip-types --test tests/*.mjs`. Build da interface concluído. A simulação em Chromium cobriu prévia de widgets separados, temas, metas, exportação e importação, arquivo inválido, Streamer e troca de fila. Janelas nativas, restauração em múltiplos monitores, atalho e gravação em Downloads ainda dependem de validação manual no Windows.

Na 1.4.0 passaram 59 testes Rust e 11 testes com `node --experimental-strip-types --test tests/*.mjs`, incluindo migração do SQLite, deduplicação, virada de ano, semanas e elos superiores. Build concluído. A simulação em Chromium entre 760 e 1500 px cobriu a troca de mês, dia e fila, os limites do calendário, a tabela diária e a aba Desempenho. A instalação no Windows e o histórico real da LCU ainda precisam de validação.

Na 1.3.0 passaram 57 testes Rust e 7 testes com `node --experimental-strip-types --test tests/*.mjs`. Build da interface concluído. Simulação em Chromium entre 760 e 1500 px cobriu a troca de fila, horários, dias, seleção de relatório e dados insuficientes. Linhas do tempo e adversários validados com dados sintéticos. Ainda falta validar a instalação e o retorno da LCU real no Windows.

Na 1.2.0 passaram 54 testes Rust e três testes de composição com `node --experimental-strip-types --test tests/advisor.mjs`. O build passou e a simulação em Chromium cobriu larguras de 760 a 1500 px, indisponibilidade dos retratos, edição da lista, saída da seleção e filtro diário. Dados de seleção sintéticos. Validação com a LCU real e instalação no Windows seguem pendentes.

Na 1.1.1, 52 testes passaram. Os novos testes cobrem resumos compactos, números em texto, identidades parciais ou conflitantes, confirmação das derrotas, negativa de acesso e recuperação de partidas com um servidor local de teste. No Chromium, o erro do nome vertical foi reproduzido com retratos bloqueados. Após a correção, itens de 23 pixels e a coluna do jogador foram verificados de 760 a 1800 pixels. A consulta ao perfil real relatado ainda precisa ser validada no LoL.

Na 1.1.0, os 47 testes do núcleo passaram, incluindo validação de Riot ID, perfis privados, identificação de participantes, ranqueadas, partidas repetidas e dados parciais. No Chromium foram verificadas consultas simuladas, detalhes das duas equipes, navegação por participante, persistência e isolamento das listas locais e larguras de 760 a 1450 px. O contrato foi conferido no esquema da LCU. Ainda é necessário validar a busca no cliente real.

Na 1.0.0, 41 testes do núcleo passaram localmente. Em um teste de sincronização com 100 eventos sintéticos, a resposta do núcleo ocupou 3.305 bytes inicialmente e 238 bytes na consulta seguinte sem alterações, antes de acrescentar o estado da janela. Isso mede o tamanho da mensagem. O uso de CPU e memória em uma partida real ainda precisa ser medido. Foram verificados no Chromium o layout de 760 a 1440 px, o catálogo, as cinco rotas, o histórico, o overlay e os avisos. Uma simulação da comunicação com o desktop exercitou falhas de leitura e gravação e a troca de perfil. O cliente real, a instalação no Windows e a recuperação de posição entre monitores precisam de validação manual.

Na 0.8.0, 39 testes do núcleo passaram localmente. Os cenários incluem reabertura do SQLite com 20 jogos, histórico parcial, remakes, mudança de dia no fuso de São Paulo, migração e isolamento de perfis e avisos por transição. A interface foi verificada no Chromium com dados simulados. As notificações do Windows e a troca de conta com cliente real ainda precisam de validação manual.

Na 0.7.0, 35 testes do núcleo passaram localmente, incluindo troca de ordem com novo ID de ação, preservação de escolha manual, regras de exibição, privacidade e persistência. No Chromium foram verificadas a prévia e a janela simulada, a troca de fila e a regressão do histórico. A interação com o Windows, o OBS e o lobby real ainda precisa de validação no cliente.

Na 0.6.0, testes sintéticos cobrem a comparação de partidas, dados parciais, recordes, isolamento de contas e filas e exclusão de remakes. A interface foi testada no Chromium com o fuso de São Paulo e dados simulados.

Na 0.5.0, testes Rust cobrem isolamento das metas, dados incompletos, resultados sem mortes, remakes e a separação entre o resumo e o Champion Pool. A simulação no Chromium verificou edição, troca de fila, cálculo de vitórias, filtros e ordenação.

Na 0.4.0, testes Rust verificaram os temporizadores, a seleção confirmada, os feitiços, a migração do SQLite e a separação de filas. O Chromium exercitou o editor por campeão e os filtros do gráfico. Um teste local com HTTPS simulado conferiu os métodos, destinos e corpos de uma troca de página e uma de feitiços. Os endpoints e permissões da versão real do cliente ainda precisam de confirmação.

Na 0.3.0, testes sintéticos exercitam dados de conta, sequência, promoção, KDA ao vivo, armazenamento e a grade de banimentos. A interface de progresso foi testada no Chromium com dados simulados. A validação das APIs no cliente real continua pendente.

Na 0.2.2, testes sintéticos cobrem listas com IDs negativos e a sequência de pré-pick, banimento e escolha. A correção do Auto Ban ainda precisa de confirmação no cliente real.

A interface Script foi testada em Chromium com o catálogo real do Data Dragon. A verificação cobriu as cinco rotas, listas independentes, busca, reordenação e remoção. O mapa é uma ilustração esquemática própria. O emblema em ui/crest.svg também serve de fonte para o ícone do Windows.

Na migração para automações, o build TypeScript/Vite e os testes Rust passaram em Linux. Em Chromium, com catálogo sintético, foram verificados os quatro controles e a separação de listas por rota. As sessões de teste são sintéticas. Permanecem pendentes a instalação, bandeja e inicialização no Windows, a atualização assinada e a validação autorizada da LCU real, incluindo os campos de intenção, fases e disponibilidade. Não use partidas públicas para testes.

## Publicar pelo GitHub Actions

O fluxo **Compilar e publicar Nexus** exige que a chave pública de `src-tauri/tauri.conf.json` corresponda à chave privada do segredo de repositório `NEXUS_SIGNING_KEY`. Use uma chave dedicada ao atualizador Tauri, gerada sem senha para este fluxo. Guarde um backup privado protegido fora do GitHub. Restrinja a edição de workflows a mantenedores de confiança.

1. Atualize as versões em Cargo.toml, Cargo.lock e tauri.conf.json e escreva as notas em `.github/notes/VERSÃO.md`. Envie as alterações à main.
2. Ao enviar a nova versão de `src-tauri/tauri.conf.json` para a main, o fluxo **Compilar e publicar Nexus** inicia automaticamente. Acompanhe a execução em Actions. Para repetir uma tentativa que falhou, use **Run workflow** na main.
3. Confira no lançamento o EXE, a assinatura, latest.json e SHA256SUMS.txt. A assinatura do atualizador não substitui o Authenticode. Uma troca de chave exige instalação manual pelos usuários da chave antiga.

## Publicação alternativa com assinatura local

1. Atualize as versões em src-tauri/Cargo.toml e tauri.conf.json e sincronize o Cargo.lock. Teste, envie o commit e gere o instalador pelo workflow Windows nesse commit.
2. Em uma máquina de confiança, confira a integridade do artefato e assine o EXE extraído. Exemplo para a versão atual, com o caminho da chave configurado na variável de ambiente TAURI_SIGNING_PRIVATE_KEY_PATH e o EXE na pasta release.

```powershell
npm run tauri signer sign -- --app-version 1.5.0 release/Nexus_1.5.0_x64-setup.exe
node scripts/manifest.mjs release
```

3. Publique o EXE, .sig, latest.json e SHA256SUMS.txt juntos na release estável da tag v1.5.0. Ajuste versão e tag a cada lançamento. O script verifica assinatura, versão e nome antes de gerar o manifesto. Mantenha uma cópia protegida da chave privada fora do repositório. Sem ela, novas instalações manuais serão necessárias para trocar a chave de confiança.
