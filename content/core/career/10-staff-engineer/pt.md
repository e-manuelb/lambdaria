+++
title = "Engenheiro staff: escopo, visão e influência"
npc = "Ingrid Halvorsen"
hello = [
  "Décimo andar. Aqui ninguém te entrega um ticket. Você acha o problema primeiro.",
  "Um bom staff se mede pelo que os outros conseguem fazer sem ele.",
]
after = "Primeiro o mapa, depois a rota por escrito, e deixe o raciocínio viajar sem você."

[techniques.map-the-terrain]
name = "Mapeie o terreno primeiro"
desc = "Nas primeiras semanas, anote quem decide, o que já foi tentado e o que está em andamento, e confira com um patrocinador antes de propor qualquer coisa."

[techniques.diagnosis-policy-actions]
name = "Diagnóstico, política, ações"
desc = "Uma estratégia diz o que está errado agora, escolhe uma abordagem que recusa algo e lista passos que se reforçam."

[techniques.name-the-blocker]
name = "Dê nome ao bloqueio"
desc = "Num projeto parado, ache o único bloqueio e o seu dono, e conserte essa causa em vez de empurrar mais forte."

[techniques.teach-in-the-open]
name = "Ensine às claras"
desc = "Escreva a resposta uma vez num lugar compartilhado e passe o link, para o raciocínio escalar além das pessoas com quem você fala."
+++

# O papel: escopo, forma, foco

- O trabalho de staff tem três marcas. Escopo: o problema cruza times. Forma: ninguém te entrega um ticket, você enquadra o problema. Foco: você escolhe o que recebe atenção e o que não recebe.
- Quatro arquétipos: tech lead, arquiteto, solucionador e braço direito. O mesmo cargo pode ser trabalhos diferentes.
- Antes de aceitar um papel, pergunte qual é o arquétipo e como é uma semana normal.
- A profundidade fica: código ou revisão suficientes para o julgamento seguir atual.

## idea.md

```md
# Escopo, forma, foco
Um engenheiro sênior constrói bem uma casa. Um staff ajuda a decidir quais casas a vila constrói.
- **Escopo**: o problema cruza times, e o resultado se mede na organização.
- **Forma**: o trabalho chega como um problema vago, não como ticket. Você o enquadra primeiro.
- **Foco**: há mais problemas do que horas, então escolher um é deixar outro de lado de propósito.
- Quatro **arquétipos**:
  - **Tech lead**: guia a abordagem e a entrega de um time.
  - **Arquiteto**: cuida da direção e da qualidade de um domínio entre times.
  - **Solucionador**: mergulha num problema difícil e depois segue adiante.
  - **Braço direito**: amplia o alcance de um líder sênior até os detalhes.
- Duas empresas podem usar um cargo para dois arquétipos. Peça uma semana típica.
```

```notes
4 = "A forma é a marca menos visível: ninguém vê o problema enquadrado, só o trabalho que veio depois."
```

```panel
kind = "table"
title = "Os quatro arquétipos"
caption = "Cada um também tem um jeito típico de dar errado."
header = ["Arquétipo", "Pergunta", "Risco"]
rows = [
  ["Tech lead", "O time está construindo a coisa certa?", "Vira o gargalo do time"],
  ["Arquiteto", "As partes deste domínio se encaixam?", "Desenha caixas que ninguém constrói"],
  ["Solucionador", "O que está realmente errado aqui?", "Sai antes de o conserto pegar"],
  ["Braço direito", "O que meu líder precisa saber?", "Age sem um mandato claro"],
]
```

## incident-week.txt

{{quiz:c1-incident-1}}

# Orientar-se na organização

- Três perguntas: onde estou (quem financia meu time, quem decide, que número o avalia), qual é o terreno e para onde vou.
- O terreno tem dois mapas: o organograma e o real, com quem é consultado antes de uma decisão, o que já foi tentado e o que está em andamento.
- Para onde você vai: pergunte ao gestor e a um patrocinador, que enxergam coisas diferentes.
- No início, a entrega é um mapa escrito, não uma proposta.

## idea.md

