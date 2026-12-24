+++
title = "DDD: domínio, agregados e contextos delimitados"
npc = "Intérprete Ondina"
hello = [
  "Em cada ilha, \"cliente\" quer dizer uma coisa diferente.",
  "Eu não misturo as línguas. Cada ilha fala a sua.",
]
after = "Quer mudar o bloco? Peça à raiz, nunca às peças."

[techniques.change-through-root]
name = "Só pela raiz"
desc = "Os filhos do agregado entram e mudam só por métodos da raiz, que confere a invariante; nada de salvar o filho direto."

[techniques.value-object]
name = "Objeto de valor"
desc = "Um tipo imutável que se valida no construtor substitui o texto solto: CEP inválido nem chega a existir (em Java, um record no lugar da String)."

[techniques.reference-by-id]
name = "Outro agregado por id"
desc = "Guarde o id do outro agregado, não o objeto: a transação fica num agregado só e nada puxa meio banco (em Java, Long clienteId, não @ManyToOne Cliente)."
+++

# A mesma palavra, quatro modelos

- Contexto delimitado é a fronteira onde um modelo e a sua linguagem valem: o Cliente da cobrança não é o Cliente do faturamento, e cada um tem o seu, ligado só por id.
- Linguagem ubíqua: o nome que o negócio usa na reunião é o nome da classe (Titulo, ReguaDeCobranca); tradução é onde o requisito se perde.
- Recorto serviço ou módulo por contexto, não por substantivo: o serviço Clientes de 80 campos é o erro clássico. O contexto é decisão de design; virar serviço é decisão de deploy.
- O core domain (o que diferencia o negócio) merece o melhor modelo; o genérico (login, e-mail, gateway) se compra pronto.

## ideia.md

```md
# A mesma palavra, quatro modelos
- **DDD** (Domain-Driven Design, Projeto Orientado ao Domínio): o código fala a língua do negócio.
- Para o comercial, **cliente** é quem assinou o plano. Para o financeiro, é quem está devendo.
- **Linguagem ubíqua**: o nome da reunião é o nome da classe. O financeiro diz "título"? O código tem `Titulo`.
- **Contexto delimitado**: a fronteira onde um modelo e a sua linguagem valem. Dentro dele, "cliente" tem um sentido só.
- Cada contexto tem o seu `Cliente`, ligado aos outros pelo id, por eventos ou por uma **API** (Application Programming Interface, Interface de Programação de Aplicações) pequena. Nunca pelas tabelas.
- Recorte serviço ou módulo **por contexto, não por substantivo**.
- **Core domain**, o que diferencia o negócio, ganha o melhor modelo. O genérico (login, e-mail, gateway) se compra pronto.
```

```notes
5 = "Monólito modular primeiro: um pacote por contexto. Virar serviço separado é decisão de deploy."
```

```panel
kind = "table"
title = "Cliente em quatro contextos"
caption = "Quatro modelos, ligados só pelo id."
header = ["Contexto", "O que \"cliente\" quer dizer"]
rows = [
  ["Assinaturas", "assinante: plano e período"],
  ["Faturamento", "tomador: dados fiscais"],
  ["Cobrança", "devedor: atraso, contato, acordos"],
  ["Pagamentos", "pagador: cartão salvo (token)"],
]
```

## incidente-clientes.txt

{{quiz:c1-incident-1}}

# Valor sem identidade

- Entidade tem identidade que sobrevive à mudança dos atributos (o pedido 4512); objeto de valor é definido só pelos valores (Dinheiro, Email, Cpf), é imutável e dois iguais se trocam.
- Em Java 21, objeto de valor é um record com construtor compacto: valida e normaliza ao nascer, então valor inválido não existe e o equals vem de graça.
- Trocar String cpf por record Cpf tira validação espalhada e faz o compilador recusar um CEP onde se espera um CPF.

## ideia.md

```md
# Valor sem identidade
- **Entidade** tem identidade: o pedido 4512 segue sendo ele quando muda de endereço.
- **Objeto de valor** é só os seus valores: `Dinheiro`, `Email`. Imutável; dois iguais se trocam.
- Uma nota de R$ 20 vale qualquer outra. O seu carrinho é seu, mesmo trocando metade das compras.
- Em Java 21: **record com construtor compacto**. Valida ao nascer, e o `equals` vem de graça.
- `String cpf` em 40 métodos: valida aqui, esquece ali. O **CPF** (Cadastro de Pessoas Físicas) vira `record Cpf`, e o compilador recusa um **CEP** (Código de Endereçamento Postal) no lugar dele.
```

```panel
kind = "table"
title = "Os dois blocos"
header = ["", "Entidade", "Objeto de valor"]
rows = [
  ["Define", "identidade", "os valores"],
  ["Muda?", "sim", "não: troca por outro"],
  ["Igual quando", "mesmo id", "mesmo conteúdo"],
  ["Exemplos", "`Pedido`, `Usuario`", "`Dinheiro`, `Email`, `Cep`"],
]
```

