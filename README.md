# Nexus 0.1.2 • branch experimental

Experimento sem instalador publicado. Além da posse definitiva, esta branch reconhece [aluguel de skin](https://support-leagueoflegends.riotgames.com/hc/pt-br/articles/207884233) já ativo se a LCU também confirmar que o ID é selecionável nesta partida. Não ativa fragmentos nem faz compras. Testado apenas com dados sintéticos.

Companion independente para League of Legends no Windows 11 x64. Versão de desenvolvimento. Este produto não é endossado pela Riot Games e não representa a Riot Games nem seus funcionários. League of Legends e Riot Games são marcas da Riot Games, Inc.

**Risco de penalidade.** A [LCU](https://developer.riotgames.com/docs/lol#league-client-api) não tem suporte oficial nem garantia de estabilidade. A Riot pede o registro do produto e a descrição dos endpoints utilizados. Reveja as [políticas](https://developer.riotgames.com/policies/general) e obtenha a autorização pertinente antes de usar ou distribuir. Aceitar partidas e tomar ações na seleção podem violar regras mesmo quando a chamada funciona. O bloqueio por versão é uma proteção operacional e não constitui autorização.

## Instalar e atualizar

Baixe o instalador x64 nos [lançamentos oficiais deste repositório](https://github.com/dhvjg5cd4v-oss/Nexus/releases/latest). Para migrar da versão 0.1.0, saia do Nexus pelo menu da bandeja antes de executar o novo instalador. O identificador do aplicativo e o banco SQLite foram mantidos. Confira os controles salvos antes de liberar ações.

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
2. Confira Diagnósticos. O monitor confirma a conexão pela leitura autenticada da fase via HTTPS. Se falhar o WebSocket, prossegue por consultas periódicas. Se a LCU não fornecer uma versão reconhecível, o Nexus consulta o recurso de versão dos executáveis locais do jogo e do cliente pela API do Windows. Sem uma versão válida, o modo é somente leitura e uma nova consulta de versão ocorre após 15 segundos. Uma versão diferente da revisada bloqueia os envios até liberação explícita. Sem autorização, mantenha o bloqueio.
3. Em Perfis, escolha a rota e adicione campeões. A seta eleva a prioridade. Auto Pick usa a primeira opção elegível no turno ativo. Auto Lock também pode confirmar uma pré-seleção manual. Uma escolha já concluída é ignorada. O cliente pode mudar entre a última consulta e a escrita.
4. Auto Accept aguarda de 0 a 10.000 ms a partir da observação do ready check. O tempo é aproximado. Há uma tentativa por fase observada, sem repetição após falha ambígua. O controle de duplicação fica em memória e não sobrevive a reinício.
5. Em Skins, escolha um campeão, clique na imagem para ampliar ou use o botão de cromas para abrir a janela de variações. As imagens vêm de CommunityDragon e Data Dragon e precisam de internet. Use **Preferir** para salvar a escolha e veja o procedimento abaixo.
6. Fechar a janela envia para a bandeja. Use o menu da bandeja para reabrir ou sair. A inicialização com o Windows é opcional.

## Aplicar a preferência durante a seleção

- Revise todas as automações antes de clicar em **Liberar ações para esta versão**. Os controles salvos podem voltar a agir juntos. Se quiser apenas a skin, desligue Auto Accept, Auto Pick e Auto Lock.
- **Manual.** Após confirmar o campeão, clique em **Aplicar preferida agora** no Dashboard ou **Verificar e aplicar** na galeria. O botão só fica disponível durante a seleção e após a revisão da versão.
- **Automático.** Em Automações, ligue **Aplicar skin preferida**. A opção começa desligada. O Nexus aguarda o campeão confirmado e a permissão de troca da sessão. Não tenta reaplicar continuamente a preferência, para preservar uma mudança posterior feita pelo jogador.
- A skin deve pertencer à conta ou ter aluguel confirmado e estar disponível para o campeão. Para cromas, o cliente precisa confirmar a posse da skin base e do croma. Salvar uma preferência não concede posse. Uma falha de verificação bloqueia a troca.
- A confirmação é lida na seleção da LCU. Por exemplo, a skin padrão do Swain tem ID 50000 e Swain Tirano tem ID 50003. Confira **Skin no cliente** e a mensagem de confirmação antes do carregamento. Se o pedido não for confirmado, use o seletor do próprio LoL.
- A partida iniciada não aceita trocas pelo Nexus. O Dashboard preserva a última seleção observada quando acompanhou o início da partida. Isso não comprova o que foi renderizado no jogo.

## Solução de problemas

- **Cliente detectado** indica processo ou arquivo de conexão encontrado. **Conectado** exige resposta da API local. O Riot Client sozinho não basta. Verifique a mensagem em Diagnósticos antes de trocar a pasta.
- Se houver erro de acesso, confirme a pasta do LoL e execute os dois programas com a mesma conta e nível de acesso. Se a porta estiver fechada ou a autenticação for recusada, feche o cliente normalmente e reabra. O monitor tentará novamente. Não copie nem compartilhe o lockfile.
- Em erro de TLS, confira data e hora do Windows e anote o código exibido. Não desative a validação de certificados.
- Uma falha de imagem não desativa a seleção. A galeria tenta fontes alternativas e informa quando a arte está indisponível.

## Arquitetura e dados

- ui/main.tsx reúne as sete páginas React, filtros, perfis e a ponte IPC. ui/style.css e signal.svg compõem o tema próprio.
- src-tauri/src/desktop.rs integra janela, bandeja, comandos e autostart. lib.rs tipa configurações e estado.
- lcu.rs executa um monitor Tokio. Eventos WebSocket relevantes disparam novas consultas HTTP. A reconciliação periódica varia de 250 ms no ready check a 15 s em repouso. Nova tentativa após 4 s sem conexão. Não há inspeção de memória do jogo.
- automation.rs decide aceitar, pré-selecionar ou confirmar. skins.rs valida a seleção isoladamente. storage.rs mantém configurações e até 300 eventos no nexus.db da pasta local do aplicativo. Diagnósticos exibe os últimos 100. O banco não é criptografado e não armazena senha da LCU.
- REST local usa GET em /lol-patch/v1/game-version, /lol-gameflow/v1/gameflow-phase, /lol-matchmaking/v1/ready-check e em /lol-champ-select/v1/{session,pickable-champion-ids,skin-carousel-skins,pickable-skin-ids}. Escritas usam POST em /lol-matchmaking/v1/ready-check/accept e PATCH em /lol-champ-select/v1/session/{actions/{id},my-selection}.
- As credenciais ficam no Rust e são usadas em loopback com a [CA pública da Riot](https://static.developer.riotgames.com/docs/lol/riotgames.pem). Não desative TLS se falhar. O catálogo consulta Data Dragon para versões, nomes e retratos, e CommunityDragon, fonte comunitária, para metadados de skins e cromas em pt_BR. Requisições públicas revelam IP e recurso solicitado aos provedores. Não há telemetria, assets do jogo empacotados, alteração de arquivos, plugins de cliente ou integração com Vanguard.

## Estado da validação

Núcleo Rust testado em Linux com testes unitários e de integração. Build TypeScript/Vite e validação do esquema Tauri concluídos. Navegação, catálogo, escolha de preferência e simulação exercitados em Chromium. A prévia não reproduz respostas da LCU. Os testes Rust exercitam decisões com dados sintéticos.

Na versão 0.1.2, os 13 testes Rust incluem validação de versão, posse, proteção de escolha manual e descarte de pedidos atrasados. Um teste externo com LCU simulada via HTTPS verificou uma única troca manual ou automática de Swain para Swain Tirano e nenhuma escrita sem posse, com seleção alterada ou partida iniciada. A janela de nove cromas de Swain Rosa de Cristal foi testada em Chromium sem alterar a altura da galeria. Esses testes não confirmam o contrato do cliente real.

Na versão 0.1.1, um servidor HTTPS de teste com certificado de laboratório confirmou a leitura da fase com erros 404 na consulta de versão e no WebSocket. A galeria carregou 51 imagens de três campeões no Chromium. A interface do atualizador foi testada com respostas simuladas. Permanecem pendentes a instalação em Windows, a atualização real entre versões assinadas, a validação da cadeia TLS e dos contratos da LCU real, o comportamento em filas especiais, as medições de desempenho e a validação da bandeja e do autostart. A versão é lida na conexão. A revisão manual não comprova compatibilidade. Falhas de formato ou posse podem impedir ações. O histórico é um registro de observações e pode perder mudanças rápidas.

## Preparar um lançamento

1. Atualize as versões em src-tauri/Cargo.toml e tauri.conf.json e sincronize o Cargo.lock. Teste, envie o commit e gere o instalador pelo workflow Windows nesse commit.
2. Em uma máquina de confiança, confira a integridade do artefato e assine o EXE extraído. Exemplo para a versão atual, com o caminho da chave configurado na variável de ambiente TAURI_SIGNING_PRIVATE_KEY_PATH e o EXE na pasta release.

```powershell
npm run tauri signer sign -- --app-version 0.1.2 release/Nexus_0.1.2_x64-setup.exe
node scripts/manifest.mjs release
```

3. Publique o EXE, .sig, latest.json e SHA256SUMS.txt juntos na release estável da tag v0.1.2. Ajuste versão e tag a cada lançamento. O script verifica assinatura, versão e nome antes de gerar o manifesto. Mantenha uma cópia protegida da chave privada fora do repositório. Sem ela, novas instalações manuais serão necessárias para trocar a chave de confiança.

## Referências consultadas

Implementação própria, sem incorporar código dos projetos abaixo.

- [Rose](https://github.com/Alban1911/Rose) ee367e5, MIT, e [CONTRIBUTING](https://github.com/Alban1911/Rose/blob/main/CONTRIBUTING.md). lcu/ e threads/ separam conexão e reação a eventos. pengu/ e ROSE-Jade dependem de uma ponte com plugins. injection/core e injection/wadalign tratam de preparação e alteração de conteúdo. utils/download/skin_sync.py sincroniza arquivos por manifesto. O Nexus conserva apenas a separação conceitual e consulta metadados públicos.
- [LTK Manager](https://github.com/LeagueToolkit/ltk-manager) 577036b, GPL v3. A divisão entre IPC, estado e serviços orientou a fronteira desktop. [League Toolkit](https://github.com/LeagueToolkit/league-toolkit) 065af35, Apache 2.0, separa formatos como WAD e texturas. Leitura desses formatos não concede direito de uso.
- [CSLoL Manager](https://github.com/LeagueToolkit/cslol-manager) 23f2308, GPL v3 com termos adicionais para DLL, em manutenção. Não há dependência de seu mecanismo.
- [Documentação da Riot](https://developer.riotgames.com/docs/lol). Não foi identificado mecanismo autorizado para equipar conteúdo não possuído. Esses itens ficam restritos ao catálogo e às preferências locais.
