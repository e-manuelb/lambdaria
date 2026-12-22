# M4.5 · build mode · Fluent keys

Generated from `keys.js` by `tools/keys-md.mjs`. Both `pt` and `en` exist for every key. Placeables use Fluent syntax (`{ $x }`, `{ $n -> [one] … *[other] … }`).

## New keys (109)

| key | PT | EN | where used |
|---|---|---|---|
| `hud-build` | Projeto | Project | HUD button label (desktop) and its accessible name |
| `hud-build-label` | Modo construção (tecla P) | Build mode (key P) | HUD button tooltip / accessible description |
| `build-title` | Modo construção | Build mode | panel title |
| `build-tab-project` | Projeto | Project | panel tab |
| `build-tab-workshop` | Oficina | Workshop | panel tab |
| `build-tab-oncall` | Plantão | On call | panel tab |
| `build-track` | Trilha { $track } | { $track } track | track chip under the tabs (accessible name) |
| `build-external` | { $label } (abre o GitHub numa nova aba) | { $label } (opens GitHub in a new tab) | accessible name of every link to github.com |
| `build-intro` | Seu projeto é um repositório seu no GitHub, criado a partir do modelo da trilha. Os testes rodam no seu GitHub Actions; o Lambdaria só lê o resultado e nunca roda o seu código. | Your project is a repository of your own on GitHub, made from the track template. Tests run on your GitHub Actions; Lambdaria only reads the result and never runs your code. | Project tab, not linked |
| `build-step-create` | Crie seu projeto | Create your project | Project tab, step 1 title |
| `build-step-create-hint` | Abre o GitHub no modelo { $template }. Dê um nome e deixe o repositório público. | Opens GitHub on the { $template } template. Pick a name and keep the repository public. | Project tab, step 1 |
| `build-create-button` | Criar meu projeto no GitHub | Create my project on GitHub | Project tab, step 1 button |
| `build-step-link` | Cole o endereço e vincule | Paste the address and link it | Project tab, step 2 title |
| `build-link-label` | Endereço do repositório | Repository address | Project tab, URL field label |
| `build-link-placeholder` | https://github.com/voce/seu-repo | https://github.com/you/your-repo | Project tab, URL field placeholder |
| `build-link-button` | Vincular | Link | Project tab, link button |
| `build-linking` | Vinculando… | Linking… | Project tab, link button while busy |
| `build-refused-bad-url` | Isso não parece um endereço de repositório. Use o formato https://github.com/voce/seu-repo. | That does not look like a repository address. Use the form https://github.com/you/your-repo. | link refused: BadUrl |
| `build-refused-not-found` | Não achamos esse repositório. Confira o endereço e se ele já foi criado. | We could not find that repository. Check the address and that it was created. | link refused: NotFound |
| `build-refused-private` | Esse repositório é privado. Deixe-o público nas configurações dele no GitHub e tente de novo. | That repository is private. Make it public in its settings on GitHub and try again. | link refused: Private |
| `build-refused-not-yours` | Esse repositório não é seu. O projeto precisa estar na sua própria conta do GitHub (@{ $login }). | That repository is not yours. The project must be in your own GitHub account (@{ $login }). | link refused: NotYours |
| `build-refused-wrong-template` | Esse repositório não foi criado a partir de { $template }. Crie um novo no modelo com o botão “Use this template”. | That repository was not made from { $template }. Create a new one from the template with the “Use this template” button. | link refused: WrongTemplate |
| `build-refused-already-linked` | Você já tem um projeto de { $track } vinculado. Desvincule o atual antes de vincular outro. | You already have a { $track } project linked. Unlink it before linking another one. | link refused: AlreadyLinked |
| `build-refused-no-project` | A trilha { $track } ainda não tem projeto para vincular. | The { $track } track has no project to link yet. | link refused: NoProjectForTrack |
| `build-dormant` | O projeto desta trilha ainda não abriu. Enquanto isso, pratique na Oficina. | This track’s project has not opened yet. Meanwhile, practise in the Workshop. | Project tab when the track has no project yet |
| `build-dormant-only` | O projeto desta trilha ainda não abriu. | This track’s project has not opened yet. | Project tab when the track has neither a project nor exercises |
| `build-open-workshop` | Abrir a Oficina | Open the Workshop | Project tab (dormant) button |
| `build-branch` | branch { $branch } | branch { $branch } | header card |
| `build-linked-on` | vinculado em { $date } | linked on { $date } | header card |
| `build-stages-title` | Etapas | Stages | stage list heading |
| `build-stages-count` | { $done } de { $n } com insígnia | { $done } of { $n } with insignia | stage list heading counter |
| `build-stage-n` | Etapa { $n } | Stage { $n } | stage row |
| `build-stage-follows` | Segue a ilha { $island } | Follows the { $island } island | stage row |
| `build-stage-passed` | Passou | Passed | stage state |
| `build-stage-failed` | Falhou | Failed | stage state |
| `build-stage-not-checked` | Não verificada | Not checked | stage state |
| `build-stage-waiting` | Esperando a ilha | Waiting for the island | stage state |
| `build-stage-waiting-hint` | Passou; vença a ilha { $island } para ganhar a insígnia. | Passed; beat the { $island } island to earn the insignia. | stage row, waiting for the island |
| `build-next-title` | Próxima etapa | Next stage | guide card |
| `build-open-guide` | Abrir o guia ({ $path }) | Open the guide ({ $path }) | guide card link |
| `build-check-button` | Verificar meu CI | Check my CI | primary button |
| `build-checking` | Verificando… | Checking… | primary button while busy |
| `build-last-check` | Última verificação: hoje às { $time } | Last check: today at { $time } | under the check button |
| `build-xp` | XP de projeto: { $xp } · fora de rankings | Project XP: { $xp } · off rankings | under the check button |
| `build-too-soon` | Você verificou há pouco. Tente de novo às { $time }. | You checked a moment ago. Try again at { $time }. | check refused: TooSoon |
| `build-busy` | O GitHub está ocupado agora. Tente de novo às { $time }. | GitHub is busy right now. Try again at { $time }. | check refused: GitHubBusy |
| `build-relink` | Não achamos o branch { $branch }. Vincule de novo. | We could not find the { $branch } branch. Link it again. | check refused: Relink |
| `build-relink-button` | Vincular de novo | Link again | Relink banner button |
| `build-show-repo` | Mostrar o link do repositório no meu perfil | Show the repository link on my profile | visibility switch |
| `build-show-repo-off` | Desligado: só você vê o link. | Off: only you see the link. | visibility switch hint |
| `build-show-repo-on` | Ligado: quem abrir seu perfil vê o link. | On: anyone who opens your profile sees the link. | visibility switch hint |
| `build-unlink` | Desvincular | Unlink | quiet danger button and confirm button |
| `build-unlink-title` | Desvincular { $repo }? | Unlink { $repo }? | unlink confirm dialog |
| `build-unlink-body` | Isso remove o vínculo e os resultados das etapas do Lambdaria. O repositório no GitHub não é alterado. | This removes the link and the stage results from Lambdaria. The repository on GitHub is not changed. | unlink confirm dialog |
| `build-unlink-loss` | Suas insígnias e o XP de projeto desta trilha somem. | Your insignias and the project XP for this track go away. | unlink confirm dialog, warning line under the body |
| `build-cancel` | Cancelar | Cancel | unlink confirm dialog |
| `build-complete-title` | Portfólio completo | Portfolio complete | header card when all stages passed |
| `build-complete-body` | As { $n } etapas passaram. Este projeto ganhou a insígnia de portfólio. | All { $n } stages passed. This project earned the portfolio insignia. | header card when all stages passed |
| `workshop-intro` | Exercícios curtos de { $track } que rodam aqui no seu navegador. Nada vai para o servidor. | Short { $track } exercises that run here in your browser. Nothing goes to the server. | Workshop tab |
| `workshop-local-note` | As marcas de feito ficam só neste navegador. | Done marks stay in this browser only. | Workshop tab, under the list |
| `workshop-exercise-n` | Exercício { $n } | Exercise { $n } | exercise row |
| `workshop-done` | Feito | Done | exercise row and IDE header |
| `workshop-open` | Abrir | Open | exercise row button |
| `workshop-count` | { $done } de { $n } feitos | { $done } of { $n } done | Workshop tab counter |
| `workshop-download-title` | { $track }: { $size } MB, baixar uma vez? | { $track }: { $size } MB, download once? | download prompt |
| `workshop-download-body` | O navegador guarda o arquivo para as próximas vezes. Ele vem do servidor do próprio Lambdaria. | Your browser keeps the file for next time. It comes from Lambdaria’s own server. | download prompt |
| `workshop-download-mobile` | Você está no celular: isso pode gastar seus dados móveis. | You are on a phone: this may use your mobile data. | download prompt, phones only |
| `workshop-download` | Baixar | Download | download prompt button |
| `workshop-not-now` | Agora não | Not now | download prompt button |
| `workshop-empty` | Esta trilha ainda não tem exercícios na Oficina. | This track has no Workshop exercises yet. | Workshop tab with no exercises |
| `workshop-download-failed-title` | O download falhou | The download failed | download card after a failure |
| `workshop-download-failed-body` | Confira a conexão e tente de novo. | Check your connection and try again. | download card after a failure |
| `workshop-retry` | Tentar de novo | Try again | download card after a failure |
| `workshop-mark-not-kept` | Este navegador não deixou guardar a marca: ela some ao recarregar. | This browser did not let us keep the mark: it goes away on reload. | IDE terminal, under a pass just marked, when localStorage is blocked |
| `workshop-downloading` | Baixando { $track }… | Downloading { $track }… | download progress |
| `workshop-progress` | { $got } de { $size } MB | { $got } of { $size } MB | download progress |
| `workshop-ide-title` | Oficina · { $title } | Workshop · { $title } | IDE title bar |
| `workshop-exercises` | Exercícios | Exercises | IDE sidebar heading |
| `workshop-statement` | Enunciado | Task | IDE notes panel heading |
| `workshop-mark-done` | Marcar como feito | Mark as done | IDE bottom bar |
| `workshop-mark-hint` | Os testes precisam passar antes | The tests have to pass first | IDE Mark as done button, disabled (tooltip) |
| `workshop-running` | Rodando os testes… | Running the tests… | IDE terminal while busy |
| `workshop-run-idle` | Toque em Executar para rodar os testes de { $file }. | Tap Run to run the tests for { $file }. | IDE terminal before the first run |
| `workshop-run-pass` | { $passed } de { $total } testes passaram | { $passed } of { $total } tests passed | IDE terminal result |
| `workshop-run-fail` | { $failed -> [one] 1 teste falhou *[other] { $failed } testes falharam } | { $failed -> [one] 1 test failed *[other] { $failed } tests failed } | IDE terminal result |
| `workshop-run-error` | O código parou com um erro: | The code stopped with an error: | IDE terminal result |
| `workshop-run-timeout` | Parado após { $s } s: o código demorou demais (laço infinito?) | Stopped after { $s } s: the code took too long (endless loop?) | IDE terminal result |
| `workshop-marked-toast` | Exercício marcado como feito neste navegador. | Exercise marked as done in this browser. | IDE status line after Mark as done |
| `oncall-intro` | Incidentes de treino no seu próprio projeto. Cada um vira uma issue no seu repositório; você conserta e fecha com um commit. | Practice incidents in your own project. Each one becomes an issue in your repository; you fix it and close it with a commit. | On call tab |
| `oncall-give-me` | Me dá um incidente | Give me an incident | On call tab, primary button |
| `oncall-how-title` | Como funciona | How it works | On call tab, help box |
| `oncall-how-1` | O Lambdaria abre o GitHub com a issue já preenchida e a etiqueta { $label }. | Lambdaria opens GitHub with the issue filled in and the { $label } label. | On call tab, help box |
| `oncall-how-2` | Você confere e cria a issue com o seu próprio clique. | You review it and create the issue with your own click. | On call tab, help box |
| `oncall-how-3` | Conserte e feche com um commit que diga “Fixes #n”. Com o CI verde, o incidente fecha. | Fix it and close it with a commit that says “Fixes #n”. With CI green, the incident closes. | On call tab, help box |
| `oncall-needs` | Pede a etapa { $n } | Needs stage { $n } | incident row |
| `oncall-state-closed` | Resolvido | Resolved | incident state |
| `oncall-state-open` | Esperando você · CI vermelho | Waiting for you · CI red | incident state |
| `oncall-state-offered` | Oferecido | Offered | incident state |
| `oncall-state-locked` | Trancado até a etapa { $n } | Locked until stage { $n } | incident state |
| `oncall-open-issue` | Abrir a issue no GitHub | Open the issue on GitHub | offered incident button |
| `oncall-view-issue` | Ver a issue #{ $n } | View issue #{ $n } | open incident link |
| `oncall-no-project` | Vincule seu projeto na aba Projeto para receber incidentes. | Link your project in the Project tab to get incidents. | On call tab, no linked project |
| `oncall-go-project` | Abrir a aba Projeto | Open the Project tab | On call tab, no linked project (button) |
| `oncall-empty` | Passe a etapa { $n } para receber incidentes. | Pass stage { $n } to get incidents. | On call tab, nothing unlocked |
| `oncall-none-left` | Nenhum incidente novo agora. Passe a próxima etapa para liberar outros. | No new incident right now. Pass the next stage to unlock more. | On call tab, after Give me with nothing left |
| `insignia-stage` | Insígnia da etapa { $n }: { $title } | Stage { $n } insignia: { $title } | insignia accessible name |
| `insignia-portfolio` | Insígnia de portfólio de { $track } | { $track } portfolio insignia | insignia accessible name |
| `insignia-incident` | Insígnia de incidente: { $title } | Incident insignia: { $title } | insignia accessible name |
| `insignia-unearned` | { $name } (ainda não ganha) | { $name } (not earned yet) | insignia accessible name, unearned |
| `profile-build-title` | Modo construção | Build mode | account menu section and player card |
| `profile-build-xp` | XP de projeto: { $xp } (separado do XP de lições) | Project XP: { $xp } (separate from lesson XP) | account menu section |
| `profile-build-xp-short` | XP de projeto: { $xp } | Project XP: { $xp } | player card |
| `profile-build-insignias` | { $n -> [one] 1 insígnia *[other] { $n } insígnias } | { $n -> [one] 1 insignia *[other] { $n } insignias } | account menu section and player card |
| `profile-build-repo-hidden` | O link do repositório está escondido. | The repository link is hidden. | account menu section, link off |