## Valores.java

```java
import java.math.BigDecimal;
import java.math.RoundingMode;

public class Valores {
    record Email(String valor) {
        Email {
            if (!valor.matches("[^@]+@[^@]+\\..+"))
                throw new IllegalArgumentException(
                    "e-mail inválido: " + valor);
            valor = valor.toLowerCase();
        }
    }

    record Dinheiro(BigDecimal valor) {
        Dinheiro {
            if (valor.signum() < 0)
                throw new IllegalArgumentException(
                    "valor negativo");
            valor = valor.setScale(2,
                RoundingMode.HALF_EVEN);
        }
        static Dinheiro reais(String v) {
            return new Dinheiro(new BigDecimal(v));
        }
    }

    record Cpf(String valor) {
        Cpf {
            valor = valor.replaceAll("\\D", "");
            if (valor.length() != 11)
                throw new IllegalArgumentException(
                    "CPF inválido: " + valor);
        }
    }

    record Cep(String valor) {}

    static void cadastrar(Cpf cpf, Cep cep) {}
    // cadastrar(cep, cpf); -> não compila

    public static void main(String[] args) {
        System.out.println(new Email("Ana@Loja.com")
            .equals(new Email("ana@loja.com")));
        System.out.println(Dinheiro.reais("19.9")
            .equals(Dinheiro.reais("19.90")));
        System.out.println(Dinheiro.reais("19.9"));
        System.out.println(new Cpf("123.456.789-09"));
        try {
            new Email("bia@loja");
        } catch (IllegalArgumentException e) {
            System.out.println("recusado: "
                + e.getMessage());
        }
    }
}
```

```output
true
true
Dinheiro[valor=19.90]
Cpf[valor=12345678909]
recusado: e-mail inválido: bia@loja
```

```notes
6 = "Construtor compacto: roda antes de atribuir os campos. Dá para validar e reescrever o parâmetro."
19 = "`BigDecimal.equals` compara a escala: sem isto, 19.9 e 19.90 seriam diferentes."
39 = "Com `String, String`, a troca compilaria e o bug iria para produção."
```

```typescript name=valores.ts
class Email {
  readonly valor: string;
  constructor(valor: string) {
    if (!/^[^@]+@[^@]+\..+$/.test(valor))
      throw new RangeError(`e-mail inválido: ${valor}`);
    this.valor = valor.toLowerCase();
  }
  equals(outro: Email) { return this.valor === outro.valor; }
}

class Dinheiro {
  readonly centavos: number;
  private constructor(centavos: number) { this.centavos = centavos; }
  static reais(texto: string): Dinheiro {
    if (!/^\d+(\.\d{1,2})?$/.test(texto))
      throw new RangeError(`valor inválido: ${texto}`);
    return new Dinheiro(Math.round(Number(texto) * 100));
  }
  equals(outro: Dinheiro) { return this.centavos === outro.centavos; }
  toString() { return `R$ ${(this.centavos / 100).toFixed(2)}`; }
}

class Cpf {
  readonly #digitos: string;
  constructor(texto: string) {
    this.#digitos = texto.replace(/\D/g, "");
    if (this.#digitos.length !== 11)
      throw new RangeError(`CPF inválido: ${texto}`);
  }
  toString() { return this.#digitos; }
}

class Cep {
  readonly #texto: string;
  constructor(texto: string) { this.#texto = texto; }
  toString() { return this.#texto; }
}

function cadastrar(cpf: Cpf, cep: Cep) {}
// cadastrar(cep, cpf); -> não compila

console.log(new Email("Ana@Loja.com")
  .equals(new Email("ana@loja.com")));
console.log(Dinheiro.reais("19.9").equals(Dinheiro.reais("19.90")));
console.log(String(Dinheiro.reais("19.9")));
console.log(String(new Cpf("123.456.789-09")));
try {
  new Email("bia@loja");
} catch (erro) {
  console.log(`recusado: ${(erro as Error).message}`);
}
```

```output
true
true
R$ 19.90
12345678909
recusado: e-mail inválido: bia@loja
```

```notes
3 = "O construtor roda no nascimento: valida e normaliza antes de alguém ter o objeto."
17 = "Centavos inteiros: \"19.9\" e \"19.90\" viram 1990, então são iguais."
40 = "Com duas strings soltas, a troca compilaria e o bug iria para produção."
```

## armadilha.java

{{quiz:c2-trap-1}}

# O agregado guarda a regra

- Agregado é o grupo que muda junto para proteger uma invariante: a assinatura e os seus usuários, com no máximo N usuários.
- A raiz é a única porta: ninguém salva um filho direto, e existe um repositório por raiz, não por tabela.
- Contar e inserir por fora da raiz dá write skew: duas requisições leem 3, as duas gravam, e o plano de 4 fica com 5, sem erro no log.
- Com @Version na raiz, a segunda gravação perde (ObjectOptimisticLockingFailureException), recarrega, tenta de novo e a regra enxerga o estado novo.

