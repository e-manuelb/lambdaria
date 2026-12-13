+++
title = "Estilos de arquitetura: de camadas a microsserviços"
npc = "Arquiteta Dionísia Planta"
hello = [
  "Uma cidade pode ser uma grade, um anel de vilarejos ou um castelo enorme. Nenhuma é a certa.",
  "Mostre o que a cidade precisa aguentar, e escolhemos juntas o seu formato.",
]
after = "Todo formato tem um preço. Escolha aquele cujo preço você consegue pagar."

[techniques.pick-style-by-drivers]
name = "Escolher o estilo pelos motores"
desc = "Parta das características ranqueadas e fique com o estilo mais simples que as cobre, nunca o mais da moda."

[techniques.split-by-domain-first]
name = "Cortar primeiro por domínio"
desc = "Divida o sistema em módulos por área de negócio antes de dividir por camada técnica, para uma funcionalidade ficar em um lugar só."

[techniques.one-style-per-quantum]
name = "Um estilo por quantum"
desc = "Partes com motores diferentes podem usar estilos diferentes; o estilo é da parte, não da empresa."
+++

# Camadas e monólito modular

- Um estilo é um formato repetível: quais partes existem, quem pode chamar quem e como implanta.
- Camadas cortam por papel técnico. O monólito modular corta por área de negócio. Os dois saem como uma unidade.
- Camadas são fechadas por padrão: a chamada vai para a camada seguinte, nunca além dela.

## idea.md

```md
# Camadas e monólito modular
- Um **estilo** fixa as partes, as chamadas permitidas e a implantação.
- **Em camadas**: apresentação, regras de negócio, acesso a dados. Uma requisição as cruza em ordem.
- Uma **camada fechada** só aceita chamadas da camada de cima. Assim a mudança numa camada não vaza para as outras.
- Barato e familiar, mas uma funcionalidade toca todas as camadas, e algumas requisições são **sinkholes**: atravessam camadas que não fazem nada.
- **Monólito modular**: corta primeiro por área de negócio (pedidos, cobrança), cada módulo com interface pública e tabelas próprias.
- Os dois implantam como uma unidade. O modular deixa mais portas abertas para depois.
```

```notes
3 = "Abrir uma camada de propósito, com motivo escrito, é aceitável. Pular por hábito, não."
```

```panel
kind = "table"
title = "Mesma unidade, outro corte"
header = ["Estilo", "Corta por", "Implantação"]
rows = [
  ["Em camadas", "papel técnico", "uma unidade"],
  ["Monólito modular", "área de negócio", "uma unidade"],
]
```

## trap-calls.txt

{{quiz:c1-trap-1}}

# Microkernel e baseado em serviços

- Microkernel é um núcleo pequeno e estável mais plug-ins que acrescentam comportamento.
- Baseado em serviços é um punhado de serviços grandes, muitas vezes sobre um banco compartilhado.
- O contrato núcleo-plug-in, ou a fronteira do serviço, é o que você precisa manter estável.

## idea.md

```md
# Microkernel e baseado em serviços
- **Microkernel**: um núcleo pequeno roda o fluxo comum, os **plug-ins** acrescentam o resto. Pense num editor e suas extensões.
- Serve a produtos em que as regras variam por cliente ou país e chegam com o tempo.
- O risco é o **contrato** entre núcleo e plug-ins: se ele muda sempre, todo plug-in quebra.
- **Baseado em serviços**: de quatro a uma dúzia de serviços grossos, cada um para uma área de negócio, em geral sobre um banco compartilhado.
- Dá deploys separados e isolamento de falhas sem o custo de muitos serviços minúsculos.
- O esquema compartilhado ainda é um ponto de acoplamento.
```

```panel
kind = "table"
title = "Quando cada um serve"
header = ["Estilo", "Serve quando", "Atenção"]
rows = [
  ["Microkernel", "regras variam por cliente", "contrato de plug-in instável"],
  ["Baseado em serviços", "poucos times, deploys separados", "mudança de esquema alcança todo serviço"],
]
```

## incident-plugins.txt

{{quiz:c2-incident-1}}

# Orientado a eventos e baseado em espaço

- Partes orientadas a eventos publicam fatos e outras reagem, então quem envia não espera nem sabe quem ouve.
- O custo: o fluxo inteiro é difícil de ver, e os dados são eventualmente consistentes. Veja Arquitetura orientada a eventos e Entrega garantida.
- Baseado em espaço mantém os dados quentes em memória junto das unidades de processamento e grava no banco depois, para picos extremos.

