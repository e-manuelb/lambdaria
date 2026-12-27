app-title = Lambdaria
status-connecting = Conectando…
status-disconnected = Sem conexão. Tentando de novo…
status-must-reload = O jogo foi atualizado. Recarregue a página.
# Beside the place's name: how many players are there, you included.
hud-here = { $n } por aqui
hud-alone = só você por aqui
replaced-notice = Você entrou em outra janela ou dispositivo. Esta foi desconectada.
replaced-play-here = Jogar aqui

# Rooms. The server sends the key and the number $n.
room-plaza = Praça { $n }
room-study = Sala de estudo { $n }

# The minimap in the corner: its title in each room, and the label of its
# button (what a tap does).
minimap-plaza = Praça Lambda
minimap-study-room = Academia Rust
minimap-show = Mostrar mapa
minimap-hide = Esconder mapa
minimap-expand = ampliar
minimap-expand-name = ampliar o mapa

# The whole map, opened from the minimap: its title with the place's name
# (or without, until it is known), what it shows for screen readers, and
# its legend.
place-map-title = Mapa: { $place }
place-map-unnamed = Mapa
place-map-about = O lugar inteiro, visto de cima. Os sinais estão explicados abaixo.
map-you = Você
map-others = Outras pessoas
map-doors = Entradas
map-lesson = Lição ou revisão
map-lesson-done = Lição concluída
map-boss = Chefe
map-fight = Pise para lutar
map-boat = Barco

# The gesture buttons at the bottom right: the group's label (for screen
# readers) and each button's label.
gesture-group = Gestos
gesture-wave = Acenar
gesture-dance = Dançar

# Going through a door: the notice while the server takes long, and the
# notice when the door does not open.
door-entering = Entrando…
door-rejected = A porta não abriu
# The boss arena (M4 Task 14): the door plate and the sign by the dais.
arena-door-open = Entrar na arena
arena-mark-hint = Pise na marca para enfrentar o chefe
arena-mark-again = Pise na marca para lutar de novo
arena-boss-step = Chefe { $n } de { $total }
arena-all-beaten =
    { $total ->
        [one] Chefe vencido
       *[other] Os { $total } chefes vencidos
    }

# The language tracks (spec 7.2), by `Track::key` in crates/shared. The
# first-login screen lists them; the names are the same in both languages.
track-java = Java
track-kotlin = Kotlin
track-python = Python
track-js-ts = JavaScript · TypeScript
track-go = Go
track-rust = Rust
track-c-cpp = C · C++
track-csharp = C#
track-php = PHP
track-ruby = Ruby

# The entry screen (M2 Task 14): the 16+ box, the two ways in and the
# language choice. Language names are written in their own language.
entry-tagline = Aprenda programação num mundo de ilhas, junto com outras pessoas.
entry-age = Tenho 16 anos ou mais
entry-github = Entrar com GitHub
entry-guest = Jogar como convidado
entry-guest-note = Convidado não usa chat nem duelos. O progresso fica neste navegador e passa para a conta quando você entrar.
entry-language = Idioma
lang-pt = Português
lang-en = English
link-privacy = Privacidade
link-terms = Termos de uso

# Why a sign-in did not go through (`?login=` from the server), and the
# notice when the session ended.
login-error-cancelled = Você cancelou a entrada pelo GitHub. Tente de novo ou jogue como convidado.
login-error-allowlist = Durante os testes, só contas convidadas podem entrar. Você pode jogar como convidado.
login-error-banned = Esta conta do GitHub está banida por tempo limitado. Você pode jogar como convidado.
login-error-unavailable = A entrada com GitHub está indisponível agora. Você pode jogar como convidado.
login-error-generic = Algo deu errado ao entrar. Tente de novo.
signed-out-expired = Sua sessão terminou. Entre de novo para continuar.

# The first-login card: name, language, track and the terms.
first-title = Olá, { $login }!
first-lead = Falta pouco para entrar na praça.
first-name = Nome no jogo
first-name-hint = Os outros jogadores veem este nome. Até { $max } caracteres.
first-language-suggested = (sugerido pelo navegador)
first-track = Trilha
first-track-hint = (dá para trocar depois)
first-terms-before = Li e aceito os
first-terms-and = e a
first-privacy-link = Política de privacidade
first-age-done = Você confirmou que tem 16 anos ou mais.
first-start = Começar

# Why a name is refused, by `NameError::reason` in crates/shared: shown
# live under the name field, and when the server refuses the name.
name-error-too-short = O nome precisa de pelo menos { $min } caracteres.
name-error-too-long = O nome pode ter até { $max } caracteres.
name-error-control-char = O nome não pode ter tabulação nem quebra de linha.
name-error-double-space = O nome não pode ter dois espaços seguidos.
name-error-invalid-char = Use só letras, números, espaços e _ - .
name-error-filtered = Esse nome não é permitido. Escolha outro.

# Why the server did not save the first-login profile. The server's own
# texts never reach the screen.
profile-error-terms = Os termos mudaram. Recarregue a página e aceite de novo.
profile-error-age = Falta confirmar que você tem 16 anos ou mais. Entre de novo pela tela inicial.
profile-error-lang = Escolha um dos idiomas.
profile-error-track = Escolha uma das trilhas.
profile-error-network = Sem conexão com o servidor. Tente de novo.
profile-error-generic = Algo deu errado ao salvar. Tente de novo.

# The chat panel (M2 Task 15): the plaza's and the study room's chat, the
# collapsed button and what the field shows. `chat-room-language` is the
# title of the language badge (PT or EN, `chat-lang-*`).
chat-title = Conversa da praça
chat-title-room = Conversa da { $room }
chat-room-language = Esta praça conversa em português
chat-lang-pt = PT
chat-lang-en = EN
chat-collapse = Recolher conversa
chat-button = Conversa
chat-open = Abrir conversa
chat-open-unread = Abrir conversa, { $count ->
    [one] { $count } nova
   *[other] { $count } novas
}
chat-input = Mensagem para a praça
chat-input-room = Mensagem para a sala
chat-placeholder = Escreva uma mensagem
chat-placeholder-desktop = Enter para conversar
chat-placeholder-desktop-focused = Esc para voltar a andar
chat-send = Enviar
chat-joined = { $name } chegou na praça
chat-joined-room = { $name } chegou na sala
chat-guest-locked = Entre com GitHub para conversar. Como convidado, você só lê.
chat-guest-sign-in = Entrar
chat-slow-down = Devagar! Espere { $seconds } s para mandar outra.
chat-invalid = A mensagem precisa ter de 1 a { $max } caracteres.
chat-not-sent = Sua mensagem não foi enviada. Tente de novo.
# A new account's wait (M4.6 Task 6). `$time` is the player's own clock,
# 24-hour. `-date` is for a day that is neither today nor tomorrow (a wrong
# clock), with `$date` as in `legal-date`.
chat-new-account-study = Estudar
chat-new-account-today = Você poderá escrever aqui hoje { at-time }.
chat-new-account-tomorrow = Você poderá escrever aqui amanhã { at-time }.
chat-new-account-date = Você poderá escrever aqui em { $date } { at-time }.
chat-new-account-lesson = Você poderá escrever aqui depois do 1º capítulo.
chat-new-account-both = { $day ->
    [today] Você poderá escrever aqui hoje { at-time }, depois do 1º capítulo.
    [tomorrow] Você poderá escrever aqui amanhã { at-time }, depois do 1º capítulo.
   *[date] Você poderá escrever aqui em { $date } { at-time }, depois do 1º capítulo.
}
# Every text with an hour uses this one: "à 1:05", but "às" for every other
# hour. `[1]` is the number itself; the plural `[one]` would take 0:30 too.
at-time = { $hour ->
    [1] à { $time }
   *[other] às { $time }
}