## ideia.md

```md
# O agregado guarda a regra
- **Agregado**: o grupo que muda junto para proteger uma **invariante**. A assinatura e os seus usuários: no máximo N.
- No caixa rápido, "até 10 itens" se confere olhando o carrinho inteiro, não cada produto.
- A **raiz** é a única porta. Ninguém de fora segura um usuário da assinatura nem o salva direto.
- **Um repositório por raiz**, não por tabela: carrega e salva o agregado inteiro.
- Agregado não é entidade **JPA** (Jakarta Persistence API, API de Persistência Jakarta). O JPA deixa navegar e salvar qualquer coisa; o DDD pede limites.
```

```panel
kind = "flow"
title = "Direto na tabela, plano de 4"
caption = "Linhas diferentes: nada conflita no banco, nenhum erro no log. É **write skew**."
steps = [
  "Req A conta 3",
  "Req B conta 3",
  "A grava Davi",
  "B grava Eva",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## AgregadoAssinatura.java

```java
import java.util.*;

public class AgregadoAssinatura {
    record Email(String valor) {} // o do cap. 2

    static final class Usuario { // entidade
        final Email email;
        String nome; // muda e segue o mesmo
        Usuario(Email e, String n) {
            email = e; nome = n;
        }
    }

    static final class Assinatura { // a raiz
        final String id;
        final int limite;
        private final List<Usuario> usuarios =
            new ArrayList<>();
        long versao; // o repositório controla

        Assinatura(String id, int limite) {
            this.id = id; this.limite = limite;
        }

        void adicionarUsuario(Email e, String n) {
            if (usuarios.size() >= limite)
                throw new IllegalStateException(
                    "limite de " + limite
                    + " usuários atingido");
            usuarios.add(new Usuario(e, n));
        }

        Assinatura copia() { // "ler do banco"
            var c = new Assinatura(id, limite);
            c.usuarios.addAll(usuarios);
            c.versao = versao;
            return c;
        }
    }

    static final class Repositorio {
        final Map<String, Assinatura> banco =
            new HashMap<>();

        Assinatura buscar(String id) {
            return banco.get(id).copia();
        }

        void salvar(Assinatura a) {
            var atual = banco.get(a.id);
            if (atual != null
                    && atual.versao != a.versao)
                throw new IllegalStateException(
                    "conflito: lida na versão "
                    + a.versao + ", banco está na "
                    + atual.versao);
            a.versao++;
            banco.put(a.id, a.copia());
        }
    }

    static Email email(String n) {
        return new Email(n + "@loja.com");
    }

    public static void main(String[] args) {
        var repo = new Repositorio();
        var nova = new Assinatura("ass-1", 4);
        for (var n : List.of("ana", "bia", "caio"))
            nova.adicionarUsuario(email(n), n);
        repo.salvar(nova);
        System.out.println("3 usuários, versão "
            + nova.versao);

        var req1 = repo.buscar("ass-1");
        var req2 = repo.buscar("ass-1");
        req1.adicionarUsuario(email("davi"), "Davi");
        req2.adicionarUsuario(email("eva"), "Eva");
        repo.salvar(req1);
        System.out.println("req1 salva → versão "
            + req1.versao);
        try {
            repo.salvar(req2);
        } catch (IllegalStateException e) {
            System.out.println("req2 recusada → "
                + e.getMessage());
        }
        var retry = repo.buscar("ass-1");
        try {
            retry.adicionarUsuario(
                email("eva"), "Eva");
        } catch (IllegalStateException e) {
            System.out.println("req2 recarrega"
                + " (versão " + retry.versao + ") → "
                + e.getMessage());
        }
    }
}
```

```output
3 usuários, versão 1
req1 salva → versão 2
req2 recusada → conflito: lida na versão 1, banco está na 2
req2 recarrega (versão 2) → limite de 4 usuários atingido
```

```notes
25 = "A regra só pode morar aqui: só a raiz vê todos os usuários."
51 = "É o `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas atualizadas = conflito."
```

```typescript name=agregado-assinatura.ts
type Usuario = { email: string; nome: string }; // entidade

class Assinatura { // a raiz
  readonly id: string;
  readonly limite: number;
  #usuarios: Usuario[] = [];
  versao = 0; // o repositório controla

  constructor(id: string, limite: number) {
    this.id = id;
    this.limite = limite;
  }

  adicionarUsuario(email: string, nome: string) {
    if (this.#usuarios.length >= this.limite)
      throw new Error(`limite de ${this.limite} usuários atingido`);
    this.#usuarios.push({ email, nome });
  }

  copia(): Assinatura { // "ler do banco"
    const c = new Assinatura(this.id, this.limite);
    c.#usuarios = [...this.#usuarios];
    c.versao = this.versao;
    return c;
  }
}

class Repositorio {
  #banco = new Map<string, Assinatura>();

  buscar(id: string): Assinatura {
    return this.#banco.get(id)!.copia();
  }

