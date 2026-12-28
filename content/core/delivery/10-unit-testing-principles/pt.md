+++
title = "Princípios de teste unitário"
npc = "Mestra Zuleica Aferição"
hello = [
  "Balança que mente, eu lacro. Balança que quebra toda vez que alguém troca a caixa, eu lacro também.",
  "Teste é a balança do código: tem que acusar o peso errado e nunca reclamar da caixa.",
]
after = "Comportamento na balança, detalhe de fora. Dublê na fronteira, o resto de verdade."

[techniques.resist-refactoring]
name = "Resistência a refatoração não se troca"
desc = "Proteção e velocidade se equilibram uma contra a outra, teste a teste. Resistência a refatoração não: um teste ou dá alarme falso ou não dá, e não deve dar."

[techniques.assert-observable-behavior]
name = "Verifique o que o cliente vê"
desc = "O teste confere o resultado ou o estado que um cliente do código pode observar, pela porta que o cliente usa, nunca os passos que o código dá por dentro."

[techniques.mock-the-unmanaged-edge]
name = "Mock só na borda não gerenciada"
desc = "O mock substitui uma dependência cujos efeitos outros sistemas veem, na borda da aplicação. O banco que só a aplicação usa fica de verdade."

[techniques.functional-core]
name = "Núcleo funcional, casca fina"
desc = "As decisões ficam em código puro, testado pela saída; uma casca fina lê, chama o núcleo e grava. A casca ganha poucos testes de integração e nenhuma regra."

[techniques.schema-from-migrations]
name = "Esquema do teste vem das migrações"
desc = "O teste de integração monta o banco rodando as mesmas migrações da produção, nunca a partir do modelo nem de um script feito à mão."

[[further_reading]]
title = "Unit Testing Principles, Practices, and Patterns"
author = "Vladimir Khorikov"
chapter = "capítulos 4-7 e 11"
+++

# Quatro marcas na balança

- Um bom teste tem quatro propriedades: proteção contra regressões, resistência a refatoração, feedback rápido e manutenibilidade.
- Pense nelas como um produto: o teste que zera uma delas não vale nada, por melhores que sejam as outras.
- Proteção e velocidade se equilibram teste a teste. A resistência a refatoração nunca é abandonada.
- Isto aprofunda o mestre de testes, que separou os testes por camada.

## idea.md

```md
# Quatro marcas na balança
- **Proteção contra regressões**: quanto código o teste executa, e quanto esse código importa. Um bug que ele pegaria.
- **Resistência a refatoração**: o teste continua verde quando o comportamento é o mesmo e só a forma do código mudou. Vermelho aí é um **falso positivo**.
- **Feedback rápido**: com que rapidez a resposta chega.
- **Manutenibilidade**: quão fácil é ler o teste e executá-lo: poucas linhas, poucos processos externos para subir.
- Um **falso negativo** é um verde com bug dentro (proteção). Um falso positivo é um vermelho sem bug (resistência).
- Proteção e velocidade puxam em sentidos opostos: o teste ponta a ponta protege mais e responde por último.
- Resistência depende do que o teste está amarrado, não do tamanho dele. Cada alarme falso ensina o time a desconfiar do vermelho, então ela nunca se troca.
```

```panel
kind = "table"
title = "Qual marca falta"
header = ["Tipo de teste", "Proteção", "Resistência", "Feedback"]
rows = [
  ["Ponta a ponta", "alta", "alta", "lento"],
  ["Teste de um getter", "baixa", "alta", "rápido"],
  ["Teste amarrado ao interior", "alta", "baixa", "rápido"],
]
```

## incident-pipeline.log

{{quiz:c1-incident-1}}

# O que o cliente vê

- Comportamento observável é uma operação pública ou um estado que ajuda um cliente a atingir um dos seus objetivos. O resto é detalhe de implementação.
- O teste amarrado a um detalhe é frágil: fica vermelho depois de uma refatoração que não mudou comportamento.
- Eu testo pela porta que o cliente usa.
- Um método privado é coberto pelo comportamento público que precisa dele.

