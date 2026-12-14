+++
title = "Características de arquitetura e trade-offs"
npc = "Calculista Teodora Vão"
hello = [
  "Uma ponte não é feita para ser tudo. Ela é feita para aguentar uma carga, e eu sei qual.",
  "Software é igual. Diga o que precisa se sustentar, e eu digo quanto custa.",
]
after = "Poucos motores, cada um com um número, e uma verificação que toca quando um deles escorrega."

[techniques.rank-the-drivers]
name = "Ranquear os motores"
desc = "Combine com o negócio as duas ou três características que moldam o desenho, e deixe o resto ser bom o bastante."

[techniques.give-it-a-number]
name = "Dar um número"
desc = "Uma característica vira requisito quando tem valor, unidade, lugar onde se mede e janela de tempo."

[techniques.guard-with-a-check]
name = "Vigiar com uma verificação"
desc = "Uma fitness function no pipeline ou em produção falha alto quando uma característica motora escorrega."

[[further_reading]]
title = "Fundamentals of Software Architecture"
author = "Mark Richards e Neal Ford"
chapter = "os capítulos sobre identificar, medir e governar características de arquitetura"

[[further_reading]]
title = "Software Architecture: The Hard Parts"
author = "Neal Ford, Mark Richards, Pramod Sadalage e Zhamak Dehghani"
chapter = "os capítulos sobre análise de trade-offs e quanta"
+++

# As falácias da computação distribuída

- Chamar outra máquina não é chamar uma função local: a chamada pode falhar, esperar, ser lida ou mudar de lugar.
- Oito crenças falsas antigas sobre redes têm, cada uma, um padrão que responde a elas.
- Escrever a crença ao lado da resposta mostra o que um desenho assume em silêncio.

## idea.md

```md
# As falácias da computação distribuída
- As **falácias** são oito crenças que parecem verdade no notebook e falham em produção.
- "A rede é confiável": chamadas se perdem. Resposta: um **retry**, numa operação **idempotente**.
- "A latência é zero": uma chamada pode travar. Resposta: um **timeout** em toda chamada, menor que o limite de quem chama.
- "A rede é segura": qualquer um no caminho pode ler. Resposta: **TLS** em cada salto.
- "A topologia não muda": endereços se mexem. Resposta: achar serviços por nome, nunca por endereço fixo.
- As outras quatro: a banda é infinita, há um só administrador, o transporte é de graça, a rede é homogênea.
- Cada crença esconde uma suposição num desenho, e cada resposta tem um preço.
```

```notes
3 = "Um retry só é seguro quando repetir a chamada não muda nada. Veja Padrões de projeto e Entrega garantida."
```

```panel
kind = "table"
title = "Crença, resposta, onde ensinamos"
header = ["Crença", "Resposta", "Onde"]
rows = [
  ["A rede é confiável", "retry mais chave de idempotência", "Padrões de projeto; Entrega garantida"],
  ["A latência é zero", "timeout, depois falhar rápido", "Padrões de projeto"],
  ["A rede é segura", "TLS em cada salto", "HTTPS e TLS"],
]
```

# As poucas que moldam o desenho

- Característica é uma qualidade que o sistema precisa ter e que não é funcionalidade: disponibilidade, deployability, segurança.
- A maioria é implícita: ninguém escreve, todo mundo espera.
- As motoras são duas ou três. Cada uma a mais custa dinheiro e puxa contra as outras.

## idea.md

```md
# As poucas que moldam o desenho
- Uma **característica** (um "-ilidade") é uma qualidade que o sistema precisa ter: disponibilidade, escalabilidade, testabilidade, segurança.
- Uma funcionalidade diz o que o sistema faz. Uma característica decide como ele precisa ser construído.
- A maioria é **implícita**: ninguém escreve "não perder um pedido pago", todo mundo espera.
- As **motoras** são as duas ou três que o desenho protege primeiro.
- Cada uma a mais soma custo e puxa contra as outras.
- Leia o negócio para achá-las: loja de liquidação teme queda, ferramenta de imposto teme número errado.
```

```notes
5 = "Uma quarta prioridade máxima costuma significar que ninguém ranqueou nada."
```

```panel
kind = "table"
title = "Mesma base de código, motoras diferentes"
header = ["Produto", "Motoras"]
rows = [
  ["Loja de liquidação", "disponibilidade, elasticidade, desempenho"],
  ["Exportação da folha", "corretude, auditabilidade, segurança"],
  ["Wiki interna", "simplicidade, custo, deployability"],
]
```

## incident-kickoff.txt

{{quiz:c2-incident-1}}

# Do desejo ao número

