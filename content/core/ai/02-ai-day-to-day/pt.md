+++
title = "IA no dia a dia de desenvolvimento"
npc = "Técnico Anísio Lupa"
hello = [
  "O assistente do laboratório escreve código mais rápido que eu.",
  "Mas quem assina o tubo de ensaio sou eu. Então eu confiro com a lupa, linha por linha.",
]
after = "Teste verde só diz que o teste não pegou. A lupa continua sua."

[techniques.characterize-first]
name = "Fixar antes de refatorar"
desc = "Testes de caracterização prendem o comportamento atual antes de a IA reescrever, e mostram o que mudou."

[techniques.definition-of-done]
name = "Pedido com critério de pronto"
desc = "O pedido diz objetivo, contexto do projeto, restrição e qual teste tem de passar, em vez de adjetivos."

[techniques.verify-dependency]
name = "Conferir quem publica"
desc = "Dependência sugerida só entra depois de ver no Maven Central se o groupId é o oficial, desde quando e quem usa."
+++

# Pedir como quem passa um briefing

- Peço com objetivo, contexto, restrição e o teste que tem de passar.
- Tarefa grande: plano primeiro, depois passos pequenos com teste rodando.
- O que eu corrijo toda vez vai no arquivo de instruções do repositório. Procedimento ocasional vira skill.

## ideia.md

```md
# Pedir como quem passa um briefing
O assistente de **IA** (Inteligência Artificial) tem três modos: **autocompletar**, **chat** e **agente**.
Um bom pedido tem 5 partes: **objetivo**, **contexto**, **restrição**, **critério de pronto** e **formato**.
Tarefa grande: **plano primeiro**, você revisa o plano, depois passos pequenos.
A 1ª resposta é rascunho. Exemplo do projeto vale mais que adjetivo.
```

```notes
2 = "Por baixo é sempre um LLM (Large Language Model, Grande Modelo de Linguagem) com ferramentas: ler, buscar, editar, executar comando, rodar build e testes."
```

```panel
kind = "table"
title = "Fraco, forte, e o que mudou"
header = ["Pedido fraco", "Pedido forte", "O que mudou"]
rows = [
  ["Crie um endpoint de faturas.", "Em FaturaController, GET /faturas do usuário autenticado, paginado, no padrão de PedidoController. Spring Boot 3, sem dependência nova. Pronto quando FaturaControllerTest passar.", "objetivo, contexto, exemplo, restrição e critério de pronto"],
  ["Melhore este método.", "Sem mudar o comportamento, extraia as regras de desconto. Antes, escreva testes que fixem a saída atual.", "define \"melhor\" e protege o comportamento"],
  ["Por que está dando erro?", "Este teste falha com a stack trace abaixo. Liste três hipóteses e como descartar cada uma, antes de corrigir.", "dá evidência e pede raciocínio verificável"],
]
```

## CLAUDE.md

```md
# Serviço de cobrança
## Comandos
- Testes: ./mvnw test
## Convenções
- Java 21, Spring Boot 3. Records para DTOs.
- Dinheiro: BigDecimal com HALF_EVEN, nunca double.
## Armadilhas
- Endpoint de fatura filtra pelo cliente do token.
```

```notes
1 = "Arquivo de instruções do projeto: o agente lê em toda sessão, e ele muda por PR (Pull Request, Pedido de Integração), como código."
6 = "Regra que o código comum da internet viola: o agente não adivinha."
8 = "Prepara o cap. 2: o assistente tende a filtrar pelo id da URL."
```

```panel
kind = "list"
title = "Skill nova-migracao"
caption = "Só a description fica sempre no contexto. O resto entra quando a tarefa pede."
items = [
  "`name: nova-migracao` e `description: Cria uma migração Flyway no padrão do time.`",
  "NULL antes do NOT NULL, em outra migração.",
  "`CREATE INDEX CONCURRENTLY`, em arquivo separado.",
]
```

## incidente-time.txt

{{quiz:c1-incident-1}}