## idea.md

```md
# O que o cliente vê
- **Comportamento observável**: uma operação pública, ou um estado, que ajuda um cliente a atingir um dos seus objetivos. O resto é **detalhe de implementação**.
- O teste amarrado a um detalhe é **frágil**: fica vermelho quando o código é reescrito e o comportamento não.
- Teste pela mesma porta que o cliente usa. Não leia campos privados, não chame métodos privados, não conte quantas vezes um auxiliar interno rodou.
- Uma API **vazada** obriga o cliente a executar os passos em ordem, como `setDiscount` e depois `recalculate`. Faça uma operação só, que guarda a regra por dentro, e o teste chama o que o cliente chama.
- Um método privado é coberto pelo comportamento público que o usa. Se ele parece pedir testes próprios, guarda uma regra que merece classe própria com API pública.
```

## Fragile.java

```java
import java.util.*;

public class Fragile {
    interface Cart {
        void add(String sku, int cents);
        int total();
        int recalcs();
    }

    // versão 1: guarda a lista e conta os próprios recálculos
    static class CartV1 implements Cart {
        List<Integer> prices = new ArrayList<>();
        int recalcs = 0;
        public void add(String sku, int cents) {
            prices.add(cents);
            recalcs++;
        }
        public int total() {
            int t = 0;
            for (int p : prices) t += p;
            return t;
        }
        public int recalcs() { return recalcs; }
    }

    // versão 2: refatorada para uma soma corrente; mesmo comportamento
    static class CartV2 implements Cart {
        int sum = 0;
        public void add(String sku, int cents) { sum += cents; }
        public int total() { return sum; }
        public int recalcs() { return 0; }
    }

    static void same(Object expected, Object v) {
        if (!Objects.equals(expected, v))
            throw new AssertionError("expected "
                + expected + ", got " + v);
    }
    static String run(Runnable r) {
        try {
            r.run();
            return "ok";
        } catch (AssertionError e) {
            return "FAIL: " + e.getMessage();
        }
    }
    static void check(String label, Cart c) {
        c.add("tea", 300);
        c.add("jam", 200);
        // observável: o que o cliente do carrinho enxerga
        String behavior = run(() -> same(500, c.total()));
        // interno: quantas vezes o código recalculou
        String internals = run(() -> same(2, c.recalcs()));
        System.out.println(label + " behavior: " + behavior);
        System.out.println(label + " internals: " + internals);
    }

    public static void main(String[] a) {
        check("v1", new CartV1());
        check("v2", new CartV2());
    }
}
```

```output
v1 behavior: ok
v1 internals: ok
v2 behavior: ok
v2 internals: FAIL: expected 2, got 0
```

```notes
51 = "As duas versões dão 500: o cliente vê a mesma coisa."
53 = "A versão 2 nunca recalcula, e ninguém de fora notaria. O teste notou."
```

```python name=fragil.py
from collections.abc import Callable
from typing import Protocol


class Carrinho(Protocol):
    def adicionar(self, sku: str, centavos: int) -> None: ...
    def total(self) -> int: ...
    def recalculos(self) -> int: ...


# versão 1: guarda a lista e conta os próprios recálculos
class CarrinhoV1:
    def __init__(self) -> None:
        self.precos: list[int] = []
        self.contagem = 0

    def adicionar(self, sku: str, centavos: int) -> None:
        self.precos.append(centavos)
        self.contagem += 1

    def total(self) -> int:
        return sum(self.precos)

    def recalculos(self) -> int:
        return self.contagem


# versão 2: refatorada para uma soma corrente; mesmo comportamento
class CarrinhoV2:
    def __init__(self) -> None:
        self.corrente = 0

    def adicionar(self, sku: str, centavos: int) -> None:
        self.corrente += centavos

    def total(self) -> int:
        return self.corrente

    def recalculos(self) -> int:
        return 0


def igual(esperado: object, obtido: object) -> None:
    assert obtido == esperado, f"esperado {esperado}, veio {obtido}"


def rodar(teste: Callable[[], None]) -> str:
    try:
        teste()
        return "ok"
    except AssertionError as erro:
        return f"FALHOU: {erro}"


def conferir(rotulo: str, carrinho: Carrinho) -> None:
    carrinho.adicionar("chá", 300)
    carrinho.adicionar("geleia", 200)
    # observável: o que o cliente do carrinho enxerga
    comportamento = rodar(lambda: igual(500, carrinho.total()))
    # interno: quantas vezes o código recalculou
    interno = rodar(lambda: igual(2, carrinho.recalculos()))
    print(f"{rotulo} comportamento: {comportamento}")
    print(f"{rotulo} interno: {interno}")


conferir("v1", CarrinhoV1())
conferir("v2", CarrinhoV2())
```