  salvar(a: Assinatura) {
    const atual = this.#banco.get(a.id);
    if (atual && atual.versao !== a.versao)
      throw new Error(`conflito: lida na versão ${a.versao}`
        + `, banco está na ${atual.versao}`);
    a.versao++;
    this.#banco.set(a.id, a.copia());
  }
}

const email = (n: string) => `${n}@loja.com`;
const motivo = (e: unknown) => (e as Error).message;

const repo = new Repositorio();
const nova = new Assinatura("ass-1", 4);
for (const n of ["ana", "bia", "caio"])
  nova.adicionarUsuario(email(n), n);
repo.salvar(nova);
console.log(`3 usuários, versão ${nova.versao}`);

const req1 = repo.buscar("ass-1");
const req2 = repo.buscar("ass-1");
req1.adicionarUsuario(email("davi"), "Davi");
req2.adicionarUsuario(email("eva"), "Eva");
repo.salvar(req1);
console.log(`req1 salva → versão ${req1.versao}`);
try {
  repo.salvar(req2);
} catch (e) {
  console.log(`req2 recusada → ${motivo(e)}`);
}
const retry = repo.buscar("ass-1");
try {
  retry.adicionarUsuario(email("eva"), "Eva");
} catch (e) {
  console.log("req2 recarrega "
    + `(versão ${retry.versao}) → ${motivo(e)}`);
}
```

```output
3 usuários, versão 1
req1 salva → versão 2
req2 recusada → conflito: lida na versão 1, banco está na 2
req2 recarrega (versão 2) → limite de 4 usuários atingido
```

```notes
15 = "A regra só pode morar aqui: só a raiz vê todos os usuários."
37 = "É o `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas atualizadas = conflito."
```

```panel
kind = "list"
track = "java"
title = "No Spring Boot"
items = [
  "`@Version` na raiz.",
  "Filhos com `@OneToMany(cascade = ALL, orphanRemoval = true)`.",
  "Sem `UsuarioDaAssinaturaRepository`.",
  "O conflito chega como `ObjectOptimisticLockingFailureException`: recarregue e tente de novo.",
  "Editar campo de um filho existente não sobe a versão da raiz: use `OPTIMISTIC_FORCE_INCREMENT`.",
]
```

```panel
kind = "list"
track = "js-ts"
title = "Em TypeScript com SQL"
items = [
  "Uma coluna `versao` na tabela da raiz.",
  "Salve com `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas é conflito; repita.",
  "O repositório da raiz grava os filhos.",
  "Mudar um filho também sobe a versão.",
]
```

# Fronteiras: id, evento e tradutor

- Outro agregado eu referencio por id (Long clienteId), não por @ManyToOne: deixa claro que mudá-lo é outra transação e não puxa meio banco por lazy loading.
- Uma transação muda um agregado; o resto reage a um evento de domínio (FaturaFechada), cada um em transação própria, com consistência eventual combinada com o negócio.
- A camada anticorrupção traduz o modelo de fora (gateway, legado) para a minha língua num lugar só; sem ela, eu viro conformista sem ter escolhido.

## ideia.md

```md
# Fronteiras: id, evento e tradutor
- Outro agregado, **só pelo id**: `Long clienteId`, não `@ManyToOne Cliente`.
- **Uma transação muda um agregado.** O resto muda depois, cada um na sua.
- Quem avisa é o **evento de domínio**, no passado: `FaturaFechada`.
- A demora entre os dois é **consistência eventual**, combinada com o negócio.
- **Conformista**: adoto o modelo de fora como ele vem.
- **Camada anticorrupção**: um tradutor na fronteira põe o modelo de fora na minha língua, num lugar só.
```

```notes
4 = "No Spring Data, `AbstractAggregateRoot.registerEvent` publica no `save()`, em memória e dentro da transação. Só o `@TransactionalEventListener` espera o commit."
```

```panel
kind = "flow"
title = "Mapa de contextos da cobrança"
steps = [
  "Assinaturas",
  "Faturamento",
  "Cobrança",
  "Pagamentos",
]
```

## incidente-fechamento.log

{{quiz:c4-incident-1}}

## CamadaAnticorrupcao.java

```java
import java.math.BigDecimal;
import java.util.List;

public class CamadaAnticorrupcao {
    // modelo do gateway: não controlamos
    record GatewayCharge(String charge_id,
        long amount_cents, String status,
        String decline_code) {}

    // a nossa língua, no contexto de Pagamentos
    enum Situacao {
        APROVADO, RECUSADO_SEM_SALDO, RECUSADO_OUTRO
    }
    record Pagamento(String idExterno,
        BigDecimal valor, Situacao situacao) {}

    // o único lugar que conhece o gateway
    static Pagamento traduzir(GatewayCharge c) {
        Situacao s = switch (c.status()) {
            case "succeeded", "captured" ->
                Situacao.APROVADO;
            case "declined" -> "insufficient_funds"
                    .equals(c.decline_code())
                ? Situacao.RECUSADO_SEM_SALDO
                : Situacao.RECUSADO_OUTRO;
            default -> throw
                new IllegalArgumentException(
                "status desconhecido: " + c.status());
        };
        var valor = BigDecimal.valueOf(
            c.amount_cents(), 2);
        return new Pagamento(c.charge_id(), valor, s);
    }