## Reused keys, unchanged (28; already on origin/main)

| key | PT | EN |
|---|---|---|
| `app-title` | Lambdaria | Lambdaria |
| `status-connected` | Conectado (protocolo { $protocol }) | Connected (protocol { $protocol }) |
| `minimap-plaza` | Praça Lambda | Lambda Plaza |
| `minimap-hide` | Esconder mapa | Hide map |
| `gesture-wave` | Acenar | Wave |
| `gesture-dance` | Dançar | Dance |
| `gesture-group` | Gestos | Gestures |
| `chat-button` | Chat | Chat |
| `chat-open` | Abrir chat | Open chat |
| `account-open` | Abrir sua conta | Open your account |
| `dialog-close` | Fechar | Close |
| `hud-lessons` | Lições | Lessons |
| `hud-backpack` | Mochila | Backpack |
| `ide-files` | Arquivos | Files |
| `ide-terminal` | Terminal | Terminal |
| `ide-run` | Executar | Run |
| `account-via-github` | via GitHub · @{ $login } | via GitHub · @{ $login } |
| `account-hidden-title` | Bloqueios e silêncios | Blocked and muted |
| `account-hidden-empty` | Você não bloqueou nem silenciou ninguém. | You have not blocked or muted anyone. |
| `account-export` | Baixar meus dados | Download my data |
| `account-sign-out` | Sair | Sign out |
| `account-delete` | Excluir minha conta | Delete my account |
| `first-privacy-link` | Política de privacidade | Privacy policy |
| `link-terms` | Termos de uso | Terms of use |
| `card-where` | Na { $place } | At { $place } |
| `action-mute` | Silenciar { $name } | Mute { $name } |
| `action-block` | Bloquear { $name } | Block { $name } |
| `action-report-player` | Denunciar { $name } | Report { $name } |