```output
v1 comportamento: ok
v1 interno: ok
v2 comportamento: ok
v2 interno: FALHOU: esperado 2, veio 0
```

```notes
59 = "As duas versões dão 500: o cliente vê a mesma coisa."
61 = "A versão 2 nunca recalcula, e ninguém de fora notaria. O teste notou."
```

## trap-internals.java

{{quiz:c2-trap-1}}

## incident-rename.log

{{quiz:c2-incident-1}}

# Dublês e onde pô-los

- A escola clássica isola os testes entre si; a de Londres isola cada classe com mocks.
- O stub alimenta o código e nunca é verificado. O mock registra um comando de saída, e conferi-lo é o próprio teste.
- A gerenciada fica de verdade. A não gerenciada leva mock, na borda.

## idea.md

```md
# Duas escolas, dois tipos de dublê
- **Clássica**: uma unidade é uma unidade de comportamento. Os testes são isolados entre si: só se substituem as dependências que eles compartilham.
- **Londres**: uma unidade é uma classe. Todo colaborador, exceto valores simples, vira mock.
- Os testes de Londres sabem quem chama quem e quebram quando as classes são remodeladas. Os clássicos sabem o resultado.
- **Stub**: dá ao código a sua entrada, uma consulta de entrada. Nunca é verificado. **Mock**: registra um comando de saída, como uma mensagem enviada; conferi-lo é a asserção.
- **Dependência gerenciada**: fora do processo, mas só a minha aplicação a vê, como o banco próprio. Mantenha de verdade.
- **Dependência não gerenciada**: outros sistemas veem o efeito, como um servidor SMTP ou um barramento. Faça mock dela, só na borda, conferindo a mensagem exata: é um contrato que outros leem.
```

## Boundary.java

```java
import java.util.*;

public class Boundary {
    interface Mailer { void send(String to, String body); }
    interface Prices { int of(String sku); }

    // o banco da própria aplicação: gerenciado, só nós o usamos
    static class Store { List<String> orders = new ArrayList<>(); }

    // o mundo de fora vê estas mensagens: não gerenciado
    static class SpyMailer implements Mailer {
        List<String> sent = new ArrayList<>();
        public void send(String to, String body) {
            sent.add(to + "|" + body);
        }
    }

    // uma consulta: o teste só a alimenta e nunca a conta
    static class CountingPrices implements Prices {
        int calls = 0;
        public int of(String sku) { calls++; return 300; }
    }

    static class Checkout {
        Store store; Mailer mailer; Prices prices;
        Checkout(Store s, Mailer m, Prices p) {
            store = s; mailer = m; prices = p;
        }
        int place(String who, String sku, int qty) {
            int total = 0;
            for (int i = 0; i < qty; i++) total += prices.of(sku);
            store.orders.add(who + ":" + total);
            mailer.send(who, "total " + total);
            return total;
        }
    }

    // refatorado: pergunta o preço uma vez, qualquer que seja a quantidade
    static class CheckoutV2 extends Checkout {
        CheckoutV2(Store s, Mailer m, Prices p) { super(s, m, p); }
        int place(String who, String sku, int qty) {
            int total = prices.of(sku) * qty;
            store.orders.add(who + ":" + total);
            mailer.send(who, "total " + total);
            return total;
        }
    }

    static void same(Object expected, Object v) {
        if (!Objects.equals(expected, v))
            throw new AssertionError("expected "
                + expected + ", got " + v);
    }
    static void test(String name, Runnable r) {
        try {
            r.run();
            System.out.println("ok    " + name);
        } catch (AssertionError e) {
            System.out.println("FAIL  " + name
                + ": " + e.getMessage());
        }
    }

    static void suite(String label, boolean refactored) {
        var store = new Store();
        var mail = new SpyMailer();
        var prices = new CountingPrices();
        Checkout c = refactored
            ? new CheckoutV2(store, mail, prices)
            : new Checkout(store, mail, prices);
        c.place("ana", "tea", 2);
        System.out.println(label);
        test("stores the order", () ->
            same(List.of("ana:600"), store.orders));
        test("one e-mail left the system", () ->
            same(List.of("ana|total 600"), mail.sent));
        test("asked the price table 2 times", () ->
            same(2, prices.calls));
    }

    public static void main(String[] a) {
        suite("before the refactoring", false);
        suite("after the refactoring", true);
    }
}
```