    public static void main(String[] args) {
        var respostas = List.of(
            new GatewayCharge("ch_1", 18000,
                "succeeded", null),
            new GatewayCharge("ch_2", 18000,
                "captured", null),
            new GatewayCharge("ch_3", 4990,
                "declined", "insufficient_funds"),
            new GatewayCharge("ch_4", 100,
                "chargeback_opened", null));
        for (var c : respostas) {
            try {
                var p = traduzir(c);
                System.out.println(c.status()
                    + " → " + p.situacao()
                    + " R$ " + p.valor());
            } catch (IllegalArgumentException e) {
                System.out.println("barrado: "
                    + e.getMessage());
            }
        }
    }
}
```

```output
succeeded → APROVADO R$ 180.00
captured → APROVADO R$ 180.00
declined → RECUSADO_SEM_SALDO R$ 49.90
barrado: status desconhecido: chargeback_opened
```

```notes
20 = "Duas versões da API do gateway, um conceito nosso."
26 = "Novidade de fora é barrada aqui, não vaza para o domínio."
30 = "Centavos viram `BigDecimal` com 2 casas: `amount_cents` não passa da fronteira."
```

```typescript name=camada-anticorrupcao.ts
// modelo do gateway: não controlamos
type GatewayCharge = { charge_id: string;
  amount_cents: number; status: string;
  decline_code?: string };

// a nossa língua, no contexto de Pagamentos
type Situacao =
  "APROVADO" | "RECUSADO_SEM_SALDO" | "RECUSADO_OUTRO";
type Pagamento =
  { idExterno: string; centavos: number; situacao: Situacao };

function situacaoDe(c: GatewayCharge): Situacao {
  switch (c.status) {
    case "succeeded":
    case "captured":
      return "APROVADO";
    case "declined":
      return c.decline_code === "insufficient_funds"
        ? "RECUSADO_SEM_SALDO"
        : "RECUSADO_OUTRO";
    default:
      throw new Error(`status desconhecido: ${c.status}`);
  }
}

// o único lugar que conhece o gateway
const traduzir = (c: GatewayCharge): Pagamento => ({
  idExterno: c.charge_id,
  centavos: c.amount_cents,
  situacao: situacaoDe(c),
});

const respostas: GatewayCharge[] = [
  { charge_id: "ch_1", amount_cents: 18_000,
    status: "succeeded" },
  { charge_id: "ch_2", amount_cents: 18_000,
    status: "captured" },
  { charge_id: "ch_3", amount_cents: 4_990,
    status: "declined", decline_code: "insufficient_funds" },
  { charge_id: "ch_4", amount_cents: 100,
    status: "chargeback_opened" },
];

for (const c of respostas) {
  try {
    const p = traduzir(c);
    console.log(`${c.status} → ${p.situacao}`
      + ` R$ ${(p.centavos / 100).toFixed(2)}`);
  } catch (e) {
    console.log(`barrado: ${(e as Error).message}`);
  }
}
```

```output
succeeded → APROVADO R$ 180.00
captured → APROVADO R$ 180.00
declined → RECUSADO_SEM_SALDO R$ 49.90
barrado: status desconhecido: chargeback_opened
```

```notes
15 = "Duas versões da API do gateway, um conceito nosso."
22 = "Novidade de fora é barrada aqui, não vaza para o domínio."
29 = "O nome do gateway para aqui: `amount_cents` não passa da fronteira."
```

# A regra que não é de ninguém: serviço de domínio

- Um serviço de domínio guarda uma regra que precisa de vários objetos e não cabe em nenhuma raiz; ele não tem estado.
- O serviço de aplicação só carrega, chama, salva e abre a transação; a decisão fica no domínio.
- Um serviço não torna a regra imediata: pedidos concorrentes ainda precisam de um agregado ou de uma trava.

## ideia.md

```md
# Um juiz para dois times
A regra "quem pode transferir para quem" não é de nenhuma carteira, então um juiz a guarda.
- **Serviço de domínio**: sem estado, com nome do negócio (`PoliticaDeTransferencia`).
- **Serviço de aplicação**: `@Transactional`, repositórios, eventos. Sem `if` de negócio.
- Limite de crédito entre contas: o serviço recebe os totais e **decide**; o agregado `LinhaDeCredito` ainda protege gastos simultâneos.
- Tente antes a raiz ou um objeto de valor: serviço para tudo deixa as entidades vazias.
```

```panel
kind = "table"
title = "Qual serviço?"
header = ["", "Domínio", "Aplicação"]
rows = [
  ["Decide regra de negócio", "sim", "não"],
  ["Abre a transação", "não", "sim"],
  ["Guarda estado", "não", "não"],
]
```

## RegraTransferencia.java

```java
public class RegraTransferencia {
    record Conta(String dono, int saldo) {}