# Revisar como quem assina

- Reviso na ordem: entender, segurança, bordas, efeitos colaterais, erros, estilo.
- Confiro se todo método, propriedade e dependência existe na nossa versão, e quem publica.
- Teste verde só prova algo se falharia com o código errado.

## ideia.md

```md
# A IA escreve, você assina
A IA erra onde não tinha contexto: **IDOR** (Insecure Direct Object Reference, Referência Direta Insegura a Objeto), **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) concatenado, transação.
Ordem: entender sem crer no comentário, segurança, bordas, efeitos colaterais, erros, estilo.
Alucinação em 3 graus: **método** (o compilador pega), **propriedade** (ignorada), **dependência** (ataque).
Teste gerado pela mesma IA costuma testar o mock.
```

```notes
2 = "Transação: o Spring aplica `@Transactional` por proxy. Método private, ou chamado de dentro da própria classe, não passa pelo proxy e fica sem transação."
4 = "`spring.datasource.hikari.max-pool` não existe: o Spring ignora e sobe com o padrão."
5 = "Mude um sinal no código: se o teste continua verde, ele não testa nada."
```

```panel
kind = "list"
title = "Antes de aprovar"
items = [
  "Consigo explicar cada linha?",
  "Quem pode chamar isso e de quem são os dados?",
  "Todo método e propriedade citados existem na nossa versão?",
  "O que acontece com entrada vazia, nula ou enorme?",
  "Erros viram log e status certo, ou somem?",
  "Os testes falhariam se o código estivesse errado?",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Desconto.java

```java
import java.math.*;

public class Desconto {
    public static void main(String[] args) {
        System.out.println("double: "
            + new BigDecimal(0.1));
        System.out.println("String: "
            + new BigDecimal("0.10"));

        var valor = new BigDecimal("19.99");
        var bruto = valor.subtract(
            valor.multiply(new BigDecimal("0.10")));
        System.out.println("bruto: " + bruto);
        System.out.println("HALF_EVEN: "
            + bruto.setScale(2, RoundingMode.HALF_EVEN));
        try {
            bruto.setScale(2);
        } catch (ArithmeticException e) {
            System.out.println("setScale(2): "
                + e.getMessage());
        }
    }
}
```

```output
double: 0.1000000000000000055511151231257827021181583404541015625
String: 0.10
bruto: 17.9910
HALF_EVEN: 17.99
setScale(2): Rounding necessary
```

```notes
17 = "Somado ao catch da armadilha, fatura com mais de 2 casas vira lista vazia: dois erros que se escondem."
```

## incidente-dependencia.log

{{quiz:c2-incident-1}}

# Refatorar com rede, e saber quando não usar

- Antes de a IA refatorar, fixo o comportamento com testes e peço passos pequenos sem mudar comportamento.
- Quem abre e quem aprova o PR responde pelo código. PR gerado tem de caber numa revisão de verdade.
- Regra que vira código fica código. LLM só para texto livre, com a saída validada.

## ideia.md

```md
# Refatorar rápido exige rede
Fixe o comportamento **antes**, com testes de caracterização.
Passos pequenos, e peça "**sem mudar comportamento**".
Quem abre e quem aprova o PR responde pelo código.
Regra que vira código fica código: juros, imposto, validar o **CPF** (Cadastro de Pessoas Físicas).
Doc plausível e errada é pior que nenhuma: confira cada afirmação.
```

```notes
3 = "Misturar refatoração com correção de bug é o jeito mais fácil de quebrar algo sem ver."
4 = "Responder inclui o tamanho: PR que ninguém consegue ler inteiro é aprovado no cansaço."
```

```panel
kind = "table"
title = "Código tradicional contra LLM no sistema"
caption = "DORA (DevOps Research and Assessment, Pesquisa e Avaliação de DevOps) 2025: a IA amplifica o que o time já é."
header = ["", "Código", "LLM"]
rows = [
  ["Mesma saída?", "sim", "não garantido, nem com temperatura 0"],
  ["Como testar", "asserção exata", "casos avaliados por regra, amostragem"],
  ["Custo e latência", "microssegundos", "segundos e custo por token"],
  ["Bom para", "regra, cálculo, validação", "texto livre: resumir, classificar, extrair"],
]
```

## Caracterizacao.java

```java
public class Caracterizacao {
    // versão em produção, sem testes
    static int antigo(int kg, boolean capital) {
        if (kg <= 0) return 0;
        return (capital ? 10 : 15) + 2 * kg;
    }