```output
before the refactoring
ok    stores the order
ok    one e-mail left the system
ok    asked the price table 2 times
after the refactoring
ok    stores the order
ok    one e-mail left the system
FAIL  asked the price table 2 times: expected 2, got 1
```

```notes
77 = "A refatoração mudou quantas vezes a tabela é consultada, não o que o cliente recebe."
```

```python name=fronteira.py
from collections.abc import Callable


# o banco da própria aplicação: gerenciado, só nós o usamos
class Deposito:
    def __init__(self) -> None:
        self.pedidos: list[str] = []


# o mundo de fora vê estas mensagens: não gerenciado
class CarteiroEspiao:
    def __init__(self) -> None:
        self.enviados: list[tuple[str, str]] = []

    def enviar(self, para: str, corpo: str) -> None:
        self.enviados.append((para, corpo))


# uma consulta: o teste só a alimenta e nunca a conta
class PrecosContados:
    def __init__(self) -> None:
        self.chamadas = 0

    def de(self, sku: str) -> int:
        self.chamadas += 1
        return 300


class FecharPedido:
    def __init__(self, deposito: Deposito, carteiro: CarteiroEspiao,
                 precos: PrecosContados) -> None:
        self.deposito, self.carteiro, self.precos = deposito, carteiro, precos

    def fazer(self, quem: str, sku: str, qtd: int) -> int:
        total = 0
        for _ in range(qtd):
            total += self.precos.de(sku)
        return self.fechar(quem, total)

    def fechar(self, quem: str, total: int) -> int:
        self.deposito.pedidos.append(f"{quem}:{total}")
        self.carteiro.enviar(quem, f"total {total}")
        return total


# refatorado: pergunta o preço uma vez, qualquer que seja a quantidade
class FecharPedidoV2(FecharPedido):
    def fazer(self, quem: str, sku: str, qtd: int) -> int:
        return self.fechar(quem, self.precos.de(sku) * qtd)


def igual(esperado: object, obtido: object) -> None:
    assert obtido == esperado, f"esperado {esperado}, veio {obtido}"


def testar(nome: str, conferir: Callable[[], None]) -> None:
    try:
        conferir()
        print(f"ok      {nome}")
    except AssertionError as erro:
        print(f"FALHOU  {nome}: {erro}")


def bateria(rotulo: str, tipo: type[FecharPedido]) -> None:
    deposito, carteiro, precos = Deposito(), CarteiroEspiao(), PrecosContados()
    tipo(deposito, carteiro, precos).fazer("ana", "chá", 2)
    print(rotulo)
    testar("grava o pedido", lambda: igual(["ana:600"], deposito.pedidos))
    testar("um e-mail saiu do sistema",
         lambda: igual([("ana", "total 600")], carteiro.enviados))
    testar("consultou a tabela 2 vezes",
         lambda: igual(2, precos.chamadas))


bateria("antes da refatoração", FecharPedido)
bateria("depois da refatoração", FecharPedidoV2)
```