    // serviço de domínio: regra, sem estado
    static class PoliticaDeTransferencia {
        String avaliar(Conta de, Conta para, int valor) {
            if (de.dono().equals(para.dono()))
                return "mesmo dono";
            if (de.saldo() < valor)
                return "saldo insuficiente";
            return "permitida";
        }
    }

    public static void main(String[] args) {
        var politica = new PoliticaDeTransferencia();
        var ana = new Conta("ana", 5000);
        var bia = new Conta("bia", 100);
        System.out.println(
            politica.avaliar(ana, bia, 3000));
        System.out.println(
            politica.avaliar(bia, ana, 3000));
    }
}
```

```output
permitida
saldo insuficiente
```

```notes
6 = "Sem campo: a mesma instância atende todos os pedidos."
```

```typescript name=regra-transferencia.ts
type Conta = { dono: string; saldo: number };
type Parecer =
  "permitida" | "mesmo dono" | "saldo insuficiente";

// serviço de domínio: regra, sem estado
function politicaDeTransferencia(de: Conta, para: Conta,
    valor: number): Parecer {
  if (de.dono === para.dono) return "mesmo dono";
  if (de.saldo < valor) return "saldo insuficiente";
  return "permitida";
}

const ana: Conta = { dono: "ana", saldo: 5000 };
const bia: Conta = { dono: "bia", saldo: 100 };
console.log(politicaDeTransferencia(ana, bia, 3000));
console.log(politicaDeTransferencia(bia, ana, 3000));
```

```output
permitida
saldo insuficiente
```

```notes
6 = "Sem estado: uma função simples, a mesma atende todos os pedidos."
```

## armadilha-servico.java

{{quiz:c5-trap-1}}

# Um repositório por agregado

- Existe um repositório para cada raiz, nunca para cada tabela; ele carrega e salva o agregado inteiro.
- No JPA, cascade e orphanRemoval ficam dentro do agregado; entre agregados só existe o id.
- Lazy com a sessão fechada falha (o `open-in-view` esconde isso em requisições web): busque o que a raiz precisa ao carregar.

## ideia.md

```md
# A pasta inteira, não folhas soltas
O arquivo entrega a pasta completa e a recebe completa.
- `PedidoRepository` sim; `ItemDoPedidoRepository` não: item salvo sozinho pula as regras da raiz.
- Dentro: `cascade = ALL` e `orphanRemoval = true`, então tirar da lista apaga a linha.
- Entre agregados: nunca faça cascade para outra raiz; apagar levaria dados alheios.
- `LazyInitializationException`: a sessão fechou. Use `join fetch` ou um entity graph.
- Relatório não pede repositório por tabela: consulte um modelo de leitura.
```

```panel
kind = "table"
title = "Cascade por fronteira"
header = ["Relação", "Mapeamento"]
rows = [
  ["raiz e seus filhos", "cascade ALL, orphanRemoval"],
  ["para outra raiz", "um id, sem cascade"],
]
```

## AgregadoInteiro.java

```java
import java.util.*;

public class AgregadoInteiro {
    static class Lista {
        final String id;
        final List<String> faixas;

        Lista(String id, List<String> faixas) {
            this.id = id;
            this.faixas = new ArrayList<>(faixas);
        }
    }

    // um repositório da raiz; nenhum das faixas
    static class Listas {
        Map<String, List<String>> linhas =
            new HashMap<>();

        void salvar(Lista l) {
            linhas.put(l.id, List.copyOf(l.faixas));
        }

        Lista porId(String id) {
            return new Lista(id, linhas.get(id));
        }
    }

    public static void main(String[] args) {
        var repo = new Listas();
        repo.salvar(new Lista("p1",
            List.of("intro", "solo", "outro")));
        var lida = repo.porId("p1");
        lida.faixas.remove("solo");
        System.out.println("antes de salvar:  "
            + repo.porId("p1").faixas);
        repo.salvar(lida);
        System.out.println("depois de salvar: "
            + repo.porId("p1").faixas);
    }
}
```

```output
antes de salvar:  [intro, solo, outro]
depois de salvar: [intro, outro]
```

```notes
14 = "O repositório fala em listas, nunca em faixas soltas."
```

```typescript name=agregado-inteiro.ts
class Lista {
  readonly id: string;
  readonly faixas: string[];

  constructor(id: string, faixas: readonly string[]) {
    this.id = id;
    this.faixas = [...faixas];
  }
}

// um repositório da raiz; nenhum das faixas
class Listas {
  #linhas = new Map<string, readonly string[]>();

  salvar(l: Lista) {
    this.#linhas.set(l.id, [...l.faixas]);
  }