# Mute, block and report (M2 Task 17): the player card, the menu of a chat
# line, the report dialog and the notices. The texts never say the other
# player's gender. `toast-report-failed` is new (board row 199).
card-where = Na { $place }
card-blocked-note = Você bloqueou { $name }. Você não vê as mensagens nem os balões dessa pessoa.
guest-card-note = Para bloquear ou denunciar, entre com GitHub.
chat-message-actions = Ações da mensagem de { $name }
action-mute = Silenciar { $name }
action-mute-visit = Silenciar { $name } nesta visita
action-unmute = Tirar o silêncio de { $name }
action-block = Bloquear { $name }
action-unblock = Desbloquear { $name }
action-report-player = Denunciar { $name }
action-report-message = Denunciar mensagem
report-title-message = Denunciar mensagem
report-title-player = Denunciar { $name }
report-details = Quer contar mais? (opcional)
report-details-hint = O que aconteceu
report-also-mute = Silenciar { $name } também
report-context-note = Quem modera vê esta mensagem e as que vieram antes dela na conversa.
report-send = Enviar denúncia
dialog-cancel = Cancelar
dialog-close = Fechar
time-minutes-ago = há { $count } min
toast-muted = Você silenciou { $name } e não vê mais as mensagens.
toast-muted-visit = Você silenciou { $name } até sair do jogo.
toast-unmuted = Você tirou o silêncio de { $name }.
toast-blocked = Você bloqueou { $name }.
toast-unblocked = Você desbloqueou { $name }.
toast-reported = Denúncia enviada. Obrigado!
toast-report-failed = Não deu para enviar a denúncia. Tente de novo.
# The player card's title line, wave and short labels (M4.6 Task 7). A short
# label begins its `action-` text, which a screen reader says instead.
card-workshop = Projeto · { $n ->
    [one] 1 insígnia
   *[other] { $n } insígnias
}
card-wave = Acenar para { $name }
card-mute = Silenciar
card-unmute = Tirar o silêncio
card-block = Bloquear
card-unblock = Desbloquear
card-report = Denunciar

# The account button on the HUD (M2 Task 18),
# the profile and its tabs (M4.6 Task 10), and the question before
# deleting the account. The texts never say the player's gender.
account-open = Abrir sua conta
account-title = Sua conta
account-via-github = via GitHub · @{ $login }
account-export = Baixar meus dados
account-export-hint = Um arquivo com sua conta, escolhas, quem você silenciou e bloqueou e suas mensagens.
account-export-running = Preparando o arquivo…
account-export-done = Seu arquivo está pronto. Procure nos seus downloads.
account-export-offline = O arquivo não veio. Confira sua conexão e tente de novo.
account-export-signed-out = Sua sessão acabou. Entre de novo para baixar seus dados.
account-export-refused = O servidor recusou este pedido. Recarregue a página e tente de novo.
account-export-busy = O servidor está ocupado com outros arquivos. Tente de novo em um minuto.
account-export-failed = Não deu para preparar seu arquivo. Tente mais tarde.
account-hidden-loading = Carregando…
account-undo-mute = Voltar a ouvir
account-undo-mute-name = Voltar a ouvir { $name }
account-undo-block = Desbloquear
account-no-name = Conta sem nome
account-sign-out = Sair
account-delete = Excluir minha conta
profile-tab-you = Você
profile-tab-look = Aparência
profile-tab-safety = Segurança
profile-tab-data = Seus dados
profile-path = Caminho
profile-path-line = Trilha { $track } · { $a } de { $b } ilhas
profile-path-failed = Não deu para carregar seu caminho. Tente mais tarde.
profile-workshop-line = { $xp } XP de projeto · { $n ->
    [one] 1 insígnia
   *[other] { $n } insígnias
}
profile-insignias = Insígnias
profile-muted = Quem você silenciou
profile-muted-empty = Você não silenciou ninguém.
profile-blocked = Quem você bloqueou
profile-blocked-empty = Você não bloqueou ninguém.
profile-blocked-note = Você não vê as mensagens nem os balões dessas pessoas.
theme-title = Cores da interface
theme-auto = Automático
theme-light = Claro
theme-night = Noite
theme-hint = Automático acompanha o céu do jogo: noite das 19h às 6h.
theme-not-kept = Este navegador não guardou a escolha. Ela vale até você fechar a página.
delete-title = Excluir sua conta?
delete-lead = Isto apaga do Lambdaria:
delete-item-account = sua conta e o vínculo com o GitHub
delete-item-profile = seu nome no jogo, idioma e trilha
delete-item-consent = a confirmação dos 16+ e o aceite dos termos
delete-item-lists = quem você silenciou e bloqueou
delete-item-messages = suas mensagens no chat
delete-cannot-undo = Não dá para desfazer.
delete-backups = Os backups podem guardar uma cópia por até 30 dias.
delete-confirm = Entendo que isso não pode ser desfeito
account-deleting = Excluindo…
account-error-list = Não deu para carregar a lista. Tente mais tarde.
account-error-unmute = Não deu para voltar a ouvir essa pessoa. Tente de novo.
account-error-unblock = Não deu para desbloquear essa pessoa. Tente de novo.
account-error-sign-out = Não deu para sair. Tente de novo.
account-error-delete = Não deu para excluir a conta. Nada foi apagado. Tente de novo.
# The entry screen's notice after leaving the account from the profile.
signed-out-by-you = Você saiu da sua conta.
signed-out-deleted = A sua conta foi excluída e a sessão foi encerrada.

# The privacy policy and terms pages (their text is in docs/legal/).
legal-back = Voltar ao jogo
legal-updated = Última atualização: { $date }
# A date in the text, such as "4 de dezembro de 2026".
legal-date = { $day } de { $month } de { $year }
month-1 = janeiro
month-2 = fevereiro
month-3 = março
month-4 = abril
month-5 = maio
month-6 = junho
month-7 = julho
month-8 = agosto
month-9 = setembro
month-10 = outubro
month-11 = novembro
month-12 = dezembro

# The test sign-in of a local debug build (`?dev`); never in a release.
dev-login-name = Login de teste (só local)
dev-login = Entrar com login de teste

