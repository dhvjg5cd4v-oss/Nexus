# Guia de manutenção do Nexus

Leia README.md antes de mudar a integração. O alvo desktop é Windows 11 x64. O núcleo compila em Linux sem WebView. A entrada não Windows apenas informa essa limitação.

## Fronteiras

- Mantenha decisões puras em automation.rs e skins.rs. Não adicione rede nesses módulos. Config e Status em lib.rs são contratos com ui/main.tsx. Preserve valores padrão de campos novos para bancos antigos.
- lcu.rs é o único consumidor do lockfile. Nunca exponha conteúdo do arquivo, token, headers ou respostas integrais no IPC, no banco ou nos logs. Restrinja URLs ao loopback, valide a CA e rejeite redirecionamento HTTP. Não use esse cliente para dados públicos.
- desktop.rs permite comandos específicos. Não aceite URLs arbitrárias pelo IPC. Não segure o mutex durante await. storage.rs contém o histórico limitado. Nunca grave credenciais em fixtures.
- Não adicione injeção, alteração de WAD, evasão de anti-cheat, falsificação de propriedade, telemetria ou cópias de assets. Mantenha todas as automações desligadas na instalação inicial. Dados ausentes devem bloquear a ação.
- Preserve o indicador de simulação. O cenário manual testa a UI. Exercite as regras reais separadamente com fixtures sintéticas.

## Verificação

Na raiz rode npm ci, npm run build e cargo test --locked --manifest-path src-tauri/Cargo.toml. Formate com npx prettier --write ui/main.tsx ui/style.css e cargo fmt --manifest-path src-tauri/Cargo.toml. Versione ambos os lockfiles. Confira compatibilidade das versões menores entre plugins Rust e npm.

No Windows use npm run tauri dev. Teste sem cliente, configuração persistente, bandeja, inicialização e simulação. Valide instalação e desinstalação do NSIS gerado por npm run tauri build -- --bundles nsis. Antes de liberar alterações de integração, verifique o contrato autorizado da versão alvo, reconexão, eventos repetidos, troca de turno, escolhas manuais, indisponibilidade do campeão e recusa de skin sem posse. Não use partidas públicas como ambiente de teste.

A versão 0.1.1 separa processo detectado de conexão autenticada, aceita monitoramento por HTTPS sem WebSocket e mantém bloqueio de escrita sem versão válida. Artwork.tsx usa apenas URLs de imagens remotas. Updates.tsx usa o plugin Tauri e exige instalação explícita. Leia a seção de lançamento do README antes de publicar. Nunca registre ou envie a chave de assinatura ao repositório. Use scripts/manifest.mjs para verificar o instalador assinado.

A entrega inicial cobre núcleo e interface com suporte experimental às etapas 0.2–0.4. O próximo marco é validar o desktop e a LCU em Windows e medir recursos em repouso e partida. Atualize o registro de progresso no README com evidências e limitações.

O workflow manual Publicar Nexus assinado recebe o ID da compilação Windows da main e o conteúdo público do arquivo .exe.sig. Prepare .github/notes/VERSÃO.md antes de executá-lo. O job baixa o artefato original, verifica a assinatura com a chave pública e cria a release na revisão compilada. Nunca passe a chave privada em inputs do GitHub.

Na 0.1.2, lcu/version.rs lê a versão da LCU ou metadados locais. Preserve o bloqueio de escrita sem revisão válida. O Tracker de skins separa solicitação e confirmação posterior, e os dados do jogador são relidos antes do PATCH. Nunca use a preferência salva como prova de posse. A janela de cromas deve permanecer independente do fluxo da galeria e da ampliação de imagem.

## Publicação após cada atualização

Para cada atualização do aplicativo, incremente a versão em src-tauri/Cargo.toml, src-tauri/Cargo.lock e src-tauri/tauri.conf.json, adicione .github/notes/VERSÃO.md e atualize o README. Após os testes, integre na main e acompanhe release.yml até a publicação assinada. Verifique a versão em releases/latest/download/latest.json, a assinatura, o EXE e o SHA256 publicado. Informe o resultado e o caminho Configurações → Verificar atualizações. Respeite pedidos explícitos para adiar a publicação.