  porId(id: string): Lista {
    return new Lista(id, this.#linhas.get(id)!);
  }
}

const repo = new Listas();
repo.salvar(new Lista("p1", ["intro", "solo", "outro"]));
const lida = repo.porId("p1");
lida.faixas.splice(lida.faixas.indexOf("solo"), 1);
const ver = () => `[${repo.porId("p1").faixas.join(", ")}]`;
console.log(`antes de salvar:  ${ver()}`);
repo.salvar(lida);
console.log(`depois de salvar: ${ver()}`);
```

```output
antes de salvar:  [intro, solo, outro]
depois de salvar: [intro, outro]
```

```notes
15 = "O repositório fala em listas, nunca em faixas soltas."
```

## incidente-cascade.log

{{quiz:c6-incident-1}}

# Nascer válido: fábricas

- Uma fábrica cria o agregado inteiro num passo, para as invariantes valerem desde o nascimento.
- Um método na raiz serve quando ela é dona do contexto; uma fábrica separada, quando criar exige outros objetos ou escolhas.
- A criação valida as regras de hoje e gera eventos; a reconstituição só remonta o que está gravado.

## ideia.md

```md
# Certidão de nascimento sai uma vez
Mostrar a certidão de novo não é um novo nascimento.
- `new Pedido()` mais cinco setters deixa um pedido pela metade que alguém pode salvar.
- **Método de fábrica na raiz**: `leilao.darLance(...)` cria o lance com as regras do leilão.
- **Fábrica separada**: muitos colaboradores, ou vários tipos a escolher.
- **Reconstituição** (do banco) não pode gerar evento de "criado" nem aplicar o limite de hoje a registro antigo.
```

```panel
kind = "table"
title = "Criar ou restaurar"
header = ["", "Criar", "Restaurar"]
rows = [
  ["Valida as regras de hoje", "sim", "não"],
  ["Gera evento", "sim", "não"],
]
```

## NascerECarregar.java

```java
import java.util.*;

public class NascerECarregar {
    static class Emprestimo {
        final String livro;
        final int dias;
        final List<String> eventos = new ArrayList<>();

        private Emprestimo(String livro, int dias) {
            this.livro = livro;
            this.dias = dias;
        }

        // criação: valida as regras de hoje
        static Emprestimo abrir(String livro, int dias) {
            if (dias > 14)
                throw new IllegalArgumentException(
                    "no máximo 14 dias");
            var novo = new Emprestimo(livro, dias);
            novo.eventos.add("EmprestimoAberto");
            return novo;
        }

        // reconstituição: isso já aconteceu
        static Emprestimo restaurar(String livro, int dias) {
            return new Emprestimo(livro, dias);
        }
    }

    public static void main(String[] args) {
        var out = System.out;
        out.println("novo: "
            + Emprestimo.abrir("Duna", 7).eventos);
        out.println("carregado: "
            + Emprestimo.restaurar("Duna", 30).eventos);
        try {
            Emprestimo.abrir("Duna", 30);
        } catch (IllegalArgumentException e) {
            out.println("recusado: " + e.getMessage());
        }
    }
}
```

```output
novo: [EmprestimoAberto]
carregado: []
recusado: no máximo 14 dias
```

```notes
15 = "Único jeito de criar um empréstimo: valida e registra o evento."
25 = "Sem validar, sem evento: o empréstimo já existe."
```

```typescript name=nascer-e-carregar.ts
class Emprestimo {
  readonly livro: string;
  readonly dias: number;
  readonly eventos: string[] = [];

  private constructor(livro: string, dias: number) {
    this.livro = livro;
    this.dias = dias;
  }

  // criação: valida as regras de hoje
  static abrir(livro: string, dias: number): Emprestimo {
    if (dias > 14) throw new RangeError("no máximo 14 dias");
    const novo = new Emprestimo(livro, dias);
    novo.eventos.push("EmprestimoAberto");
    return novo;
  }

