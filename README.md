# Dockyard

[![CI](https://github.com/maxeinstein-dev/Dockyard/actions/workflows/ci.yml/badge.svg)](https://github.com/maxeinstein-dev/Dockyard/actions/workflows/ci.yml)

**Site:** [maxsueleinstein.dev/dockyard](https://maxsueleinstein.dev/dockyard/) · **Baixar:** [último Release](https://github.com/maxeinstein-dev/Dockyard/releases/latest)

Aplicativo desktop para Windows 11 que troca a barra de tarefas por um dock personalizável, com widgets, lançador e espaços de trabalho.

> **Status:** versão **1.1.1**, de 29/11/2026, publicada no [GitHub Releases](https://github.com/maxeinstein-dev/Dockyard/releases) com instalador e atualização automática. Os pacotes de atualização são assinados, e o app confere a assinatura antes de instalar. A 1.0.0 (5/11/2026) fechou as fases A a G da [spec 0004](docs/specs/0004-paridade-primodock.md) e as funcionalidades F1 a F13 do [estudo 0002](docs/estudos/0002-melhorias-e-funcionalidades.md). O dock ocupa o lugar da barra de tarefas (com restauração garantida) e traz apps fixados e abertos com prévias, espaços de trabalho, dock na base ou nas laterais, 18 widgets, o lançador, 17 estilos, temas, pacotes de ícones, português e inglês. Depois da 1.0 entraram o Ciclo dentro do Calendário ([spec 0031](docs/specs/0031-ciclo-no-calendario.md)) e correções de estabilidade. O que ainda não existe está em [limitações](docs/limitacoes.md). O projeto é de uso pessoal e também mostra arquitetura e desenvolvimento desktop. O Dockyard é independente e não é afiliado ao PrimoDock.

## Instalar

Baixe o `Dockyard_<versão>_x64-setup.exe` do [último Release](https://github.com/maxeinstein-dev/Dockyard/releases/latest), ou gere o instalador (`pnpm tauri build`, ver abaixo) e execute `src-tauri/target/release/bundle/nsis/Dockyard_<versão>_x64-setup.exe`. Ele roda no **Windows 11** (o Windows 10 não foi testado), instala **só para o seu usuário** (sem pedir administrador) e fala **português ou inglês**, conforme o idioma do Windows. A partir da 0.4.0 o Dockyard procura versões novas sozinho e avisa; ele só atualiza quando você clica em **Atualizar**, em Sobre. Rodar o `setup.exe` de uma versão nova por cima da instalada também atualiza: ele sobrescreve sem desinstalar antes, e a pasta, os atalhos e a entrada em "Aplicativos instalados" ficam como estavam. O instalador **não é assinado**: o SmartScreen do Windows avisa, e é preciso escolher "Mais informações › Executar assim mesmo". Em Configurações, "Iniciar com o Windows" abre o Dockyard ao entrar. Para desinstalar, use "Aplicativos instalados" do Windows; os seus dados ficam, a menos que você peça para apagá-los.

## Objetivos

- Criar um dock personalizável e útil para o dia a dia.
- Usar React + TypeScript na interface e Tauri 2 + Rust na camada desktop/nativa.
- Manter arquitetura modular, testes e documentação de decisões.
- Evoluir gradualmente de launcher para recursos de gerenciamento de janelas.
- Manter os dados localmente sempre que possível.

## Documentos

- [`roadmap.md`](docs/roadmap.md): etapas, entregas, escopo do MVP e critérios de aceitação.
- [`limitacoes.md`](docs/limitacoes.md): o que o Dockyard não faz hoje e o que pode surpreender.
- [`architecture.md`](docs/architecture.md): arquitetura, componentes, dados e contratos.
- [`adr/README.md`](docs/adr/README.md): registro de decisões arquiteturais.
- [`adr/0001-stack-desktop.md`](docs/adr/0001-stack-desktop.md): stack.
- [`adr/0002-arquitetura-modular.md`](docs/adr/0002-arquitetura-modular.md): limites entre camadas.
- [`adr/0003-persistencia-local.md`](docs/adr/0003-persistencia-local.md): persistência.
- [`adr/0004-escopo-windows.md`](docs/adr/0004-escopo-windows.md): plataforma e barra de tarefas.
- [`adr/0005-ferramentas-de-desenvolvimento.md`](docs/adr/0005-ferramentas-de-desenvolvimento.md): ferramentas, versões e CI.
- [`adr/0006-janelas-do-dock-e-paineis.md`](docs/adr/0006-janelas-do-dock-e-paineis.md): janelas do dock e dos painéis, click-through e memória.
- [`adr/0007-configuracoes-logs-e-i18n.md`](docs/adr/0007-configuracoes-logs-e-i18n.md): configurações, logs e textos.
- [`adr/0008-persistencia-sqlite-e-widgets.md`](docs/adr/0008-persistencia-sqlite-e-widgets.md): SQLite, contrato de widgets e testes end-to-end.
- [`adr/0009-dock-substitui-a-barra-de-tarefas.md`](docs/adr/0009-dock-substitui-a-barra-de-tarefas.md): o dock no lugar da barra de tarefas.
- [`adr/0010-gpu-no-processo-do-navegador.md`](docs/adr/0010-gpu-no-processo-do-navegador.md): GPU no processo do navegador.
- [`adr/0011-spike-dock-nativo.md`](docs/adr/0011-spike-dock-nativo.md): o dock nativo em Direct2D.
- [`adr/0012-contas-google.md`](docs/adr/0012-contas-google.md): contas Google.
- [`estudos/0002-melhorias-e-funcionalidades.md`](docs/estudos/0002-melhorias-e-funcionalidades.md): melhorias e funcionalidades até a 1.0.
- [`specs/`](docs/specs/): specs e planos de cada fase.

## Stack

- **Frontend:** React, TypeScript, Vite.
- **Desktop:** Tauri 2.
- **Integração nativa:** Rust e APIs compatíveis com Windows.
- **Persistência:** SQLite para dados estruturados e arquivos de configuração quando fizer sentido.
- **Testes:** Vitest, React Testing Library e testes Rust; testes end-to-end com WebdriverIO e `@wdio/tauri-service` (`pnpm test:e2e`, num build isolado que nunca toca nos seus dados; ver o [ADR 0008](docs/adr/0008-persistencia-sqlite-e-widgets.md)).
- **Distribuição:** instalador Windows gerado pelo ecossistema Tauri.

Versões fixadas na Fase 0 (detalhes e motivos no [ADR 0005](docs/adr/0005-ferramentas-de-desenvolvimento.md)):

| Componente | Versão |
|---|---|
| Tauri | 2.12 (`tauri` 2.12.3, `@tauri-apps/cli` 2.12.2) |
| React | 19.3 |
| Vite | 8.3 |
| TypeScript | 6.0 |
| Rust | 1.99.0 (`rust-toolchain.toml`) |
| Node.js | 24 (`.nvmrc`) |
| pnpm | 11.20.0 (`packageManager`) |

As versões exatas de todas as dependências ficam travadas em `pnpm-lock.yaml` e `src-tauri/Cargo.lock`.

## Desenvolvimento

### Pré-requisitos (Windows 11)

- [Node.js](https://nodejs.org/) 24 e [pnpm](https://pnpm.io/) 11 (`corepack enable` instala a versão do `packageManager`).
- [Rust](https://rustup.rs/) via rustup, com toolchain MSVC. O `rust-toolchain.toml` instala a versão certa automaticamente.
- Visual Studio Build Tools com o workload **Desktop development with C++**.
- WebView2 Runtime (já vem no Windows 11).
- **Controle Inteligente de Aplicativos (Smart App Control) desativado.** Com ele ativo, o Windows bloqueia os build scripts do cargo (executáveis locais sem assinatura) e nada do lado Rust compila.

### Comandos

```bash
pnpm install              # dependências do frontend
pnpm tauri dev            # abre o app em modo desenvolvimento
pnpm tauri build          # build de release com o instalador NSIS
pnpm tauri build --no-bundle  # só o executável, sem instalador
```

Verificações (as mesmas dos jobs `frontend` e `rust` da CI). `pnpm check` roda todas em sequência e para na primeira que falhar. O `pnpm install` liga o gancho de pre-push (`.githooks/pre-push`), que roda o `pnpm check` antes de cada push de branch; para enviar sem ele, `git push --no-verify`.

```bash
pnpm check
```

Ou uma a uma:

```bash
pnpm lint
pnpm format:check
pnpm typecheck
pnpm test
pnpm build

cd src-tauri
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Testes end-to-end (a CI roda o job `e2e` com estes mesmos comandos). O build de teste usa uma identidade e uma pasta de dados temporária próprias: **não abre o seu Dockyard nem toca nos seus dados**, mas mostra um segundo dock na tela por alguns segundos.

```bash
pnpm test:e2e:build       # gera o build de teste (feature e2e)
pnpm test:e2e             # roda os specs do WebdriverIO
```

### Sair uma versão

Uma versão sai por tag (spec 0019 G3). Suba a `version` nos três arquivos (`package.json`, `src-tauri/tauri.conf.json` e `src-tauri/Cargo.toml`, com o `Cargo.lock` que o `cargo` atualiza), abra o PR e faça o merge. Depois, na `main` atualizada, crie a tag no commit desse merge e envie: `git tag vX.Y.Z && git push origin vX.Y.Z`. O workflow `release.yml` confere que a tag bate com as três versões, compila o instalador, assina com a chave do updater (os secrets `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) e publica o Release com o `latest.json`, que é onde os Dockyards instalados procuram a versão nova. Sem essa chave, quem já instalou não recebe mais atualizações.

## Princípios

1. Entregar valor em incrementos pequenos.
2. Não implementar todos os widgets antes de validar a base.
3. Não permitir que falha de um widget encerre o aplicativo inteiro.
4. Usar permissões mínimas para comandos e plugins.
5. Não expor segredos no frontend nem em logs.
6. Evitar abstrações sem necessidade comprovada.
7. Manter decisões técnicas relevantes em ADRs.

## Estado atual

O Dockyard abre um dock que **ocupa o lugar da barra de tarefas do Windows**: reserva a borda da tela, esconde a barra nativa (por padrão; dá para deixá-la visível ou automática em Configurações) e a devolve exatamente como estava ao encerrar, de qualquer jeito que o programa termine ([ADR 0009](docs/adr/0009-dock-substitui-a-barra-de-tarefas.md)):

- ícones com ampliação, rótulo e ponto indicador; o clique atravessa a área transparente em volta do dock;
- **apps fixados** ([spec 0006](docs/specs/0006-fase-b-apps.md)): escolha na lista de programas instalados (a mesma do menu Iniciar) ou **solte um programa ou atalho no dock** para fixá-lo, com o ícone real; o clique abre o programa e o botão direito mostra o mesmo menu da barra do Windows (tarefas, recentes, Abrir, Remover); **arraste um app no dock** para mudar a ordem (ou use Configurações › Apps do dock);
- **programas abertos** ([spec 0009](docs/specs/0009-fase-d-janelas.md)): os apps fixados que estão abertos ganham o indicador, e o clique traz a janela para a frente, minimiza ou passa para a próxima janela do programa; os abertos que não estão fixados aparecem depois dos widgets (dá para esconder em Configurações); o botão do meio do mouse abre uma nova instância e o botão direito abre um menu (fechar janela, fixar no dock);
- **prévias** ([spec 0015](docs/specs/0015-fase-e-previas.md)): passar o mouse sobre um programa aberto mostra o cartão com as miniaturas ao vivo das janelas, para ativar ou fechar cada uma; o cartão também abre pelo teclado, e o **Espiar** deixa as outras janelas transparentes para mostrar só a escolhida ([spec 0027](docs/specs/0027-previas-pelo-teclado.md));
- **espaços de trabalho** ([spec 0013](docs/specs/0013-fase-c-espacos-de-trabalho.md)): cada espaço tem os seus itens e as suas janelas, por monitor; troca pelas bolinhas, pela roda do mouse sobre o dock, por `Ctrl+Alt+1…9` ou pelo menu. Um monitor pode ficar fixo num espaço, e quem é desconectado volta com o mesmo espaço ([spec 0030](docs/specs/0030-itens-e-espaco-por-monitor.md));
- **dock na base ou nas laterais** da tela ([spec 0028](docs/specs/0028-dock-lateral.md)), com **espaçadores** ([spec 0022](docs/specs/0022-espacadores.md)), **pilhas de widgets** ([spec 0023](docs/specs/0023-pilhas-de-widgets.md)) e **pastas** como Downloads e a Lixeira ([spec 0025](docs/specs/0025-pastas-no-dock.md));
- **economia de bateria** ([spec 0021](docs/specs/0021-economia-de-bateria.md)): fora da tomada, ou com a economia de energia do Windows ligada, o dock atualiza menos coisas sozinho;
- **selos de notificação** ([spec 0016](docs/specs/0016-selos-de-notificacao.md)) nos ícones e **arrastar entre o dock e as pastas** ([spec 0018](docs/specs/0018-arrastar-entre-dock-e-pastas.md)): um app solto numa pasta abre nela, e arquivos soltos num app abrem com ele;
- 17 **estilos de barra** (Nativo, Liquid Glass, Meia-noite, Rocket, Prateleira Aqua, Neon, Papel, Flutuante e as skins Retrô, Clássico 98, Fósforo, Tático, Medieval 8-bit, Caçador, Cyberpunk, Fliperama e Espacial), além de skins próprias lidas de uma pasta, **temas** que aplicam de uma vez o estilo, o pacote de ícones e a cor do indicador ([spec 0020](docs/specs/0020-temas.md)), efeito ao passar o mouse e indicador, em Configurações › Aparência do dock;
- **relógio com data** no fim do dock e **bandeja do sistema** hospedada pelo Dockyard: o botão direito num ícone abre o menu do próprio programa;
- **widgets** ([spec 0017](docs/specs/0017-fase-f-widgets.md)), 18 ao todo, cada um um item do dock que abre o próprio painel: Relógio, Relógio mundial, Progresso do tempo, Nota, Atividade (CPU e memória), Atividade de rede, Calendário (com uma conta Google, com as tarefas e a seção Ciclo, [spec 0031](docs/specs/0031-ciclo-no-calendario.md)), Contagem regressiva, Pomodoro, Lista de tarefas, Beber água, Tocando agora, Uso do Claude, Clima, Layout do teclado, Capturas de tela, Arquivos recentes e Lançador;
- o **lançador** (Alt+Espaço, [spec 0012](docs/specs/0012-lancador.md)), no estilo do Ulauncher: apps, contas, conversões de unidades e moedas, busca na web por palavra-chave, páginas de configurações, arquivos e pastas, caminhos, janelas abertas e o histórico da área de transferência;
- o app de **Configurações** (Geral, Aparência, Comportamento, Espaços, Apps, Widgets, Lançador, Contas e Sobre, com busca; [spec 0029](docs/specs/0029-configuracoes-reorganizadas.md)), que também **exporta e importa** as configurações ([spec 0026](docs/specs/0026-exportar-importar.md)), e o painel **Sobre**, com o **tour** de boas-vindas ([spec 0019](docs/specs/0019-fase-g-extras.md) G2);
- ícone na bandeja para mostrar ou ocultar o dock, abrir as Configurações e sair;
- **Iniciar com o Windows** ([spec 0008](docs/specs/0008-fechamento-do-mvp.md)), desligado por padrão;
- **pacotes de ícones** ([spec 0007](docs/specs/0007-fase-b4-icones.md)): 18 embutidos, escolhidos em Aparência, e pacotes próprios lidos da pasta `IconPacks`, como recurso avançado (há um exemplo em [`docs/examples/icon-packs`](docs/examples/icon-packs/)). Cada programa fixado também pode ter o **próprio ícone** ([spec 0024](docs/specs/0024-icone-por-app.md)): o original do Windows, o de outro pacote ou uma imagem PNG ou ICO.

Onde ficam os seus dados (o que fala com a internet está em [limitações › O que usa a rede](docs/limitacoes.md#o-que-usa-a-rede)). A pasta e o banco continuam com o nome `dockmax`, de antes do renome, de propósito:

| O quê | Onde |
|---|---|
| Preferências | `%APPDATA%\dev.maxsueleinstein.dockmax\settings.json` |
| Widgets e notas | `%APPDATA%\dev.maxsueleinstein.dockmax\dockmax.db` (SQLite) |
| Cópias de segurança e recuperação | `dockmax.db.bak-v*` e `dockmax.db.corrompido-*`, na mesma pasta: o Dockyard nunca apaga seu banco nem esses arquivos, só renomeia um banco danificado |
| Pacotes de ícones (opcional) | `%APPDATA%\dev.maxsueleinstein.dockmax\IconPacks\<id>\` |
| Logs, sem dados pessoais | `%LOCALAPPDATA%\dev.maxsueleinstein.dockmax\logs` |
| Acesso à conta Google (se conectada) | cofre de credenciais do Windows, cifrado para o seu usuário ([privacidade](docs/privacidade.md)) |

O [estudo 0002](docs/estudos/0002-melhorias-e-funcionalidades.md) guiou o caminho até a 1.0: primeiro melhorias no que existia (memória, robustez, acessibilidade), depois as funcionalidades F1 a F13. A F14 (extensões do lançador) saiu do plano, e a F15 (temas sazonais) fica para depois.

## Licença

[Uso pessoal](LICENSE) © 2026 Maxsuel Einstein. Todos os direitos reservados. As versões até a 0.2.0 foram publicadas sob a licença MIT.