```output
antes da refatoração
ok      grava o pedido
ok      um e-mail saiu do sistema
ok      consultou a tabela 2 vezes
depois da refatoração
ok      grava o pedido
ok      um e-mail saiu do sistema
FALHOU  consultou a tabela 2 vezes: esperado 2, veio 1
```

```notes
71 = "A refatoração mudou quantas vezes a tabela é consultada, não o que o cliente recebe."
```

## trap-mock-store.java

{{quiz:c3-trap-1}}

## incident-mail.log

{{quiz:c3-incident-1}}

# Saída, estado, comunicação e um núcleo sem efeitos

- Teste de saída confere um valor devolvido, o de estado confere o estado depois, o de comunicação confere chamadas a mocks. Prefiro nessa ordem.
- O teste de saída exige código puro: sem entrada nem saída escondida, sem relógio, sem banco.
- Núcleo funcional, casca imperativa: decisões num núcleo puro, uma casca fina que lê, chama o núcleo e grava.

## idea.md

```md
# Três estilos de teste
- **De saída**: entra um valor, sai um valor. Nada a montar, nada a espiar por dentro.
- **De estado**: aja e confira o estado do código ou de um colaborador real.
- **De comunicação**: confira as chamadas feitas a mocks.
- Prefira nesta ordem. O de saída é o mais resistente e o mais fácil de manter; o de comunicação está amarrado a quem chama quem e fica para a borda não gerenciada.
- O teste de saída exige código **puro**: a mesma entrada sempre dá a mesma saída, sem entrada escondida (um relógio, um arquivo) e sem saída escondida (uma gravação).
- **Núcleo funcional, casca imperativa**: o núcleo decide e devolve a decisão; a casca lê os dados, chama o núcleo e executa a decisão.
- O núcleo ganha muitos testes unitários de saída. A casca não tem regra, então ganha poucos testes de integração.
- Custo: a casca precisa entregar ao núcleo todos os dados de que ele pode precisar antes da decisão.
```

```panel
kind = "table"
title = "Os três estilos"
header = ["Estilo", "Resistência", "Manutenção", "Exige"]
rows = [
  ["Saída", "a melhor", "a mais fácil", "código puro"],
  ["Estado", "boa", "média", "estado que outros possam ler"],
  ["Comunicação", "a mais fraca", "a mais difícil", "um mock"],
]
```

## Shell.java

```java
import java.util.*;

public class Shell {
    // núcleo: decisão pura, sem banco, sem relógio, sem dublês
    static String decide(int stock, int qty, int cap) {
        if (qty > cap) return "reject: over the cap";
        if (qty > stock) return "backorder";
        return "ship";
    }

    // casca: lê, chama o núcleo, grava. Nenhuma regra mora aqui.
    static String handle(Map<String, Integer> stock,
                         String sku, int qty) {
        int have = stock.getOrDefault(sku, 0);
        String d = decide(have, qty, 10);
        if (d.equals("ship")) stock.put(sku, have - qty);
        return d;
    }

    static void same(Object expected, Object v) {
        if (!Objects.equals(expected, v))
            throw new AssertionError("expected "
                + expected + ", got " + v);
    }
    static void test(String name, Runnable r) {
        try {
            r.run();
            System.out.println("ok    " + name);
        } catch (AssertionError e) {
            System.out.println("FAIL  " + name
                + ": " + e.getMessage());
        }
    }

    public static void main(String[] a) {
        // de saída: entra o valor, sai o valor, nada a montar
        test("ships when there is stock", () ->
            same("ship", decide(5, 3, 10)));
        test("backorder past the stock", () ->
            same("backorder", decide(5, 6, 10)));
        test("exactly the stock ships", () ->
            same("ship", decide(5, 5, 10)));
        test("the cap wins over the stock", () ->
            same("reject: over the cap", decide(50, 11, 10)));
        // de estado: um teste para a casca, num mapa de verdade
        test("shell writes the new stock", () -> {
            var stock = new HashMap<>(Map.of("tea", 5));
            handle(stock, "tea", 3);
            same(2, stock.get("tea"));
        });
    }
}
```