## idea.md

```md
# Orientado a eventos e baseado em espaço
- **Orientado a eventos**: uma parte publica um evento, as outras reagem. Quem envia não espera nem sabe quem ouve.
- Topologia **broker**: cada parte reage por conta própria. Topologia **mediator**: uma parte conduz a sequência.
- Ganha elasticidade e baixo acoplamento. Custa: fluxo espalhado por várias partes, ordem, duplicatas e consistência eventual.
- **Baseado em espaço**: muitas **unidades de processamento** idênticas, cada uma com os dados quentes em memória, sincronizadas por uma grade de dados.
- O banco é atualizado por baixo dos panos, então deixa de ser o gargalo de leitura e escrita.
- Serve a picos que nenhum banco absorve. Custa: complexidade e uma janela em que uma queda pode perder escritas recentes.
```

```notes
5 = "Um broker não é um mediator: o primeiro não tem maestro, o segundo tem."
```

```panel
kind = "flow"
title = "Caminho de escrita baseado em espaço"
steps = ["unidade atualiza a memória", "grade copia para as pares", "depois: grava no banco"]
```

## incident-onsale.txt

{{quiz:c3-incident-1}}

# Microsserviços e como escolher

- Microsserviços são muitos serviços pequenos, cada um dono dos seus dados e implantado sozinho.
- Compram times independentes e escala fina, e custam maturidade operacional e dados distribuídos.
- Escolha a partir dos motores ranqueados; fique com o estilo mais simples que os cobre.

## idea.md

```md
# Microsserviços e como escolher
- **Microsserviços**: muitos serviços pequenos, cada um com dados próprios, implantado sozinho, de um único time.
- Compram releases independentes e escala em grão fino.
- Custam chamadas de rede, dados distribuídos, observabilidade e um time de operação que os sustente.
- Para escolher: ranqueie os motores (capítulo 1 de Características de arquitetura), depois pegue o estilo mais simples que os cobre.
- Domínio nebuloso e um ou dois times costumam apontar para um monólito modular, como em Monólito, SOA e microsserviços.
```

```panel
kind = "table"
title = "Sete estilos de relance"
header = ["Estilo", "Serve quando", "Atenção"]
rows = [
  ["Em camadas", "pequeno, simples, barato", "sinkholes; funcionalidade espalhada em camadas"],
  ["Monólito modular", "domínio nebuloso, poucos times", "paredes dos módulos corroem sem checagem"],
  ["Microkernel", "regras variam por cliente", "contrato de plug-in instável"],
  ["Baseado em serviços", "deploys separados, poucos times", "esquema compartilhado"],
  ["Orientado a eventos", "fluxos elásticos e desacoplados", "difícil de rastrear; consistência eventual"],
  ["Baseado em espaço", "picos que um banco não absorve", "complexidade; escritas recentes em risco"],
  ["Microsserviços", "muitos times, escala independente", "custo operacional; dados distribuídos"],
]
```

## trap-services.txt

{{quiz:c4-trap-1}}

# Mais fundo: misturar e mudar de estilo

- Um sistema pode misturar estilos: o estilo é de cada quantum, não da empresa.
- Estilos não são uma escada. Um estilo maior não é um estilo melhor.
- Um estilo muda quando os motores mudam e o custo de ficar passa o custo de mover.

## idea.md

```md
# Misturar e mudar de estilo
- O checkout pode precisar de elasticidade; a ferramenta de admin só de simplicidade. Elas podem usar **estilos diferentes** no mesmo sistema.
- Um estilo pode ficar **dentro** de outro: um microkernel dentro de um serviço, um monólito modular atrás de um fluxo de eventos.
- Estilos não são uma escada a subir. "Maior" é outro conjunto de custos, não um estilo melhor.
- Mude quando os **motores mudarem** (tráfego, número de times, regulação) e ficar custar mais que mover.
- Uma ordem como "tudo vira microsserviços" pula o ranking.
```

```panel
kind = "text"
title = "Perguntas antes de mudar"
lines = [
  "Qual motor mudou, e como o medimos?",
  "Quanto o estilo atual nos custa por mês?",
  "Quanto custa a mudança, e dá para fazê-la uma parte de cada vez?",
]
```

## incident-mandate.txt

{{quiz:c5-incident-1}}

## further-reading.md

```md
# Para ler mais
- *Fundamentals of Software Architecture*, Mark Richards e Neal Ford: os capítulos sobre estilos de arquitetura e sobre como escolher um.
```
