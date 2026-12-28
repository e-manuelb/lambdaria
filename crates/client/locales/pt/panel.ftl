# The texts only the moderation panel shows (M9 Task 11). A text here may name
# one of `main.ftl`; one there cannot name one of these, and no key is in both.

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
mod-action-reset = Trocar o nome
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
mod-confirm-reset = Trocar o nome de { $name }.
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
mod-error-terms = Os termos mudaram. Recarregue a página e aceite para voltar a moderar.
mod-error-terms-draft = Os termos mudaram. Copie o que escreveu antes de recarregar a página.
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
mod-kind-message-hidden = escondeu uma mensagem de { $name }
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
# Hiding the reported message from the players.
mod-hide = Ocultar mensagem
mod-hide-title = Ocultar a mensagem?
mod-hide-lead = Os outros jogadores deixam de ver esta mensagem.
mod-hide-author = Quem escreveu continua vendo e não recebe aviso.
mod-hide-report = A denúncia guarda a cópia e continua como está.
mod-hide-final = Não dá para desfazer.
mod-hide-confirm = Ocultar mensagem
mod-hide-sending = Ocultando a mensagem…
mod-hide-hidden = Oculta para os outros jogadores
mod-hide-gone = Esta mensagem não existe mais.
mod-hide-no-key = Falta a chave no servidor, então não dá para ocultar. Nada mudou.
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
# The reports about questions (M9 Task 24), for every moderator.
mod-tab-questions = Perguntas
mod-questions-intro = Avisos sobre perguntas, sem o nome de quem enviou.
mod-questions-empty = Nenhum aviso sobre perguntas.
mod-questions-count = { $count ->
    [one] { $count } aviso
   *[other] { $count } avisos
}
mod-questions-close = Fechar aviso
# Before the id of the track whose variant was shown.
mod-questions-variant = variante
# Where the question was asked.
mod-questions-chapter = Lição
mod-questions-review = Revisão
mod-questions-boss = Chefe
# The server compares all the questions, not only this one.
mod-questions-changed = As perguntas mudaram depois deste aviso. O erro pode já estar corrigido.
mod-questions-unseen = { $count ->
    [one] Mais { $count } aviso não aparece aqui. Fechar fecha todos.
   *[other] Mais { $count } avisos não aparecem aqui. Fechar fecha todos.
}
mod-questions-more = Há mais avisos. Feche alguns para ver os próximos.
# How it went.
mod-questions-closed = Os avisos dessa pergunta foram fechados.
mod-questions-already = Esse aviso já estava fechado. A lista foi atualizada.
mod-questions-gone = Esse aviso não existe mais. A lista foi atualizada.
