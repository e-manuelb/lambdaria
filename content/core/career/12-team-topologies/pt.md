+++
title = "Topologias de times: quem cuida do quê"
npc = "Rosa Iturbe"
hello = [
  "Me mostre quem fala com quem e eu rabisco o seu sistema.",
  "Desenhe os times com o mesmo cuidado com que desenha os serviços.",
]
after = "Mude as caixas do organograma e o código juntos, e depois olhe de novo."

[techniques.shape-teams-for-the-design]
name = "Times moldados pelo desenho"
desc = "Decida quais partes devem mudar sozinhas e dê a cada uma um time que a entregue por conta própria."

[techniques.size-the-load]
name = "Medir a carga"
desc = "Conte o que um time precisa manter na cabeça e leve parte disso para outro lugar quando não cabe."

[techniques.choose-the-interaction]
name = "Escolher a interação"
desc = "Defina como dois times trabalham juntos e por quanto tempo, em vez de deixar acontecer."

[techniques.run-the-platform-as-product]
name = "Plataforma como produto"
desc = "Trate os times que a usam como clientes e conquiste a adoção deles."
+++

# O sistema copia os times

- **Lei de Conway**, vista em Monólito, SOA e microsserviços: o sistema tende a espelhar como as pessoas se comunicam.
- Times divididos por camada tendem a gerar software dividido por camada, e uma funcionalidade passa por várias filas.
- A **manobra inversa de Conway** molda os times para obter o desenho que você quer.

## idea.md

```md
# Primeiro os times, depois as caixas
- Olhe quem precisa conversar com quem, e muitas vezes dá para adivinhar onde o software é cortado.
- Um **time de componente** cuida de uma camada: telas, API, banco. Uma funcionalidade de cartão-presente precisa dos três e espera em três filas.
- Um **time de fluxo** cuida de um fluxo de trabalho do pedido à produção: telas, código e dados.
- A **manobra inversa de Conway**: decida primeiro quais partes devem mudar sozinhas e monte os times em volta delas.
- Um organograma novo não move código. Planeje a divisão do código junto com a mudança dos times.
```

```notes
3 = "A espera entre times costuma ser maior que o próprio trabalho."
```

```panel
kind = "table"
title = "Por camada ou por fluxo"
header = ["Times", "Funcionalidade nova", "Custo típico"]
rows = [
  ["Por camada", "passa por todos os times", "repasses e filas"],
  ["Por fluxo", "fica quase toda num time", "algumas habilidades repetidas"],
]
```

## incident-records.txt

{{quiz:c1-incident-1}}

# Quatro tipos de time

- **Alinhado a fluxo**: entrega um fluxo de valor de ponta a ponta. A maioria dos times deve ser assim.
- Times de **plataforma**, **habilitação** e **subsistema complicado** existem para tirar carga dos times de fluxo.
- A **carga cognitiva** é o limite: um time cuida só do que consegue carregar.

## idea.md

```md
# Quatro tipos, um propósito
- **Alinhado a fluxo**: cuida de um fluxo de trabalho, como o checkout, da ideia à operação.
- **Plataforma**: oferece serviços internos que os outros usam sozinhos, como logs e alertas.
- **Habilitação**: especialistas que ajudam outro time a ganhar uma habilidade, como tracing, e depois saem.
- **Subsistema complicado**: cuida de uma parte que exige conhecimento profundo, como um motor de cálculo de impostos.
- Os três últimos devem aliviar os times de fluxo, sem virar uma fila de espera.
- **Carga cognitiva**: o domínio, as ferramentas e a operação que o time precisa ter em mente. Passou do que cabe, toda mudança fica lenta e arriscada.
```

```notes
4 = "Um time de habilitação que vira ajuda permanente deixou de habilitar."
```

```panel
kind = "table"
title = "Que time é este?"
caption = "Pergunte o que o time deixa para trás."
header = ["Tipo", "Deixa para trás"]
rows = [
  ["Alinhado a fluxo", "funcionalidades prontas e em uso"],
  ["Plataforma", "serviços que os outros usam sozinhos"],
  ["Habilitação", "times que agora sabem fazer"],
  ["Subsistema complicado", "uma parte difícil funcionando"],
]
```

## trap-charter.txt

{{quiz:c2-trap-1}}

# Como os times trabalham juntos

- Três **modos de interação**: colaboração, X como serviço e facilitação.
- Cada um tem um custo. Escolha um de propósito e diga quando termina.
- O modo é uma escolha a rever, não um contrato permanente.

## idea.md

```md
# Três jeitos de se encontrar
- **Colaboração**: dois times trabalham de perto num problema. Serve para descobrir o que ainda não se sabe, e é cara.
- **X como serviço**: um time usa o que o outro oferece por uma interface clara, com pouca conversa.
- **Facilitação**: um time ajuda o outro a aprender ou tirar um obstáculo, e deixa a habilidade com ele.
- Dê um fim à colaboração: o que se espera aprender, e até quando.
```

```notes
5 = "Se ninguém sabe dizer quando termina, os dois times viraram um sem perceber."
```

```panel
kind = "table"
title = "Custo e ganho"
header = ["Modo", "Ganho", "Custo"]
rows = [
  ["Colaboração", "descoberta rápida", "muito tempo junto"],
  ["X como serviço", "times andam separados", "exige interface sólida"],
  ["Facilitação", "a habilidade fica", "ajudantes são poucos"],
]
```

## incident-handover.txt

{{quiz:c3-incident-1}}

# Plataforma como produto, e sinais de mudança

- Os usuários de uma plataforma são desenvolvedores. Ouça-os como ouviria clientes.
- Adoção e tempo poupado dizem mais que o número de funcionalidades entregues.
- O formato dos times não é permanente: observe os sinais de uma fronteira errada.

## idea.md

```md
# Continue olhando o formato
- Uma **plataforma como produto** tem usuários, um roadmap feito dos problemas deles e documentação que dá para seguir.
- Comece pequeno: ofereça o que a maioria dos times sofre para construir sozinha.
- Ofereça um **caminho pavimentado**: o jeito fácil e com suporte. Deixe espaço para quem tem um motivo real para sair dele.
- Meça quantos times a usam e quanto tempo um serviço novo leva até a produção.
- Formatos de time envelhecem: olhe de novo quando o trabalho vive esperando outros ou o plantão está espalhado demais.
```

```notes
5 = "O tempo até a produção conta a espera, não só a digitação."
```

```panel
kind = "list"
title = "Sinais de fronteira errada"
items = [
  "Os tickets se acumulam num time.",
  "Um time é acionado por código que nunca escreveu.",
  "Ninguém sabe dizer de quem é a parte que falhou.",
]
```

## incident-portal.txt

{{quiz:c4-incident-1}}