# The lessons (M3 Task 15, reference m3-lessons-ide): the HUD button, the
# catalog of tracks, islands, masters and bosses, and the master dialogue.
# Boss, island, master, NPC and chapter names come from the content.
hud-lessons = Lições
catalog-title = Trilha { $track }
catalog-tracks = Trilhas
catalog-your-track = Sua trilha
catalog-guest-note = Como convidado, você joga a primeira ilha de cada trilha. Seu progresso fica neste navegador e passa para a conta quando você entrar.
island-open = Aberta
island-locked = Bloqueada
island-cleared = feita
island-locked-by-boss = Derrote o chefe { $boss } para abrir.
island-locked-by-bosses = Derrote os { $count } chefes de { $island } para abrir.
island-guest-sign-in = Entre para jogar esta ilha.
master-with = com { $npc }
master-progress = { $done } de { $total } capítulos
master-done = vencido
master-review-due = Revisão pendente
master-extra-available = Extra disponível
master-extra-done = Extra feito
master-extra-locked = Extra no fim
boss-available = Disponível
boss-fight = Lutar
boss-beaten = Derrotado
boss-missing-masters =
    { $count ->
        [one] Falta 1 mestre
       *[other] Faltam { $count } mestres
    }
boss-missing-boss = Antes, vença o chefe { $boss }
# The catalog as islands and cards (M4.6 Task 11). `catalog-title` is not used
# for the core, which has a name of its own.
catalog-tab-core = Núcleo
catalog-count = { $a } de { $b } ilhas
catalog-now =
    { $n ->
        [one] Ilha atual: { $name }. Vença o mestre que falta para enfrentar o chefe.
       *[other] Ilha atual: { $name }. Vença os { $n } mestres que faltam para enfrentar o chefe.
    }
catalog-now-boss = Ilha atual: { $name }. Você já pode enfrentar o chefe.
catalog-now-island = Ilha atual: { $name }.
catalog-now-done = Você terminou todas as ilhas desta trilha.
catalog-islands = Ilhas
catalog-change-island = Trocar de ilha
catalog-empty = Ainda não há lições aqui.
catalog-boss = Chefe: { $name }
island-current = atual
master-continue = Continuar lição
master-open = Abrir lição
dialogue-next = Próximo
dialogue-chapters =
    { $count ->
        [one] Meu curso tem 1 capítulo.
       *[other] Meu curso tem { $count } capítulos.
    } Por onde seguimos?
dialogue-chapter-item = { $n }. { $title }
dialogue-extra-item = Extra: { $title }
dialogue-extra-locked = Abre depois do capítulo { $n }
dialogue-later = Depois
dialogue-chapter-done = Capítulo { $k } de { $n } concluído, o próximo é { $title }.
dialogue-continue = Continuar agora
dialogue-techniques = Novas técnicas na mochila
dialogue-take-extra = Fazer o extra
dialogue-open-atlas = Abrir no Atlas
dialogue-further-reading = Para ir além
dialogue-reading-by = — { $author }, { $chapter }
dialogue-reading-by-author = — { $author }
chapter-done = feito
chapter-current = atual
chapter-locked = bloqueado
# A lesson's code shown in another language than the player's track
# (spec 7.1): $shown is that language, $track the player's track.
variant-notice = Mostrado em { $shown }; a versão em { $track } está chegando.
# While the catalog or a lesson is on its way, and when it did not come.
lessons-loading = Carregando…
lessons-error = Não deu para carregar as lições. Tente de novo.
lessons-retry = Tentar de novo

# The lesson IDE (M3 Task 16, reference m3-lessons-ide): the header, the
# explorer, the editor, the notes, the terminal and the phone's drawers.
# File names, chapter titles, notes and panels come from the content.
ide-chapter-title = Capítulo { $k }/{ $n }: { $title }
ide-extra-title = Extra: { $title }
ide-summary = Resumo
ide-step = Passo { $i } de { $n }
ide-files = Arquivos
ide-notes = Notas
ide-terminal = Terminal
ide-run = Executar
ide-next = Próximo
ide-next-locked = Termine este passo para seguir
ide-tap-skip = Toque para pular
ide-file-done = feito
ide-file-current = atual
ide-file-locked = bloqueado
# The chapter's questions are the last file of every chapter.
ide-quiz-file = quiz.sh
ide-note-line = Linha { $n }
ide-note-of = Nota { $i } de { $n }
ide-note-prev = Nota anterior
ide-note-next = Próxima nota
ide-note-hint = Toque numa linha marcada para ver a nota dela.
# $file is the example's file name.
ide-terminal-idle = Toque em Executar para rodar { $file }.
ide-exit-code = processo terminou com código { $code }
# Shown where a trap, an incident or the questions go when the content
# was imported without the quiz (the server's AssessmentUnavailable).
assessment-unavailable = Avaliação indisponível no momento.
assessment-unavailable-hint = As perguntas deste capítulo voltam em breve. Você pode reler os arquivos enquanto isso.

# The judged steps (M3 Task 17, reference m3-lessons-ide): traps,
# incidents and quiz.sh. The code, questions, options, hints and the
# explanations ($text) come from the server, after each answer.
trap-find-bug = Encontre a linha com o bug
trap-find-practice = Encontre a linha com a má prática
trap-find-security = Encontre a linha com a falha de segurança
trap-wrong = Linha { $n }: ainda não.
trap-right = Achou! Linha { $n }.
# The trap's pretend check in the terminal: $file is the file name, $n
# the line picked.
trap-check = ./check { $file } --line { $n }
ide-hint = Dica: { $text }
ide-why = Por quê: { $text }
answer-wrong = Ainda não.
answer-right = Isso!
incident-question = Pergunta do incidente
quiz-question-of = Pergunta { $i } de { $n }
quiz-pick-line = Toque na linha com o problema.
quiz-pick-option = Escolha o que completa o código.
quiz-try-again = Tente de novo
quiz-answer-again = Responder de novo
quiz-next-question = Próxima pergunta
quiz-finish = Concluir capítulo
# The blank (____) of a "complete" question, read aloud.
quiz-blank = lacuna
# The block with the code a question is about, read aloud.
quiz-snippet = Código
connection-lost = Conexão perdida. Reconectando…
connection-restart = Reconectado. O capítulo recomeça do início, porque nada é salvo antes de concluí-lo.
# Why the server refused a study message; nothing changed.
study-locked = Este capítulo está bloqueado para você.
study-out-of-order = Ainda não: termine antes os passos anteriores.
study-not-asked = Isso já foi respondido ou não está aberto agora.
study-no-session = O capítulo não está em andamento. Feche e abra de novo.
study-slow-down = Calma! Espere um pouco e tente de novo.
study-server-error = Algo deu errado no servidor. Tente de novo.

