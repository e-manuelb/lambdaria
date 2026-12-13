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
+++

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

{{quiz:c1-incident-1}}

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

{{quiz:c2-trap-1}}

# Análise de trade-offs

- Cada escolha melhora um motor custando outro. Compare as opções só nos motores.
- Escreva os custos ao lado dos ganhos. Um desenho sem desvantagem listada não foi examinado.
- Registre o resultado numa nota de decisão curta, para a condição de revisão ficar no papel.

## idea.md

```md
# Análise de trade-offs
- Nenhuma opção é a melhor. Cada uma é a menos ruim para **estes** motores.
- Compare duas ou três opções, só nos motores que você ranqueou.
- Pares que se puxam: latência baixa de escrita e consistência forte entre regiões; checagens rígidas de segurança e velocidade; flexibilidade e simplicidade.
- Para cada opção, liste o que ela **ganha** e o que ela **custa**.
- "Sem desvantagem" quer dizer que ninguém procurou as desvantagens.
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

{{quiz:c3-trap-1}}

# Fitness functions

- Uma fitness function é uma verificação automática que falha quando uma característica motora escorrega.
- As atômicas testam uma coisa (nenhum módulo importa um pacote proibido). As holísticas testam o caminho todo (teste de carga, taxa de erro).
- As disparadas rodam no pipeline. As contínuas vigiam a produção.

## idea.md

```md
# Fitness functions
- Uma **fitness function** é uma verificação automática de uma característica. Ela falha o build ou levanta um alerta quando o valor escorrega.
- **Atômica**: uma regra, por exemplo "nada em `domain` importa `web`", checada com uma ferramenta como `ArchUnit`.
- **Holística**: o caminho inteiro, por exemplo um teste de carga que falha acima de p95 400 ms ou 1% de erros.
- **Disparada**: roda a cada merge ou toda noite.
- **Contínua**: vigia a produção, por exemplo um alerta sobre o orçamento de erro.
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

## further-reading.md

```md
# Para ler mais
- *Fundamentals of Software Architecture*, Mark Richards e Neal Ford: os capítulos sobre identificar, medir e governar características de arquitetura.
- *Software Architecture: The Hard Parts*, Neal Ford, Mark Richards, Pramod Sadalage e Zhamak Dehghani: os capítulos sobre análise de trade-offs e quanta.
```