```output
ok    ships when there is stock
ok    backorder past the stock
ok    exactly the stock ships
ok    the cap wins over the stock
ok    shell writes the new stock
```

```notes
6 = "O teto é checado primeiro: com 50 em estoque, 11 unidades ainda não passam."
```

```python name=casca.py
from collections.abc import Callable


# núcleo: decisão pura, sem banco, sem relógio, sem dublês
def decidir(estoque: int, qtd: int, teto: int) -> str:
    if qtd > teto:
        return "recusar: acima do teto"
    if qtd > estoque:
        return "encomendar"
    return "enviar"


# casca: lê, chama o núcleo, grava. Nenhuma regra mora aqui.
def atender(estoque: dict[str, int], sku: str, qtd: int) -> str:
    tem = estoque.get(sku, 0)
    decisao = decidir(tem, qtd, teto=10)
    if decisao == "enviar":
        estoque[sku] = tem - qtd
    return decisao


def igual(esperado: object, obtido: object) -> None:
    assert obtido == esperado, f"esperado {esperado}, veio {obtido}"


def testar(nome: str, conferir: Callable[[], None]) -> None:
    try:
        conferir()
        print(f"ok      {nome}")
    except AssertionError as erro:
        print(f"FALHOU  {nome}: {erro}")


def casca_grava() -> None:
    estoque = {"chá": 5}
    atender(estoque, "chá", 3)
    igual(2, estoque["chá"])


# de saída: entra o valor, sai o valor, nada a montar
testar("envia quando há estoque",
     lambda: igual("enviar", decidir(5, 3, 10)))
testar("encomenda acima do estoque",
     lambda: igual("encomendar", decidir(5, 6, 10)))
testar("o estoque exato é enviado",
     lambda: igual("enviar", decidir(5, 5, 10)))
testar("o teto vence o estoque",
     lambda: igual("recusar: acima do teto", decidir(50, 11, 10)))
# de estado: um teste para a casca, num dict de verdade
testar("a casca grava o novo estoque", casca_grava)
```

```output
ok      envia quando há estoque
ok      encomenda acima do estoque
ok      o estoque exato é enviado
ok      o teto vence o estoque
ok      a casca grava o novo estoque
```

```notes
6 = "O teto é checado primeiro: com 50 em estoque, 11 unidades ainda não passam."
```

## incident-mocks.log

{{quiz:c4-incident-1}}

# Objetos humildes e quatro quadrantes

- O código se mede pela complexidade e pelo número de colaboradores. As duas medidas dão quatro quadrantes.
- Código complexo com poucos colaboradores é onde vão os testes unitários. Código trivial não ganha teste. Código com muitos colaboradores e pouca lógica ganha poucos testes de integração.
- Código complexo e cheio de colaboradores é dividido: a regra vai para o domínio, e o que sobra é um objeto humilde.

## idea.md

```md
# Quatro quadrantes do código
- Duas medidas: **complexidade** (quanta lógica de domínio) e **colaboradores** (quantas dependências fora do processo ou mutáveis).
- Complexo, poucos colaboradores: o **modelo de domínio** e os algoritmos. Muitos testes unitários, de saída ou de estado.
- Simples, poucos colaboradores: código trivial. Nenhum teste.
- Simples, muitos colaboradores: os **controladores**. Poucos testes de integração.
- Complexo e muitos colaboradores: código **supercomplicado**. Não se testa bem e não dá para deixar quieto. Divida.
- Um **objeto humilde** é o que a divisão deixa para trás: uma camada fina, tão simples que nenhum teste acrescenta algo. Ela embrulha o que é difícil de testar (tela, banco, relógio) e entrega os dados à parte que pode ser testada.
- O núcleo funcional é essa ideia aplicada a um caso de uso inteiro.
- Nunca ponha regra num objeto humilde: ele deixa de ser humilde e volta ao pior quadrante.
```

```panel
kind = "table"
title = "Onde vai cada teste"
header = ["", "Poucos colaboradores", "Muitos colaboradores"]
rows = [
  ["Complexo", "muitos testes unitários", "divida"],
  ["Simples", "nenhum teste", "poucos testes de integração"],
]
```