# M3 Task 18: the backpack, spaced reviews, the progress notices and a
# guest's receipts (approved reference m3-backpack-review). The new-account
# chat wait is `chat-new-account-*` above.
hud-backpack = Mochila
hud-backpack-reviews = Mochila, { $count ->
    [one] 1 revisão pendente
   *[other] { $count } revisões pendentes
}
backpack-title = Mochila
backpack-count = { $count ->
    [0] 0 técnicas
    [one] 1 técnica
   *[other] { $count } técnicas
}
backpack-tab-techniques = Técnicas
backpack-tab-reviews = { $count ->
    [0] Revisões
   *[other] Revisões ({ $count })
}
backpack-island-eyebrow = Ilha { $n } · { $track }
backpack-master = Mestre: { $master }
backpack-empty = Nenhuma técnica ainda. Conclua um mestre para encher a mochila.
backpack-open-lessons = Abrir lições
backpack-guest-note = Seu progresso fica neste navegador; entre para mantê-lo.
reviews-intro = Cada revisão tem 3 perguntas dos capítulos do mestre. Acertando tudo, a próxima demora mais para chegar.
review-start = Revisar
review-start-label = Revisar { $master }
review-due-today = Para hoje
review-late = { $days ->
    [one] 1 dia de atraso
   *[other] { $days } dias de atraso
}
reviews-empty-now = Nenhuma revisão pendente agora.
reviews-guest = Revisões são para contas. Entre para recebê-las.
dialogue-review = Hora de revisar o que vimos. { $count ->
    [one] 1 pergunta.
   *[other] { $count } perguntas.
}
dialogue-review-now = Revisar agora
review-title = Revisão: { $master }
review-kind = Revisão espaçada
review-finish = Concluir revisão
review-passed = Você lembrou de tudo; próxima revisão em { $days ->
    [one] 1 dia
   *[other] { $days } dias
}.
review-failed = Algumas coisas escaparam; escolha um capítulo para revisar.
review-slipped = Errou aqui
review-due-tomorrow = A revisão volta amanhã.
review-ladder = Escada de revisões
review-ladder-step = { $days ->
    [one] 1 dia
   *[other] { $days } dias
}
toast-chapter-done = Capítulo { $k } de { $n } concluído: { $title }
toast-master-done = Mestre concluído: { $master }
toast-techniques = Na mochila: { $list }
toast-more = +{ $count } mais
toast-open-backpack = Abrir mochila
toast-extra = Um capítulo extra está aberto: { $title }
toast-extra-take = Fazer agora
toast-island-open = A ilha { $n } está aberta: { $island }
toast-boss-beaten = Você derrotou o chefe { $boss }!
toast-guest = Você está como convidado: seu progresso fica neste navegador. Entre para mantê-lo.
toast-progress-moved = O progresso deste navegador passou para a sua conta.

# The boss battle (src/ui/battle.rs).
battle-phase = { $phase ->
    [1] Fase 1 · Ataques
    *[2] Fase 2 · Perguntas
  }
battle-island-chip = Ilha { $n } · { $island }
battle-boss-life = Vida do chefe
battle-life = { $left }/{ $total }
battle-life-aria = Vida do chefe: { $left } de { $total }
battle-you = Você
battle-hp = { $hp }/100
battle-hp-aria = Sua vida: { $hp } de 100
battle-coffee = { $count ->
    [0] Nenhum café
    [one] 1 café
    *[other] { $count } cafés
  }
battle-coffee-drink = Café
battle-coffee-heal = +50
battle-coffee-drink-aria = Tomar café: +50 de vida, sem gastar o turno
battle-coffee-full = Vida cheia
battle-coffee-none = Sem café
battle-canvas-aria = { $boss }, chefe da ilha { $island }
battle-boss-uses = { $boss } usa { $attack }!
battle-boss-asks = { $boss } faz uma pergunta.
battle-attack-of = Ataque { $i } de { $n }
battle-boss-hit = { $boss } perdeu 1 de vida.
battle-wrong-cost = −25
battle-come-back = Este vai voltar.
battle-coffee-drunk = Café tomado: +{ $heal } de vida.
battle-coffee-kept-turn = Não gastou o turno.
battle-continue = Continuar
battle-answer-to-go-on = Responda para seguir
battle-start = Começar
battle-rules-title = Como funciona
battle-rule-items = Fase 1: ataques; escolha a técnica que resolve cada um. Fase 2: perguntas. { $total ->
    [one] 1 item
    *[other] { $total } itens
  } ao todo.
battle-rule-hp = Você tem 100 de vida. Cada erro custa 25, e o item volta para o fim da fila.
battle-rule-coffee = Dois cafés: cada um dá +50 de vida e não gasta o turno.
battle-phase2-intro = Os ataques acabaram. Agora { $count ->
    [one] vem 1 pergunta
    *[other] vêm { $count } perguntas
  }.
battle-which-technique = Qual técnica resolve?
battle-technique-aria = Técnica { $n }: { $name }
battle-pick-code = Escolha o trecho certo.
battle-marked-right = Resposta certa
battle-marked-wrong = Sua escolha
card-stack = Exceção
card-log = Log
card-ticket = Chamado
battle-victory-title = Vitória!
battle-defeat-title = Derrota
battle-victory-text = Você derrotou { $boss }.
battle-defeat-text = Sua vida acabou desta vez. Suas técnicas continuam na mochila.
battle-errors = { $count ->
    [0] Nenhum erro
    [one] 1 erro
    *[other] { $count } erros
  }
battle-coffees-used = { $count ->
    [0] Nenhum café tomado
    [one] 1 café tomado
    *[other] { $count } cafés tomados
  }
battle-island-open = Ilha aberta: { $island }
battle-island-sign-in = Entre com sua conta para abrir { $island }
battle-guest-kept = Esta vitória fica guardada neste navegador. Entre para levá-la para a sua conta.
battle-fight-again = Lutar de novo
battle-back = Voltar
battle-locked = Bloqueado
battle-locked-missing = { $count ->
    [one] Falta 1 mestre para enfrentar este chefe:
    *[other] Faltam { $count } mestres para enfrentar este chefe:
  }
battle-lost = A conexão caiu e a luta parou. Tente de novo.
battle-caused-by = Causado por:
battle-key-enter = Enter

# M4 Task 10: the dock in the plaza and its destination panel (approved
# reference m4-world-islands, keys.md). Island and track names come from the
# content.
place-island = Ilha { $island }
place-track = Trilha { $track }
place-arena = Arena · { $place }
wm-visited = Visitada
wm-planned = Em breve
dock-hint-tap = Toque no barco para viajar
dock-hint-click = Clique no barco para viajar
npc-ferryman = Barqueiro
dock-title = Porto · { $place }
dock-tabs = Destinos
dock-tab-other = Outras trilhas
dock-switch-title = Trocar de trilha
dock-switch-note = Zarpar para o arquipélago de uma linguagem faz dela a sua trilha (a linguagem dos exemplos do núcleo). O progresso de cada trilha fica guardado.
dock-quick-return = Volta rápida
dock-here = Você está aqui
dock-locked-boss = Derrote o chefe de { $island }
dock-guest-locked = Entre com GitHub
dock-planned =
    { $count ->
        [one] Mais 1 ilha em breve
       *[other] Mais { $count } ilhas em breve
    }