- "Escalável" e "rápido" não conseguem reprovar um teste. Um requisito precisa de valor, unidade e lugar de medição.
- Diga onde e quando: o gateway, o servidor e o navegador discordam, e um minuto não é um mês.
- Prefira percentis a médias em tudo que o usuário espera.

## idea.md

```md
# Do desejo ao número
- Um desejo: "o site precisa escalar". Um requisito: "3.000 checkouts por minuto, p95 abaixo de 400 ms".
- Quatro partes: um **valor**, uma **unidade**, **onde** se mede e em **qual janela**.
- Disponibilidade de "99,9%" significa pouco até você dizer: de quais requisições, medida onde, por mês ou por ano.
- Três famílias de números: operacionais (latência, erros), estruturais (tempo de build, ciclos de import) e de processo (lead time).
- Use **percentis** para espera; a média esconde a cauda lenta.
```

```notes
3 = "99,9% por mês permite cerca de 43 minutos de falha. Por ano, cerca de 8 horas."
```

```panel
kind = "table"
title = "Do desejo ao requisito"
header = ["Desejo", "Requisito"]
rows = [
  ["Confiável", "99,9% das chamadas da API respondem sem 5xx, por mês, no load balancer"],
  ["Fácil de mudar", "uma versão nova chega aos usuários em até 1 dia depois do merge"],
  ["Rápido", "busca com p95 abaixo de 300 ms a 200 requisições por segundo"],
]
```

## trap-sheet.txt

{{quiz:c3-trap-1}}

# Trade-offs e fitness functions

- Cada escolha melhora um motor custando outro: escreva os dois.
- Uma fitness function é uma verificação automática que falha quando uma característica motora escorrega.

## idea.md

```md
# Análise de trade-offs
- Nenhuma opção é a melhor. Cada uma é a menos ruim para **estes** motores.
- Pares que se puxam: latência baixa de escrita e consistência forte entre regiões; checagens rígidas de segurança e velocidade; flexibilidade e simplicidade.
- Para cada opção, liste o que ela **ganha** e o que ela **custa**.
- Guarde o resultado num ADR, com uma condição para revisá-lo (veja Liderança técnica).
```

```panel
kind = "table"
title = "E-mail de recibo no checkout"
header = ["Opção", "Ganha", "Custa"]
rows = [
  ["Chamar o provedor de e-mail na hora", "simples; recibo imediato", "uma queda do provedor derruba o checkout"],
  ["Pôr numa fila", "checkout continua rápido e sobrevive à queda", "recibo pode atrasar; mais uma peça para operar"],
]
```

## trap-adr.txt

{{quiz:c4-trap-1}}

## fitness.md

```md
# Fitness functions
- Uma **fitness function** é uma verificação automática de uma característica. Ela falha o build ou levanta um alerta quando o valor escorrega.
- **Atômica**: uma regra, por exemplo "nada em `domain` importa `web`", checada com uma ferramenta como `ArchUnit`.
- **Holística**: o caminho inteiro, por exemplo um teste de carga que falha acima de p95 400 ms ou 1% de erros.
- **Disparada** roda a cada merge; **contínua** vigia a produção.
- Sem a verificação, uma meta num documento apodrece em silêncio.
```

```notes
3 = "ArchUnit é uma biblioteca Java que testa dependências entre pacotes como testes de unidade."
```

## incident-retro.txt

{{quiz:c4-incident-1}}

# Mais fundo: o quantum de arquitetura

- Um quantum é a menor parte implantada sozinha, com dados próprios e características próprias.
- Chamadas entre quanta amarram suas características: uma chamada síncrona faz do mais fraco o limite.
- Partes com motores diferentes não devem dividir um quantum.

## idea.md

```md
# O quantum de arquitetura
- Um **quantum** é uma parte que é implantada sozinha, é dona dos seus dados e tem suas próprias características motoras.
- Um sistema pode ter vários: o checkout precisa de disponibilidade, o relatório semanal só de corretude.
- Uma chamada **síncrona** amarra quem chama à disponibilidade de quem responde. O mais fraco vira o limite (a disponibilidade em série de Monólito, SOA e microsserviços).
- Uma fila ou evento afrouxa o laço, e custa atraso.
- Duas partes com motores diferentes num só quantum impõem o motor mais rígido às duas, ou se machucam.
- Então o corte segue os motores, não os substantivos.
```

```panel
kind = "flow"
title = "De onde vem o limite"
steps = ["checkout 99,95%", "chama", "serviço de imposto 99,5%", "logo o checkout fica em no máximo 99,5%"]
```

## incident-monday.txt

{{quiz:c5-incident-1}}