## trap-humble.java

{{quiz:c5-trap-1}}

## incident-grown.log

{{quiz:c5-incident-1}}

# Um banco de verdade, poucos testes honestos

- Isto aprofunda o mestre de testes, que mostrou por que o banco real vence uma imitação: aqui decido o que cobrir e como.
- O teste de integração cobre o caminho feliz mais longo de cada chamada externa, mais o que o unitário não vê: uma constraint, um índice único, um rollback. Não as regras que os unitários já provam.
- O contêiner sobe uma vez por execução e cada teste limpa os próprios dados. O esquema vem das migrações.

## idea.md

```md
# Um banco de verdade, poucos testes honestos
- Cubra o **caminho feliz mais longo** de cada controlador e chamada externa, com o banco gerenciado de verdade e só a borda não gerenciada com mock.
- Some os casos que o teste unitário não alcança: uma constraint que recusa a linha, um índice único, um rollback.
- Não repita as regras de negócio. Os testes unitários do núcleo já as provam em milissegundos.
- **Manter rápido**: poucos testes, um contêiner iniciado uma vez por execução e reaproveitado, estado limpo antes de cada teste (apague no começo, assim um teste que quebrou não deixa lixo) e nada de dormir.
- **Esquema pelas migrações**: monte o banco do teste rodando os mesmos scripts de migração da produção, em ordem, num banco vazio. Um esquema gerado pelo modelo esconde um índice faltando ou um valor padrão errado, e ninguém jamais testa a migração.
- Não envolva o teste numa transação que dá rollback: a produção faz commit, e alguns erros só aparecem no commit.
```

## schema.sql

```sql
-- V1__orders.sql
CREATE TABLE orders (
  id    BIGINT PRIMARY KEY,
  email TEXT NOT NULL,
  total INT  NOT NULL
);
-- V2__orders_email_unique.sql
CREATE UNIQUE INDEX orders_email_key ON orders (email);
-- V3__orders_status.sql
ALTER TABLE orders ADD COLUMN status TEXT NOT NULL DEFAULT 'new';
-- preparo do teste: banco vazio, depois V1, V2, V3 em ordem
```

```notes
8 = "O índice único mora numa migração. O teste só o vê se o banco de teste rodou a migração."
```

## trap-schema.yaml

{{quiz:c6-trap-1}}

## incident-prod.log

{{quiz:c6-incident-1}}

# Indo mais fundo: quatro jeitos de machucar uma suíte

- Testar um método privado amarra o teste a um detalhe; a regra que está dentro dele pertence a uma classe própria.
- O teste que recalcula a resposta com a fórmula do próprio código vaza conhecimento de domínio e erra junto com o código.
- Código de produção que só existe para os testes o polui; fazer mock de uma classe concreta para testar a mesma classe mostra que ela faz dois trabalhos.

## idea.md

```md
# Quatro jeitos de machucar uma suíte
- **Testar método privado**: o método é um detalhe, e o teste dele quebra na primeira refatoração. Teste o comportamento público. Se a regra é grande demais para ser alcançada assim, mova-a para uma classe própria com método público: agora é comportamento observável.
- **Vazar conhecimento de domínio**: o teste repete a fórmula do código para calcular o valor esperado. Se a fórmula está errada, código e teste erram juntos e ficam verdes. Escreva o valor esperado como um número fixo, calculado à mão.
- **Poluição de código**: código de produção que existe só para os testes rodarem, como um flag `isTest` ou um método que nenhum cliente chama. Ele mistura preocupações de teste no código e deixa um bug se esconder no ramo que só os testes tomam. Troque por uma interface que o teste possa preencher.
- **Mock de classe concreta**: simular parte da classe sob teste para manter o resto. A classe faz dois trabalhos. Divida em duas classes e entregue uma à outra.
```

## trap-concrete.java

{{quiz:c7-trap-1}}

## incident-flag.log

{{quiz:c7-incident-1}}