dock-planned-sub = O currículo de uma trilha tem 8 ilhas.
dock-dest = Destino
dock-trip = Travessia de uns { $s } s
dock-sail = Zarpar
dock-sail-locked = Escolha uma ilha aberta
dock-track-islands = { $count } ilhas · a primeira está aberta
dock-track-go = Ver arquipélago
dock-island-aria = { $place }: { $state }
# Why the server refused a sail (the locked and guest reasons reuse
# dock-locked-boss and dock-guest-locked above).
dock-refused-locked = Esta ilha ainda está bloqueada.
dock-refused-no-map = Esta ilha ainda não está pronta para visitas.
dock-refused-unknown = Essa ilha não existe.
dock-refused-not-at-dock = Fique ao lado do barco para zarpar.
dock-refused-slow-down = Calma! Espere um pouco e tente de novo.

# M4 Task 11: the world map in the dock panel (same reference). The map's
# outlines come from OpenStreetMap, so its credit shows wherever the map does.
wm-title = Mapa-múndi
wm-aria = Mapa-múndi: o núcleo comum no centro e um arquipélago por trilha
wm-here = Você está aqui
wm-further = Mais adiante
wm-route = Rota de barco
wm-link = Caminho entre ilhas, em ordem
wm-pan-left = Ver mais à esquerda
wm-pan-right = Ver mais à direita
wm-legend = Legenda
wm-osm-credit = © Contribuidores do OpenStreetMap
dock-open-map = Ver o mapa inteiro

# M4 Task 12: the boat crossing (reference `m4-world-islands`).
crossing-to = Rumo à { $place }
crossing-route-aria = Travessia: { $pct } %

# M4.5 Task 10: build mode's project screen (reference `m4-5-build-mode`,
# keys.md). The Workshop tab shows only its opening line until its own
# task.
hud-build = Projeto
build-title = Modo construção
build-tab-project = Projeto
build-tab-workshop = Oficina
build-tab-oncall = Plantão
build-track = Trilha { $track }
build-external = { $label } (abre o GitHub numa nova aba)
build-intro = Seu projeto é um repositório seu no GitHub, criado a partir do modelo da trilha. Os testes rodam no seu GitHub Actions; o Lambdaria só lê o resultado e nunca roda o seu código.
build-step-create = Crie seu projeto
build-step-create-hint = Abre o GitHub no modelo { $template }. Dê um nome e deixe o repositório público.
build-create-button = Criar meu projeto no GitHub
build-step-link = Cole o endereço e vincule
build-link-label = Endereço do repositório
build-link-placeholder = https://github.com/voce/seu-repo
build-link-button = Vincular
build-linking = Vinculando…
build-refused-bad-url = Isso não parece um endereço de repositório. Use o formato https://github.com/voce/seu-repo.
build-refused-not-found = Não achamos esse repositório. Confira o endereço e se ele já foi criado.
build-refused-private = Esse repositório é privado. Deixe-o público nas configurações dele no GitHub e tente de novo.
build-refused-not-yours = Esse repositório não é seu. O projeto precisa estar na sua própria conta do GitHub (@{ $login }).
build-refused-wrong-template = Esse repositório não foi criado a partir de { $template }. Crie um novo no modelo com o botão “Use this template”.
build-refused-already-linked = Você já tem um projeto de { $track } vinculado. Desvincule o atual antes de vincular outro.
build-refused-no-project = A trilha { $track } ainda não tem projeto para vincular.
build-dormant = O projeto desta trilha ainda não abriu. Enquanto isso, pratique na Oficina.
build-dormant-only = O projeto desta trilha ainda não abriu.
build-open-workshop = Abrir a Oficina
build-branch = branch { $branch }
build-linked-on = vinculado em { $date }
build-stages-title = Etapas
build-stages-count = { $done } de { $n } com insígnia
build-stage-n = Etapa { $n }
build-stage-passed = Passou
build-stage-failed = Falhou
build-stage-not-checked = Não verificada
build-stage-waiting = Esperando a ilha
build-next-title = Próxima etapa
build-open-guide = Abrir o guia ({ $path })
build-check-button = Verificar meu CI
build-checking = Verificando…
build-last-check = Última verificação: hoje { at-time }
build-xp = XP de projeto: { $xp } · fora de rankings
build-too-soon = Você verificou há pouco. Tente de novo { at-time }.
build-busy = O GitHub está ocupado agora. Tente de novo { at-time }.
build-relink = Não achamos o branch { $branch }. Vincule de novo.
build-relink-button = Vincular de novo
build-show-repo = Mostrar o link do repositório no meu perfil
build-show-repo-off = Desligado: só você vê o link.
build-show-repo-on = Ligado: quem abrir seu perfil vê o link.
build-unlink = Desvincular
build-unlink-title = Desvincular { $repo }?
build-unlink-body = Isso remove o vínculo e os resultados das etapas do Lambdaria. O repositório no GitHub não é alterado.
build-unlink-loss = Suas insígnias e o XP de projeto desta trilha somem.
build-cancel = Cancelar
build-complete-title = Portfólio completo
build-complete-body = As { $n } etapas passaram. Este projeto ganhou a insígnia de portfólio.
workshop-intro = Exercícios curtos de { $track } que rodam aqui no seu navegador. Nada vai para o servidor.
workshop-local-note = As marcas de feito ficam só neste navegador.
workshop-exercises = Exercícios
workshop-count = { $done } de { $n } feitos
workshop-exercise-n = Exercício { $n }
workshop-done = Feito
workshop-open = Abrir
workshop-empty = Esta trilha ainda não tem exercícios na Oficina.
workshop-download-title = { $track }: { $size } MB, baixar uma vez?
workshop-download-body = O navegador guarda o arquivo para as próximas vezes. Ele vem do servidor do próprio Lambdaria.
workshop-download-mobile = Você está no celular: isso pode gastar seus dados móveis.
workshop-download = Baixar
workshop-not-now = Agora não
workshop-downloading = Baixando { $track }…
workshop-progress = { $got } de { $size } MB
workshop-download-failed-title = O download falhou
workshop-download-failed-body = Confira a conexão e tente de novo.
workshop-retry = Tentar de novo
workshop-ide-title = Oficina · { $title }
workshop-statement = Enunciado
workshop-editor-keys = Tab indenta o código. Para sair do campo pelo teclado, aperte Esc e depois Tab.
workshop-mark-done = Marcar como feito
workshop-mark-hint = Os testes precisam passar antes
workshop-running = Rodando os testes…
workshop-run-idle = Toque em Executar para rodar os testes de { $file }.
workshop-run-pass = { $passed } de { $total } testes passaram
workshop-run-fail = { $failed ->
    [one] 1 teste falhou
   *[other] { $failed } testes falharam
}
workshop-run-error = O código parou com um erro:
workshop-run-timeout = Parado após { $s } s: o código demorou demais (laço infinito?)
workshop-marked-toast = Exercício marcado como feito neste navegador.
workshop-mark-not-kept = Este navegador não deixou guardar a marca: ela some ao recarregar.
oncall-intro = Incidentes de treino no seu próprio projeto. Cada um vira uma issue no seu repositório; você conserta e fecha com um commit.
oncall-no-project = Vincule seu projeto na aba Projeto para receber incidentes.
oncall-go-project = Abrir a aba Projeto
# The incident list (M4.5 Task 20).
oncall-give-me = Me dá um incidente
oncall-how-title = Como funciona
oncall-how-1 = O Lambdaria abre o GitHub com a issue já preenchida e a etiqueta { $label }.
oncall-how-2 = Você confere e cria a issue com o seu próprio clique.
oncall-how-3 = Conserte e feche com um commit que diga “Fixes #n”. Com o CI verde, o incidente fecha.
oncall-needs = Pede a etapa { $n }
oncall-state-closed = Resolvido
oncall-state-open = Esperando você · CI vermelho
oncall-state-offered = Oferecido
oncall-state-locked = Trancado até a etapa { $n }
oncall-open-issue = Abrir a issue no GitHub
oncall-view-issue = Ver a issue #{ $n }
oncall-empty = Passe a etapa { $n } para receber incidentes.
oncall-none-left = Nenhum incidente novo agora. Passe a próxima etapa para liberar outros.
oncall-no-catalog = Os incidentes desta trilha ainda estão sendo preparados.
oncall-stale = A lista estava desatualizada. Tente de novo.
# Build mode on the profile (M4.5 Task 11): the insignias and the project
# XP on the own profile and on a player card.
insignia-stage = Insígnia da etapa { $n }: { $title }
insignia-portfolio = Insígnia de portfólio de { $track }
insignia-incident = Insígnia de incidente: { $title }
insignia-incident-untitled = Insígnia de incidente
insignia-unearned = { $name } (ainda não ganha)
profile-build-xp-short = XP de projeto: { $xp }
profile-build-repo-hidden = O link do repositório está escondido.