  // reconstituição: isso já aconteceu
  static restaurar(livro: string, dias: number): Emprestimo {
    return new Emprestimo(livro, dias);
  }
}

const ver = (e: Emprestimo) => `[${e.eventos.join(", ")}]`;
console.log(`novo: ${ver(Emprestimo.abrir("Duna", 7))}`);
console.log(`carregado: ${ver(Emprestimo.restaurar("Duna", 30))}`);
try {
  Emprestimo.abrir("Duna", 30);
} catch (e) {
  console.log(`recusado: ${(e as Error).message}`);
}
```

```output
novo: [EmprestimoAberto]
carregado: []
recusado: no máximo 14 dias
```

```notes
12 = "Único jeito de criar um empréstimo: valida e registra o evento."
20 = "Sem validar, sem evento: o empréstimo já existe."
```

## armadilha-fabrica.java

{{quiz:c7-trap-1}}

# Mais fundo: o que o entrevistador cava

- Regra que atravessa agregados não cabe numa raiz: e-mail único vira UNIQUE no banco traduzido para erro de domínio, ou um agregado de reserva com o e-mail como id.
- Antes de decidir, pergunto ao negócio quão imediata a regra é: limite que nunca pode estourar vira agregado próprio (e ponto de disputa); estouro curto aceitável vira detecção por evento.
- Agregado grande demais aparece como taxa alta de ObjectOptimisticLockingFailureException entre pedidos sem relação: quebro em pequenos e meço antes e depois.
- Evento de domínio é interno; evento de integração é contrato. Publicar para fora pelo AbstractAggregateRoot sozinho é escrita dupla: uso outbox ou o registro do Spring Modulith (já visto em Entrega garantida).
- Contextos se descobrem com quem conhece o negócio (Event Storming), não pelo esquema do banco; a outro time ofereço API ou eventos publicados, nunca as minhas tabelas.

## incidente-empresa.log

{{quiz:c5-incident-1}}

## regras-entre-agregados.md

```md
# Regra que nenhuma raiz enxerga
- **E-mail único**: cada usuário é um agregado. Consultar antes de inserir é o write skew do cap. 3.
- Saída pragmática: `UNIQUE` no banco, com a violação traduzida para "e-mail já cadastrado".
- No modelo: um **agregado de reserva**, com o e-mail como id, gravado na mesma transação do usuário.
- **Crédito somado de 200 contas**: pergunto ao negócio de quem é a regra, e em quanto tempo.
```

```panel
kind = "table"
title = "Limite de crédito"
header = ["A regra é", "Modelo"]
rows = [
  ["imediata", "agregado `LinhaDeCredito` reserva antes de cada gasto; vira ponto de disputa"],
  ["aceita estouro curto", "contas livres; um processo lê os eventos, detecta e bloqueia"],
]
```

```panel
kind = "text"
title = "Achar os contextos num monólito"
lines = [
  "O código e as tabelas mostram como o sistema foi escrito, não onde o negócio se divide.",
  "**Event Storming**: os especialistas do negócio colam os eventos numa parede, em ordem. A fronteira aparece onde a mesma palavra muda de sentido.",
]
```

## ReservaDeEmail.java

```java
import java.util.*;

public class ReservaDeEmail {
    public static void main(String[] args) {
        String email = "ana@loja.com";

        // consultar antes: tabela sem UNIQUE
        List<String> usuarios = new ArrayList<>();
        boolean livreA = !usuarios.contains(email);
        boolean livreB = !usuarios.contains(email);
        if (livreA) usuarios.add(email); // req A
        if (livreB) usuarios.add(email); // req B
        System.out.println("consulta antes: "
            + usuarios);

        // chave única: o e-mail é a identidade
        Map<String, String> reservas =
            new HashMap<>();
        for (var req : List.of("req A", "req B")) {
            var dono = reservas.putIfAbsent(email, req);
            System.out.println(req + " → "
                + (dono == null ? "reservou"
                : "já cadastrado por " + dono));
        }
    }
}
```

```output
consulta antes: [ana@loja.com, ana@loja.com]
req A → reservou
req B → já cadastrado por req A
```

```notes
20 = "É o papel do UNIQUE: a colisão acontece na gravação, não na consulta."
```

```typescript name=reserva-de-email.ts
import { setImmediate as proximaVolta } from "node:timers/promises";

const email = "ana@loja.com";

// consultar antes: tabela sem UNIQUE
const usuarios: string[] = [];
async function cadastrar(endereco: string) {
  const livre = !usuarios.includes(endereco);
  await proximaVolta(); // o outro pedido roda aqui
  if (livre) usuarios.push(endereco);
}
await Promise.all([cadastrar(email), cadastrar(email)]);
console.log(`consulta antes: [${usuarios.join(", ")}]`);

// chave única: o e-mail é a identidade
const reservas = new Map<string, string>();
function reservar(endereco: string, pedido: string) {
  const dono = reservas.get(endereco);
  if (dono) return `já cadastrado por ${dono}`;
  reservas.set(endereco, pedido);
  return "reservou";
}
for (const pedido of ["req A", "req B"])
  console.log(`${pedido} → ${reservar(email, pedido)}`);
```

```output
consulta antes: [ana@loja.com, ana@loja.com]
req A → reservou
req B → já cadastrado por req A
```

```notes
18 = "Sem await entre o get e o set, nenhum outro pedido entra no meio: faz o papel do UNIQUE, que recusa na gravação."
```

## evento-para-fora.md

```md
# Do evento de domínio ao outro serviço
- **Evento de domínio** usa o modelo interno e muda com ele. **Evento de integração** é contrato: esquema, versão, consumidores que não controlo.
- O `AbstractAggregateRoot` publica em memória no `save()`. Antes do commit, pode sair evento de rollback; depois, um crash perde o evento.
- Saída: outbox na mesma transação, ou o registro de publicação do Spring Modulith. Detalhes em Entrega garantida.
- "Deixa a gente ler suas tabelas?" Não: **serviço aberto com linguagem publicada**, uma API ou eventos com esquema documentado.
```

```panel
kind = "flow"
title = "Com outbox"
steps = [
  "save()",
  "listener grava outbox",
  "commit",
  "publicador lê outbox",
]
```