    // versão "limpa" que o assistente devolveu
    static int novo(int kg, boolean capital) {
        int base = capital ? 10 : 15;
        return base + 2 * Math.max(kg, 0);
    }

    static int casos, mudou;

    // teste de caracterização: fixa o que existe
    static void conferir(int kg, boolean cap) {
        int a = antigo(kg, cap), n = novo(kg, cap);
        casos++;
        if (a == n) return;
        mudou++;
        System.out.println("kg=" + kg + " capital="
            + cap + ": " + a + " -> " + n);
    }

    public static void main(String[] args) {
        for (int kg : new int[]{0, 1, 5}) {
            conferir(kg, true);
            conferir(kg, false);
        }
        System.out.println(mudou + " de " + casos
            + " casos mudaram: não aprove");
    }
}
```

```output
kg=0 capital=true: 0 -> 10
kg=0 capital=false: 0 -> 15
2 de 6 casos mudaram: não aprove
```

```notes
11 = "A versão limpa mudou o kg=0: devolvia 0, agora cobra a base."
17 = "Teste de caracterização não diz o que é certo: diz o que mudou."
```

## incidente-pr.txt

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Sensação de velocidade não é dado: separo percepção de medição e meço tempo de ciclo, revisão e defeitos.
- Tudo que o agente lê pode virar instrução. A defesa é privilégio mínimo e PR revisado, não system prompt.
- Segredos fora do repositório e regras de deny no agente: o que ele lê pode ir ao provedor.
- Licença: a empresa responde como sempre. O detalhe jurídico é do jurídico.

## incidente-injection.txt

{{quiz:c4-incident-1}}

## settings.json

```json
{
  "permissions": {
    "deny": [
      "Read(./.env)",
      "Read(./.env.*)",
      "Read(./secrets/**)"
    ]
  }
}
```

```notes
4 = "O agente não lê só o que precisa: lê o que estiver ao alcance."
```

```panel
kind = "list"
title = "Na sua máquina"
items = [
  "Segredo fora do repositório.",
  "Nunca cole credencial de produção no chat.",
  "Plano que não treina com os seus dados.",
]
```

```panel
kind = "list"
title = "Código de terceiros"
items = [
  "O modelo pode reproduzir um trecho grande de código com licença restritiva, como a **GPL** (GNU General Public License, Licença Pública Geral GNU).",
  "Defesa: a política da empresa, o filtro de código público da ferramenta (o GitHub Copilot tem) e conferir bloco grande e específico.",
]
```

## produtividade.md

```md
# Sensação não é dado
**METR** (organização de pesquisa em avaliação de IA), 2025: estudo randomizado com devs experientes nos próprios repositórios.
Com IA, levaram ~19% mais tempo e achavam ter sido ~20% mais rápidos.
Dados de 2026 sugerem algum ganho, mas os autores chamam de evidência fraca.
Meça no time: tempo do 1º commit ao merge, rodadas de revisão e defeitos pós-merge.
Entrevista com IA liberada: o problema e a abordagem são seus, antes de qualquer prompt. Leia cada linha e rode as bordas.
```

```panel
kind = "bars"
title = "Percebido contra medido"
caption = "METR 2025. Os dados de 2026 apontam algum ganho, com evidência fraca."
unit = "%"
items = [
  { label = "Percebido", value = 20.0, color = "ok", text = "20% mais rápido" },
  { label = "Medido", value = 19.0, color = "erro", text = "19% mais lento" },
]
```