# Moderation (M9, reference m9-moderation). Task 9: the report dialog, what a
# report is about (one text per `ReportCategory`) and its notes.
mod-cat-title = Qual é o problema?
mod-cat-harassment = Ofensa ou perseguição
mod-cat-hate = Ódio ou discriminação
mod-cat-sexual = Conteúdo sexual
mod-cat-child-safety = Segurança de criança ou adolescente
mod-cat-personal-info = Dados pessoais expostos
mod-cat-spam = Spam ou propaganda
mod-cat-name = Nome ofensivo
mod-cat-other = Outro motivo
mod-child-emergency = Se alguém está em perigo agora, ligue para a emergência da sua cidade.
mod-note-player = Quem modera vê as últimas mensagens da sala.
mod-report-needs-category = Escolha o problema para enviar.

# The moderation panel (M9 Task 11).
mod-open = Moderação
mod-title = Moderação
# The queue of open reports.
mod-refresh = Atualizar
mod-queue-intro = Segurança de crianças primeiro, depois as mais antigas.
mod-queue-empty = Nenhuma denúncia na fila.
mod-queue-failed = Não deu para carregar a fila.
mod-queue-stale = Não deu para atualizar. A fila pode estar desatualizada.
mod-queue-more = Ver mais 30
mod-urgent = urgente
mod-open-report = Abrir
# One report.
mod-report-title = Denúncia { $n }
mod-back = Voltar à fila
mod-category = Problema
mod-cat-none = não informado
mod-when = Quando
mod-date-time = { sanction-date } · { $time }
mod-room = Sala
mod-room-other = outro lugar
# An island whose name is not known yet.
mod-room-island = Ilha
mod-details = Detalhes
mod-no-details = Quem denunciou não escreveu nada.
mod-context = Conversa guardada
mod-no-context = Nenhuma mensagem guardada.
mod-unknown-author = sem nome ou conta excluída
mod-line-reported = denunciada
mod-reported = Quem foi denunciado
mod-deleted-account = conta excluída
# `0` is an account made today: "0 days ago" reads badly.
mod-account-age = { $days ->
    [0] Conta criada hoje
    [one] Conta criada há { $days } dia
   *[other] Conta criada há { $days } dias
}
mod-past = Punições anteriores
mod-past-none = Nenhuma punição anterior.
mod-past-lifted = retirada em { sanction-date }
mod-reporter = Quem denunciou
# How often a moderator found nothing wrong in what this player reported.
mod-reporter-dismissed = { $count ->
    [0] Nenhuma denúncia dessa pessoa arquivada em { $days } dias
    [one] { $count } denúncia dessa pessoa arquivada em { $days } dias
   *[other] { $count } denúncias dessa pessoa arquivadas em { $days } dias
}
mod-decide = Decidir
mod-held = guardada
mod-report-closed = Esta denúncia já foi decidida.
# The decision.
mod-decision-title = Decisão da denúncia { $n }
mod-action = O que fazer
mod-action-dismiss = Arquivar
mod-action-mute = Pausar a conversa
mod-action-ban = Banir
mod-length = Por quanto tempo
mod-length-1h = 1 hora
mod-length-24h = 24 horas
mod-length-1d = 1 dia
mod-length-7d = 7 dias
mod-length-30d = 30 dias
mod-length-1y = 1 ano
mod-rule = Regra quebrada
mod-message = Mensagem para a pessoa
mod-message-warning = A pessoa vai ler. Não diga quem denunciou.
mod-needs-action = Escolha o que fazer.
mod-needs-length = Escolha por quanto tempo.
mod-needs-rule = Escolha a regra quebrada.
mod-needs-message = Escreva a mensagem para a pessoa.
mod-message-too-long = A mensagem passou do limite.
mod-review = Revisar decisão
mod-confirm-title = Confirmar decisão
mod-confirm-ban = Banir { $name } por { $length }.
mod-confirm-mute = Pausar a conversa de { $name } por { $length }.
mod-confirm-dismiss = Arquivar a denúncia sobre { $name }.
mod-confirm-dismiss-gone = Arquivar a denúncia sobre uma conta excluída.
mod-confirm = Confirmar
# Read aloud while the button shows the blocks.
mod-sending = Enviando a decisão…
# What the server answered to a decision.
mod-decided = Decisão registrada.
mod-already-decided = Outra pessoa já decidiu esta denúncia. A fila foi atualizada.
# An earlier try got no answer, so the decision may be this player's own.
mod-already-decided-maybe-you = Esta denúncia já está decidida. Talvez a sua primeira tentativa tenha funcionado.
mod-send-failed = Sem conexão. O que você escreveu continua aqui.
mod-send-unsure = O servidor falhou, e a decisão pode ter sido registrada. Envie de novo para saber.
mod-account-gone = A conta foi excluída. Só dá para arquivar.
# Why the server refused a request of the panel (`ModError`).
mod-error-offline = Sem conexão com o servidor.
mod-error-signed-out = Sua sessão terminou. Recarregue a página para entrar de novo.
# The same, over what was written: it is only in the memory of the page.
mod-error-signed-out-draft = Sua sessão terminou. Copie o que escreveu antes de recarregar a página.
mod-error-no-role = Você não faz mais parte da moderação.
mod-error-banned = Sua conta está banida, então você não pode moderar.
mod-error-owner-only = Só quem administra o jogo pode fazer isso.
mod-error-length = Você não pode dar uma punição desse tamanho. Escolha outra duração.
mod-error-own-account = Esta denúncia é sobre você. Só dá para arquivar.
mod-error-target-owner = Esta denúncia é sobre quem administra o jogo. Só dá para arquivar.
mod-error-target-moderator = Esta denúncia é sobre alguém da moderação. Só quem administra o jogo pode decidir.
mod-error-not-found = Esta denúncia não existe mais, ou não é para a sua conta.
mod-error-longer-active = Esta pessoa já tem uma punição que termina depois. Arquive, ou escolha uma mais longa, se o seu papel tiver.
mod-error-busy = O servidor está ocupado. Tente daqui a pouco.
mod-error-refused = O servidor não aceitou o pedido. Recarregue a página.
mod-error-broken = O servidor falhou.

