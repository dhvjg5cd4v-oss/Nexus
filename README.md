# Nexus 0.1.0

Companion independente para League of Legends no Windows 11 x64. Versão de desenvolvimento. Este produto não é endossado pela Riot Games e não representa a Riot Games nem seus funcionários. League of Legends e Riot Games são marcas da Riot Games, Inc.

**Risco de penalidade.** A [LCU](https://developer.riotgames.com/docs/lol#league-client-api) não tem suporte oficial nem garantia de estabilidade. A Riot pede o registro do produto e a descrição dos endpoints utilizados. Reveja as [políticas](https://developer.riotgames.com/policies/general) e obtenha a autorização pertinente antes de usar ou distribuir. Aceitar partidas e tomar ações na seleção podem violar regras mesmo quando a chamada funciona. O bloqueio por versão é uma proteção operacional e não constitui autorização.

## Executar

Use Node.js 24, npm, Git e Rust stable. No Windows instale o Rust com host x86_64-pc-windows-msvc, Visual Studio Build Tools com desenvolvimento desktop C++ e Windows SDK, e WebView2 Runtime. Execute na raiz do pacote extraído.

```powershell
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri dev
```

Para explorar sem cliente, rode apenas `npm ci` e `npm run dev` e abra o endereço local exibido. A prévia web usa fases manuais e Ahri como exemplo. Não envia ações nem persiste configurações. Requer internet para o catálogo. No desktop use Configurações → Simulação. Esse modo suspende novos comandos, mas preserva alterações de configuração no SQLite. Requisições já enviadas não podem ser canceladas. Encerre a simulação para retomar o monitor.

Para gerar o instalador no Windows x64, rode `npm run tauri build -- --bundles nsis`. Procure o EXE em `src-tauri/target/release/bundle/nsis/`. Há um workflow manual em .github/workflows/windows.yml. O pacote não inclui binário assinado, certificado de assinatura nem instalador pré-compilado.

## Primeira utilização

1. Inicie com todas as automações desligadas. Abra o LoL. A descoberta consulta RiotClientInstalls.json em ProgramData e pastas padrão nos volumes C a Z. Em instalações personalizadas, informe a pasta absoluta que contém LeagueClient.exe. O lockfile sozinho não confirma conexão.
2. Confira Diagnósticos. O monitor exige autenticação, TLS válido, versão, sessão WebSocket e leitura da fase. Uma versão diferente da revisada bloqueia os envios até liberação explícita. Sem autorização, mantenha o bloqueio.
3. Em Perfis, escolha a rota e adicione campeões. A seta eleva a prioridade. Auto Pick usa a primeira opção elegível no turno ativo. Auto Lock também pode confirmar uma pré-seleção manual. Uma escolha já concluída é ignorada. O cliente pode mudar entre a última consulta e a escrita.
4. Auto Accept aguarda de 0 a 10.000 ms a partir da observação do ready check. O tempo é aproximado. Há uma tentativa por fase observada, sem repetição após falha ambígua. O controle de duplicação fica em memória e não sobrevive a reinício.
5. Escolha um campeão e marque favoritos ou uma preferência. Preferir não aplica a skin. Durante a seleção do mesmo campeão, com versão liberada, use Verificar e aplicar. O backend exige propriedade explícita da skin e, para cromas, também do croma. Falta de dados bloqueia a ação. O catálogo não comprova posse. Confira a alteração no cliente. O histórico local registra mudanças de IDs e resultados de chamadas.
6. Fechar a janela envia para a bandeja. Use o menu da bandeja para reabrir ou sair. A inicialização com o Windows é opcional.

## Arquitetura e dados

- ui/main.tsx reúne as sete páginas React, filtros, perfis e a ponte IPC. ui/style.css e signal.svg compõem o tema próprio.
- src-tauri/src/desktop.rs integra janela, bandeja, comandos e autostart. lib.rs tipa configurações e estado.
- lcu.rs executa um monitor Tokio. Eventos WebSocket relevantes disparam novas consultas HTTP. A reconciliação periódica varia de 250 ms no ready check a 15 s em repouso. Nova tentativa após 4 s sem conexão. Não há inspeção de memória do jogo.
- automation.rs decide aceitar, pré-selecionar ou confirmar. skins.rs valida a seleção isoladamente. storage.rs mantém configurações e até 300 eventos no nexus.db da pasta local do aplicativo. Diagnósticos exibe os últimos 100. O banco não é criptografado e não armazena senha da LCU.
- REST local usa GET em /lol-patch/v1/game-version, /lol-gameflow/v1/gameflow-phase, /lol-matchmaking/v1/ready-check e em /lol-champ-select/v1/{session,pickable-champion-ids,skin-carousel-skins}. Escritas usam POST em /lol-matchmaking/v1/ready-check/accept e PATCH em /lol-champ-select/v1/session/{actions/{id},my-selection}.
- As credenciais ficam no Rust e são usadas em loopback com a [CA pública da Riot](https://static.developer.riotgames.com/docs/lol/riotgames.pem). Não desative TLS se falhar. O catálogo consulta Data Dragon para versões, nomes e retratos, e CommunityDragon, fonte comunitária, para metadados de skins e cromas em pt_BR. Requisições públicas revelam IP e recurso solicitado aos provedores. Não há telemetria, assets do jogo empacotados, alteração de arquivos, plugins de cliente ou integração com Vanguard.

## Estado da validação

Núcleo Rust testado em Linux com testes unitários e de integração. Build TypeScript/Vite e validação do esquema Tauri concluídos. Navegação, catálogo, escolha de preferência e simulação exercitados em Chromium. A prévia não reproduz respostas da LCU. Os testes Rust exercitam decisões com dados sintéticos.

Permanecem pendentes a compilação nativa e instalação Windows, a validação da cadeia TLS e dos contratos da LCU real, o comportamento em filas especiais, as medições de desempenho e a validação da bandeja e do autostart. A versão é lida na conexão. A revisão manual não comprova compatibilidade. Falhas de formato ou posse podem impedir ações. O histórico é um registro de observações e pode perder mudanças rápidas.

## Referências consultadas

Implementação própria, sem incorporar código dos projetos abaixo.

- [Rose](https://github.com/Alban1911/Rose) ee367e5, MIT, e [CONTRIBUTING](https://github.com/Alban1911/Rose/blob/main/CONTRIBUTING.md). lcu/ e threads/ separam conexão e reação a eventos. pengu/ e ROSE-Jade dependem de uma ponte com plugins. injection/core e injection/wadalign tratam de preparação e alteração de conteúdo. utils/download/skin_sync.py sincroniza arquivos por manifesto. O Nexus conserva apenas a separação conceitual e consulta metadados públicos.
- [LTK Manager](https://github.com/LeagueToolkit/ltk-manager) 577036b, GPL v3. A divisão entre IPC, estado e serviços orientou a fronteira desktop. [League Toolkit](https://github.com/LeagueToolkit/league-toolkit) 065af35, Apache 2.0, separa formatos como WAD e texturas. Leitura desses formatos não concede direito de uso.
- [CSLoL Manager](https://github.com/LeagueToolkit/cslol-manager) 23f2308, GPL v3 com termos adicionais para DLL, em manutenção. Não há dependência de seu mecanismo.
- [Documentação da Riot](https://developer.riotgames.com/docs/lol). Não foi identificado mecanismo autorizado para equipar conteúdo não possuído. Esses itens ficam restritos ao catálogo e às preferências locais.