```md
# Onde você está, o terreno, para onde vai
Quem viaja lê três coisas antes de andar: o ponto "você está aqui", o terreno e o destino.
- **Onde você está**: a quem seu time se reporta, para que é financiado e que número o avalia.
- **O terreno**: o organograma mais o mapa real. Quem é consultado antes de uma decisão? O que foi tentado antes, e por que parou? O que anda?
- **Para onde você vai**: o que a empresa precisa de staff este ano e o que o seu próximo nível pede. Pergunte ao gestor e a um **patrocinador**, alguém com autoridade fora da sua linha.
- Escreva o mapa e deixe o patrocinador corrigi-lo antes de propor.
- Uma proposta sem o mapa encontra o primeiro veto na reunião.
```

```notes
4 = "Docs e postmortems antigos mostram o que já foi tentado."
```

```panel
kind = "table"
title = "Perguntas para o mapa"
header = ["Pergunta", "Quem sabe"]
rows = [
  ["Quem decide o orçamento aqui?", "O gestor do seu gestor"],
  ["O que já foi tentado?", "Quem estava lá, docs antigos"],
  ["Como é o próximo nível?", "Seu gestor, um colega promovido"],
  ["O que já está planejado?", "Donos do roadmap"],
]
```

## incident-proposal.txt

{{quiz:c2-incident-1}}

# Visão e estratégia

- A visão é onde queremos estar em dois ou três anos, em poucas frases que qualquer um repete.
- A estratégia é a rota de hoje até lá, em três partes: diagnóstico, política orientadora e ações coerentes.
- Visão sem estratégia é cartaz; estratégia sem visão vaga. Uma lista de metas não é estratégia.
- O teste: quem não estava na sala consegue usá-la para resolver uma decisão. As decisões seguintes vão em ADRs que apontam para ela.

## idea.md

```md
# Visão e estratégia
A visão é o porto no mapa. A estratégia é a rota, com as pedras marcadas.
- **Visão**: o futuro que queremos em dois ou três anos. Poucas frases, que qualquer um repete.
- **Estratégia**: a rota a partir de hoje. Três partes:
  1. **Diagnóstico**: o que acontece agora, com evidência.
  2. **Política orientadora**: a abordagem escolhida, incluindo o que não faremos.
  3. **Ações coerentes**: passos que se reforçam.
- Visão sem estratégia é um cartaz. Estratégia sem visão vaga.
- "Mais rápido, mais seguro, mais barato" é uma lista de metas: não nomeia problema e não recusa nada.
- Teste: um engenheiro novo, que não estava na sala, consegue usá-la para resolver uma decisão.
```

```notes
6 = "Sem uma recusa não há política: cada time poderia continuar fazendo exatamente o que fazia."
```

```panel
kind = "flow"
title = "Uma estratégia ilustrativa, em resumo"
steps = [
  ["Visão", "analistas respondem uma pergunta nova no mesmo dia"],
  ["Diagnóstico", "cada dataset é copiado à mão para três ferramentas, e as cópias divergem"],
  ["Política", "datasets novos entram num só repositório governado; paramos de criar cópias por time"],
  ["Ações", "mover os cinco datasets mais usados e depois aposentar as cópias manuais"],
]
```

## trap-strategy.txt

{{quiz:c3-trap-1}}

# Escolher o trabalho e liderá-lo

- Horas são um orçamento: cada projeto que você pega é um que você recusa. Pese alavancagem, patrocinador, risco, custo e crescimento.
- Prefira o trabalho que destrava muita gente ao que só você consegue terminar.
- Um projeto grande começa com um objetivo de uma linha, não-objetivos por escrito e um dono nomeado para cada parte.
- Marcos mostram valor cedo, a lista de riscos é revista toda semana e a má notícia sobe cedo, com opções. A base é o design doc do mestre de liderança.

## idea.md

```md
# Escolha o trabalho, depois lidere
Cada projeto que você pega é um que você recusa.
- **Escolher**: faça cinco perguntas.
  - **Alavancagem**: ajuda muita gente ou só você?
  - **Patrocinador**: alguém com autoridade quer isso pronto?
  - **Risco**: você sobrevive a uma falha e aprende com ela?
  - **Custo**: o que você deixa de fazer para abrir espaço?
  - **Crescimento**: cresce você ou os outros?
- **Liderar** um projeto grande:
  - Um objetivo de uma linha e os **não-objetivos**, por escrito.
  - Um **dono** por parte, com nome.
  - **Marcos** que mostram valor cedo.
  - Uma **lista de riscos** curta, revista toda semana.
  - A má notícia sobe cedo, com opções.
```