# The history and the team (M9 Task 12).
# The tabs.
mod-tab-queue = Fila
mod-tab-history = Histórico
mod-tab-team = Moderadores
mod-tab-appeals = Recursos
# The history: a line is who did it, then one of the `mod-kind-` texts.
mod-history-intro = Você vê tudo o que a moderação fez.
mod-history-own = Você vê o que você fez.
mod-history-empty = Nada no histórico ainda.
mod-history-failed = Não deu para carregar o histórico.
mod-history-stale = Não deu para atualizar. O histórico pode estar desatualizado.
mod-you = Você
mod-kind-viewed = abriu uma denúncia sobre { $name }
mod-kind-dismissed = arquivou uma denúncia sobre { $name }
mod-kind-name-reset = trocou o nome de { $name }
mod-kind-muted = pausou a conversa de { $name }
mod-kind-banned = baniu { $name }
# A sanction the server says nothing else about.
mod-kind-sanctioned = puniu { $name }
mod-kind-lifted = retirou a punição de { $name }
mod-kind-added = adicionou { $name } à moderação
mod-kind-removed = tirou { $name } da moderação
mod-kind-appeal-kept = manteve a decisão no recurso de { $name }
mod-kind-appeal-lifted = retirou a punição no recurso de { $name }
# An appeal whose end the entry does not tell.
mod-kind-appeal = decidiu o recurso de { $name }
mod-kind-held = guardou para as autoridades uma denúncia sobre { $name }
mod-kind-released = liberou a denúncia guardada sobre { $name }
mod-until = até { $end }
# Lifting a sanction.
mod-lift = Retirar
mod-lift-title = Retirar a punição?
mod-lift-lead-mute = A pausa na conversa de { $name } termina agora.
mod-lift-lead-ban = O banimento de { $name } termina agora.
mod-lift-mute = Conversa pausada até { $end }.
mod-lift-ban = Banimento até { $end }.
mod-lifted = Punição retirada.
mod-lift-gone = Esta punição não existe mais. A conta pode ter sido excluída.
mod-lift-own = Você não pode retirar uma punição sua.
mod-error-not-yours = Esta punição não é sua. Só quem administra o jogo pode retirar.
mod-error-not-active = Esta punição já terminou ou já foi retirada.
# Read aloud while the button of a confirmation shows the blocks.
mod-saving = Salvando…
# A hold, a release, a lift or a change of the team that got no clear answer.
mod-unsure-offline = Sem conexão. A mudança pode ter sido registrada. Tente de novo para saber.
mod-unsure-broken = O servidor falhou, e a mudança pode ter sido registrada. Tente de novo para saber.
# The held reports, for the owner. The first two are on an open report.
mod-hold = Guardar para autoridades
mod-release = Liberar para apagar
mod-held-open = Guardadas
mod-held-title = Denúncias guardadas
mod-held-intro = Só você vê. Abrir uma fica registrado no histórico.
mod-held-empty = Nenhuma denúncia guardada.
mod-held-load-failed = Não deu para carregar a lista.
mod-held-stale = Não deu para atualizar. A lista pode estar desatualizada.
mod-held-dates = Feita em { $made } · Guardada em { $held }
mod-held-status = Situação
mod-held-status-open = sem decisão
mod-held-status-dismissed = arquivada
mod-held-status-acted = com medida
mod-held-back = Voltar às guardadas
mod-held-name = Nome quando foi guardada: { $name }
# To hold a report, and what it does.
mod-hold-title = Guardar denúncia { $n }?
mod-hold-lead = Ela não será apagada até você liberar, mesmo que alguém exclua a conta.
mod-hold-effect = O conteúdo é cifrado, ela sai da fila e só você a vê.
mod-hold-gone = A conta denunciada já foi excluída. O nome de hoje não existe mais para guardar.
mod-hold-confirm = Guardar
# To release one. The two "deletes" are for a report that a release erases.
mod-release-title = Liberar denúncia { $n }?
mod-release-lead = Ela volta ao prazo normal de apagamento e os moderadores podem vê-la.
mod-release-deletes = Liberar apaga esta denúncia, na hora ou na próxima limpeza.
mod-release-deletes-open = Liberar apaga esta denúncia, na hora ou na próxima limpeza. Se for decidir, decida antes de liberar.
mod-release-now = Se o prazo já passou, some na próxima limpeza (a cada hora). Se quem denunciou excluiu a conta, é apagada agora.
mod-release-gone = A conta denunciada foi excluída: o nome { $name } se perde.
mod-release-final = O que for apagado não volta.
mod-release-confirm = Liberar
# How it went.
mod-held-done = Denúncia { $n } guardada.
mod-released-done = Denúncia { $n } liberada.
mod-held-already-decided = Outra pessoa já decidiu esta denúncia. A lista foi atualizada.
mod-hold-no-key = Não dá para guardar: a chave ainda não foi configurada no servidor. Nada mudou, e o prazo de apagamento continua correndo.
mod-hold-cannot-seal = Não deu para guardar. Nada mudou. Tente de novo.
mod-held-no-key = Falta a chave no servidor para abrir ou liberar esta denúncia. Ela continua guardada.
mod-held-cannot-open = O conteúdo desta denúncia não abre. Nada foi apagado.
mod-already-held = Esta denúncia já estava guardada.
mod-already-released = Esta denúncia já tinha sido liberada. A lista foi atualizada.
mod-held-not-found = Esta denúncia não existe mais. A lista foi atualizada.
# The moderators, for the owner.
mod-team-intro = Só adicione adultos que você conhece.
mod-team-login = Usuário do GitHub
mod-team-find = Procurar
mod-team-empty = Ninguém na moderação ainda.
mod-team-failed = Não deu para carregar a lista.
mod-team-stale = Não deu para atualizar. A lista pode estar desatualizada.
mod-team-needs-login = Escreva o usuário do GitHub.
mod-team-unknown = Ninguém com esse usuário entrou no jogo.
mod-team-ambiguous = Duas contas do jogo têm esse usuário. Não dá para saber qual é a certa.
mod-team-unfinished = Essa pessoa ainda não terminou de criar a conta.
mod-team-banned = Essa pessoa está banida e não pode moderar.
mod-team-already = Essa pessoa já faz parte da moderação.
mod-team-own = Esse usuário é o seu. Você já tem esse acesso.
mod-team-owner = Essa pessoa administra o jogo e já tem esse acesso.
mod-team-add-title = Adicionar { $name }?
mod-team-add-lead = { $name } poderá ver denúncias, pausar conversas e banir por até 30 dias.
mod-team-add = Adicionar
mod-team-added = { $name } agora faz parte da moderação.
mod-team-since = desde { $date }
mod-team-remove = Remover
mod-team-remove-title = Remover { $name }?
mod-team-remove-lead = O acesso à moderação acaba na hora.
mod-team-removed = { $name } não faz mais parte da moderação.
mod-team-gone = Essa pessoa já não fazia parte da moderação.
# The appeals that wait (M9 Task 14), for the owner.
mod-appeals-intro = Só você decide recursos.
mod-appeals-empty = Nenhum recurso esperando.
mod-appeals-back = Voltar aos recursos
mod-appeal-sent = Recurso enviado em { $date }
mod-appeal-text = O que a pessoa escreveu
mod-appeal-report = Ver a denúncia
mod-appeal-keep = Manter
mod-appeal-lift = Retirar punição
mod-appeal-keep-title = Manter a punição?
mod-appeal-keep-lead = A punição de { $name } continua como está.
mod-appeal-final = O recurso termina aqui: a pessoa não pode recorrer de novo.
# How it went.
mod-appeal-kept-done = Recurso decidido: a punição continua.
mod-appeal-lifted-done = Recurso decidido: a punição foi retirada.
mod-appeal-already = Este recurso já foi decidido. A lista foi atualizada.
mod-appeal-already-maybe-you = Este recurso já está decidido. Talvez a sua primeira tentativa tenha funcionado.
mod-appeal-ended = A punição terminou antes da decisão. Não há mais o que decidir.
mod-appeal-gone = Este recurso não existe mais. A conta pode ter sido excluída.
mod-appeal-own = Este recurso é seu. Só outra pessoa que administra o jogo pode decidir.
mod-appeal-report-gone = A denúncia deste recurso não existe mais.
# A player's own appeal, on the ban screen and in "See why".
sanction-appeal = Recorrer
sanction-lifted = Sua punição foi retirada.
appeal-title = Recorrer da decisão
appeal-lead = Conte por que a decisão deve mudar. Você pode recorrer uma vez.
appeal-hint = Seu recurso
appeal-send = Enviar recurso
appeal-sent = Recurso enviado em { sanction-date }. Aguarde a resposta.
# Sent just now: the server has not told the date yet.
appeal-sent-now = Recurso enviado. Aguarde a resposta.
appeal-kept = Recurso analisado: a decisão foi mantida.
appeal-lifted = Recurso analisado: a punição foi retirada.
# Why an appeal was not sent. What was written stays in the field.
appeal-error-empty = Escreva o recurso antes de enviar.
appeal-error-long = O recurso passou de { $max } caracteres. Encurte o texto.
appeal-error-already = Você já recorreu desta decisão.
appeal-error-ended = Esta punição já terminou. Não há mais do que recorrer.
appeal-error-gone = Esta punição não existe mais.
appeal-error-signed-out = Sua sessão terminou e o recurso não foi enviado. Copie o texto, recarregue a página e entre de novo.
appeal-error-busy = O servidor está ocupado e o recurso não foi enviado. Tente daqui a pouco.
appeal-error-refused = O servidor não aceitou o recurso. Copie o texto e recarregue a página.
appeal-error-offline = Sem conexão. Não sabemos se o recurso chegou. Seu texto continua aqui: tente de novo.
appeal-error-broken = O servidor falhou. Não sabemos se o recurso chegou. Seu texto continua aqui: tente de novo.
# The reports a player made, in the account menu.
my-reports-open = Minhas denúncias
my-reports-title = Minhas denúncias
my-reports-new = { $n } com resposta nova
# Read aloud on the account button, which shows a mark.
my-reports-news = Há resposta nova para uma denúncia sua.
my-reports-back = Voltar ao perfil
my-reports-intro = Denúncias que você fez nos últimos { $days } dias.
# Uma denúncia: do que se tratava, ou onde foi feita, e o dia.
my-reports-item = { $category } · { $date }
# A resposta dela ainda não tinha sido vista.
my-reports-new-mark = novo
my-reports-state-open = em análise
my-reports-state-acted = agimos
my-reports-state-not-acted = sem regra quebrada
my-reports-empty = Você não fez denúncias nos últimos { $days } dias.
my-reports-failed = Não deu para carregar suas denúncias.
my-reports-banned = Sua conta está banida, então esta lista está fechada.

# Sanctions (M9 Task 10, reference m9-moderation): what a muted or a banned
# player sees, and the mute of a report that failed (board row 997).
toast-reported-not-muted = Denúncia enviada, mas não deu para silenciar { $name }.
# The new account's wait is over by this clock, and the server opens the chat.
chat-new-account-soon = Você poderá escrever aqui daqui a pouco.
# When a mute or a ban ends, by the player's own clock: "29/12 às 14:30", with
# the year when it is not the current one (`$year` is `this` then). `$dd` and
# `$mm` have two digits, `$month` is a number.
sanction-end = { sanction-date } { at-time }
sanction-date = { $year ->
    [this] { $dd }/{ $mm }
   *[other] { $dd }/{ $mm }/{ $year }
}
sanction-muted = Sua conversa está pausada até { sanction-end }.
# The mute is over by this clock, and the server opens the chat.
sanction-muted-ending = Sua conversa volta daqui a pouco.
sanction-why = Ver por quê
sanction-mute-title = Conversa pausada
sanction-ban-title = Sua conta está banida
sanction-ban-lead = Por enquanto você não entra com esta conta.
sanction-rule = Motivo
sanction-message = Mensagem da moderação
sanction-ends = Termina
sanction-local-time = No horário do seu aparelho.
sanction-person = Uma pessoa tomou esta decisão.
sanction-terms = Ler os termos
sanction-guest = Jogar como convidado
sanction-back-to-ban = Ver meu banimento
# What a banned account may do with its projects, on every track at once.
sanction-hide-projects = Esconder links dos projetos
sanction-unlink-projects = Desvincular meus projetos
sanction-unlink-title = Desvincular seus projetos?
sanction-unlink-body = Isso remove os vínculos e os resultados das etapas do Lambdaria. Os repositórios no GitHub não são alterados.
sanction-unlink-loss = Suas insígnias e o XP de projeto de todas as trilhas somem.
sanction-projects-hidden = Os links dos seus projetos estão escondidos.
sanction-projects-unlinked = Seus projetos foram desvinculados.
sanction-projects-none = Você não tem projeto vinculado.
sanction-projects-failed = Não deu certo. Tente de novo.
# The ban is known, but not yet why (`GET /me` failed).
sanction-no-reason = Não deu para carregar o motivo. Tentando de novo…
# After "Play as guest", while the server has not said who this browser is.
entry-no-answer = O servidor não respondeu. Tentando de novo…