```notes
7 = "O custo é a pergunta que todo mundo pula: diga em voz alta o que você vai deixar de fazer."
```

```panel
kind = "table"
title = "Dois candidatos (ilustrativo)"
header = ["Candidato", "Alavancagem", "Patrocinador", "Custo", "Pegar?"]
rows = [
  ["Ferramenta de testes compartilhada", "Muitos times", "Sim", "Baixo", "Sim"],
  ["Reescrever um módulo preferido", "Um time", "Não", "Alto", "Não"],
]
```

## trap-kickoff.txt

{{quiz:c4-trap-1}}

# Diagnosticar um projeto parado

- Uma parada tem causa. Ache antes de consertar, porque empurrar mais forte não resolve nenhuma delas.
- Cinco causas comuns: objetivo confuso, ninguém que decida, dependência bloqueada, escopo crescendo e incógnita técnica. Cada uma deixa um sinal.
- Conserte pela causa: reescreva o objetivo, escale com duas opções, negocie ou corte a dependência, corte escopo, faça um spike.
- Dê nome ao único bloqueio e ao seu dono primeiro.

## idea.md

```md
# Por que está parado?
Um projeto parado é um carro que não anda. Empurrar mais forte não ajuda: olhe debaixo do capô.
- Pergunte a três pessoas, uma a uma, o que é "pronto". Respostas diferentes: **objetivo confuso**.
- Quando foi a última decisão? Data antiga: **ninguém que decida**.
- Trabalho esperando outro time? **Dependência bloqueada**.
- O plano segue ganhando itens novos? **Escopo crescendo**.
- Uma peça-chave é um mistério? **Incógnita técnica**: faça um spike.
- Dê nome ao único bloqueio e ao seu dono, e escolha o conserto dessa causa.
```

```notes
8 = "Nomear o dono transforma \"estamos bloqueados\" num pedido que alguém consegue responder."
```

```panel
kind = "table"
title = "Causa, sinal, primeiro conserto"
header = ["Causa", "Sinal", "Primeiro conserto"]
rows = [
  ["Objetivo confuso", "Respostas diferem", "Objetivo de uma linha, combinado"],
  ["Ninguém que decida", "Última decisão antiga", "Escalar com duas opções"],
  ["Dependência bloqueada", "Tarefas esperam outro time", "Negociar ou cortar"],
  ["Escopo crescendo", "Itens novos não param de chegar", "Menor versão útil"],
  ["Incógnita técnica", "Estimativas muito dispersas", "Um spike curto"],
]
```

## incident-status.txt

{{quiz:c5-incident-1}}

# Extra: influência em escala e ser exemplo

- Você não vai a todas as reuniões, então o seu raciocínio precisa viajar sem você.
- Escreva as decisões, ensine em lugares compartilhados, converse com os afetados antes da reunião e dê crédito em público.
- Forme outras pessoas, para as boas decisões acontecerem sem você.
- As pessoas copiam o que você faz mais do que o que diz: admita erros, diga "não sei", peça feedback.

## idea.md

```md
# Influência em escala
Uma conversa ajuda uma pessoa. Um documento ajuda todos que o lerem depois.
- **Escreva**: uma decisão explicada num documento é lida muitas vezes. Uma tomada numa call é ouvida uma vez.
- **Ensine às claras**: guias, palestras e revisões em lugares compartilhados, não em mensagens privadas.
- **Sem surpresas**: converse com os afetados, um a um, antes da reunião.
- **Dê crédito** em público.
- **Forme outros** para as boas decisões acontecerem sem você.
- **Exemplo**: as pessoas copiam o que você faz. Admita um erro em público. Diga "não sei". Peça feedback.
- Teste: como o time trabalha enquanto você está fora?
```

```notes
2 = "Escala aqui é o número de pessoas que o seu raciocínio alcança, não o tamanho do seu time."
```

```panel
kind = "table"
title = "Privado versus às claras"
header = ["Privado", "Às claras"]
rows = [
  ["Responder numa mensagem direta", "Responder num guia e passar o link"],
  ["Decidir numa call", "Registrar num ADR"],
  ["Consertar você mesmo", "Mostrar como, e o dono conserta"],
]
```

## incident-help.txt

{{quiz:c6-incident-1}}

## further-reading.md

```md
# Para ir além
- *The Staff Engineer's Path*, Tanya Reilly, capítulos 2 a 6 e 8.
```
