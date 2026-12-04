+++
title = "Orientação a objetos"
npc = "Mestre Nonato Torra"
hello = [
  "Quando o apito grita \"torrar!\", cada grão vai para o forno do seu jeito.",
  "Eu não pergunto se é arábica ou robusta. O grão sabe.",
]
after = "Apito é um só; quem decide o ponto da torra é o grão."

[techniques.dynamic-dispatch]
name = "Quem escolhe é o objeto"
desc = "Na sobrescrita, a JVM executa a versão da classe do objeto, não a do tipo da variável."

[techniques.overload-at-compile-time]
name = "Sobrecarga é do javac"
desc = "Entre métodos de mesmo nome, o compilador escolhe pelo tipo declarado do argumento, e a escolha fica no bytecode."

[techniques.no-final-on-proxy]
name = "Sem final no proxy"
desc = "O proxy CGLIB do Spring é uma subclasse: método final ou private não é interceptado e roda sem transação."
+++

# Quem escolhe o método: o objeto ou o compilador

- Sobrescrita é decidida em execução pela classe do objeto. Sobrecarga é decidida em compilação pelo tipo declarado.
- O final impede sobrescrever, mas as chamadas que o método faz continuam virtuais: é o template method.
- Cast muda a escolha do compilador, não o objeto: (Pix) p sobre um Boleto compila e dá ClassCastException.

## ideia.md

```md
# O garçom e a cozinha
- `Grao g` pode apontar para um `Arabica` ou um `Robusta`.
- **Sobrescrita**: em `g.torrar()`, a JVM (Java Virtual Machine, Máquina Virtual Java) segue a referência e roda a versão do **objeto**.
- **Sobrecarga**: mesmo nome, parâmetros diferentes. O javac escolhe pelo tipo **declarado**, antes de rodar.
- Sobrecarga olha o papel (a variável). Sobrescrita olha a panela (o objeto).
```

```notes
4 = "`static`, `private` e `final` também são decididos na compilação. `static` igual na filha esconde, não sobrescreve."
```

```panel
kind = "table"
title = "Sobrecarga × sobrescrita"
header = ["", "Sobrecarga", "Sobrescrita"]
rows = [
  ["Quem decide", "o javac", "a JVM"],
  ["Quando", "compilação", "execução"],
  ["Olha", "tipo declarado", "classe do objeto"],
  ["Exemplo", "`pesar(g)`", "`g.torrar()`"],
]
```

## Despacho.java

```java
import java.util.List;

public class Despacho {
    static abstract class Grao {
        abstract int minutos();
        final String torrar() {
            return getClass().getSimpleName()
                + ": " + minutos() + " min";
        }
    }
    static class Arabica extends Grao {
        int minutos() { return 12; }
    }
    static class Robusta extends Grao {
        int minutos() { return 15; }
    }

    static String pesar(Grao g) { return "pesar(Grao)"; }
    static String pesar(Arabica a) {
        return "pesar(Arabica)";
    }

    public static void main(String[] args) {
        for (Grao g : List.of(new Arabica(),
                              new Robusta())) {
            System.out.println(g.torrar());
        }
        Grao comoGrao = new Arabica();
        Arabica comoArabica = new Arabica();
        System.out.println(pesar(comoGrao));
        System.out.println(pesar(comoArabica));
    }
}
```

```output
Arabica: 12 min
Robusta: 15 min
pesar(Grao)
pesar(Arabica)
```

```notes
6 = "O `final` trava `torrar()`, não `minutos()`: dentro dele, `this` ainda é o Arabica."
30 = "O objeto é Arabica, mas o javac só viu Grao e gravou `pesar(Grao)` no bytecode (invokestatic)."
```

```panel
kind = "flow"
title = "O que acontece em g.minutos()"
steps = [
  "compilação",
  "objeto no heap aponta para a classe",
  "tabela de métodos da classe",
  "código executado",
]
```

# Programe para o contrato

- Interface é contrato de tipos sem parentesco e é o padrão. Classe abstrata guarda estado e esqueleto de uma família fechada.
- O polimorfismo faz a injeção funcionar: o Spring injeta todas as implementações numa List, e o Map troca o if por despacho.
- Prefiro composição a herança: a classe base é frágil.
- Conjunto aberto pede interface. Conjunto fechado pede sealed e switch sem default.

## ideia.md

```md
# Aberto: interface. Fechado: sealed.
- **Interface**: contrato que tipos sem parentesco assinam. É o padrão.
- **Classe abstrata**: estado, construtor e esqueleto comum, numa família fechada.
- **Herança** acopla a filha à mãe. Prefira **composição**.
- Conjunto aberto: interface e injeção, em vez de um `if` por tipo. Conjunto fechado: `sealed` e `switch`.
```

```notes
4 = "Classe base frágil: um método novo ou alterado na mãe muda todas as filhas, sem erro de compilação."
```

```panel
kind = "table"
title = "Classe abstrata × interface"
header = ["", "Abstrata", "Interface"]
rows = [
  ["Estado", "sim", "não, só constantes"],
  ["Construtor", "sim", "não"],
  ["Quantas por classe", "uma", "várias"],
  ["Quando", "esqueleto comum", "capacidade de tipos sem parentesco"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Gateways.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Gateways {
    sealed interface Meio
            permits Pix, Boleto, Cartao {}

    interface Gateway {
        String metodo();
        String cobrar(long centavos);
    }
    record Pix() implements Gateway, Meio {
        public String metodo() { return "PIX"; }
        public String cobrar(long c) {
            return "pix " + c;
        }
    }
    record Boleto() implements Gateway, Meio {
        public String metodo() { return "BOLETO"; }
        public String cobrar(long c) {
            return "boleto " + (c + 350);
        }
    }
    record Cartao() implements Gateway, Meio {
        public String metodo() { return "CARTAO"; }
        public String cobrar(long c) {
            return "cartao " + c * 103 / 100;
        }
    }

    static class Checkout {
        final Map<String, Gateway> porMetodo;
        Checkout(List<Gateway> gateways) {
            porMetodo = gateways.stream()
                .collect(Collectors.toMap(
                    Gateway::metodo, g -> g));
        }
        String cobrar(String m, long centavos) {
            return porMetodo.get(m).cobrar(centavos);
        }
    }

    static String canal(Meio m) {
        return switch (m) {
            case Pix p -> "chave Pix";
            case Boleto b -> "linha digitável";
            case Cartao c -> "adquirente";
        };
    }

    public static void main(String[] a) {
        var checkout = new Checkout(List.of(
            new Pix(), new Boleto(), new Cartao()));
        for (var m : List.of("PIX", "BOLETO",
                             "CARTAO"))
            System.out.println(
                checkout.cobrar(m, 10_000));
        System.out.println("boleto sai por "
            + canal(new Boleto()));
    }
}
```

```output
pix 10000
boleto 10350
cartao 10300
boleto sai por linha digitável
```

```notes
33 = "No Spring, o `@Service` recebe a List: ele injeta todos os `@Component` que implementam a interface."
44 = "Sem default: um subtipo novo quebra a compilação exatamente aqui."
```

# O proxy é uma subclasse sua

- O Spring aplica @Transactional por um proxy CGLIB: uma subclasse que sobrescreve o método, abre a transação e delega ao bean real.
- Método final ou private não é sobrescrito: roda no proxy, sem transação e com os campos injetados null.
- Não há erro na subida. Transação que some mais NullPointerException em campo injetado: olho final e private.

## ideia.md

```md
# O @Autowired recebe uma subclasse
- O Spring cria um proxy **CGLIB** (Code Generation Library, Biblioteca de Geração de Código): subclasse do seu serviço.
- Ela só intercepta o que consegue **sobrescrever**. É o despacho do capítulo 1.
```

```panel
kind = "flow"
title = "Chamada com @Transactional"
caption = "Com `final` ou `private`, a seta para no proxy."
steps = [
  "controller",
  "proxy (subclasse)",
  "begin",
  "bean real",
  "commit",
]
```

## ProxyComMetodoFinal.java

```java
public class ProxyComMetodoFinal {
    static class Repo {
        void salvar(String s) {
            System.out.println("salvo: " + s);
        }
    }

    static class Servico {
        Repo repo; // null no proxy
        void cobrar(String c) { repo.salvar(c); }
        final void urgente(String c) {
            repo.salvar(c + " urgente");
        }
    }

    // o que o Spring gera: uma subclasse
    static class ServicoProxy extends Servico {
        final Servico alvo;
        ServicoProxy(Servico alvo) {
            this.alvo = alvo;
        }
        @Override void cobrar(String c) {
            System.out.println("[proxy] begin");
            alvo.cobrar(c);
            System.out.println("[proxy] commit");
        }
    }

    public static void main(String[] args) {
        var real = new Servico();
        real.repo = new Repo();
        Servico bean = new ServicoProxy(real);
        System.out.println("cobrar:");
        bean.cobrar("Ana");
        System.out.println("urgente:");
        try {
            bean.urgente("Bia");
        } catch (NullPointerException e) {
            System.out.println("NullPointerException");
        }
    }
}
```

```output
cobrar:
[proxy] begin
salvo: Ana
[proxy] commit
urgente:
NullPointerException
```

```notes
9 = "O proxy é outra instância, criada sem injeção: os campos dele nunca foram preenchidos."
24 = "Daqui em diante, `this` é o bean real. Se `cobrar` chamasse outro método por `this`, a chamada não passaria pelo proxy."
37 = "O despacho acha o `final` da superclasse e roda com `this` = proxy."
```

## incidente-final.log

{{quiz:c3-incident-1}}

# Modelar dados: entidade, record e enum

- A entidade protege a própria regra: debitar(valor) recusa saldo negativo, e o serviço não a deixa inválida.
- Record é dado imutável com equals e hashCode por valor. Serve de DTO, evento e chave, não de entidade JPA.
- Enum com @Enumerated sem parâmetro grava o ordinal: inserir constante no meio corrompe o banco. Use EnumType.STRING.

## ideia.md

```md
# Nota fiscal, semáforo e caixa eletrônico
- **Record** é a nota fiscal: imutável, com `equals` por valor. Serve de DTO (Data Transfer Object, Objeto de Transferência de Dados), evento e chave de mapa.
- **Enum** é o semáforo: conjunto fechado, com campos e comportamento.
- **Encapsular** é o caixa eletrônico: mostra os botões e esconde o cofre.
- A entidade JPA (Jakarta Persistence API, API de Persistência Jakarta) fica classe: o Hibernate precisa de proxy e de preencher campos. Converta para record na borda.
```

```panel
kind = "table"
title = "Faça × evite"
header = ["Faça", "Evite"]
rows = [
  ["`debitar(valor)` que valida", "`setSaldo(valor)`"],
  ["`private final` e construtor", "campo público"],
  ["record na borda", "record como `@Entity`"],
]
```

## Modelagem.java

```java
import java.util.*;

public class Modelagem {
    record Endereco(String cep, String numero) {
        Endereco {
            if (!cep.matches("\\d{8}"))
                throw new IllegalArgumentException(
                    "CEP inválido: " + cep);
        }
    }

    enum Status {
        CRIADO, PAGO, ENVIADO, ENTREGUE;
        boolean podeIrPara(Status p) {
            return p.ordinal() == ordinal() + 1;
        }
    }

    public static void main(String[] args) {
        var a = new Endereco("01310100", "1000");
        var b = new Endereco("01310100", "1000");
        System.out.println("equals " + a.equals(b)
            + ", == " + (a == b));
        var set = new HashSet<>(List.of(a, b));
        System.out.println("set: " + set.size());
        try {
            new Endereco("123", "1");
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
        System.out.println("PAGO -> ENVIADO: "
            + Status.PAGO.podeIrPara(Status.ENVIADO));
        System.out.println("PAGO ordinal: "
            + Status.PAGO.ordinal());
        final List<String> tags = new ArrayList<>();
        tags.add("promo");
        System.out.println("tags: " + tags);
    }
}
```

```output
equals true, == false
set: 1
CEP inválido: 123
PAGO -> ENVIADO: true
PAGO ordinal: 1
tags: [promo]
```

```notes
5 = "O construtor compacto valida antes de atribuir."
24 = "Numa classe comum, sem equals e hashCode, daria 2: valeria a identidade."
33 = "É a posição na declaração: muda se alguém inserir uma constante antes. O `@Enumerated` do JPA, sem parâmetro, grava esse número no banco; com `EnumType.STRING`, grava o nome."
35 = "O `final` protege a referência, não o objeto. Para lista imutável, `List.copyOf`."
```

## incidente-enum.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Liskov: o código escrito para o supertipo funciona com o subtipo. O subtipo não exige mais, não promete menos e mantém os invariantes.
- Sintoma: instanceof ou try/catch em volta de chamada polimórfica. Correção: separar a capacidade e testar o contrato.
- Default em conflito: a classe vence, a interface mais específica vence, e o empate obriga a sobrescrever.
- Switch sealed com record patterns é exaustivo. Se o jar mudar sem recompilar, vem MatchException.

## armadilha.java

{{quiz:c5-trap-1}}

## liskov-e-defaults.md

```md
# Liskov e os defaults
- **Liskov** (o L do SOLID): código escrito para o supertipo funciona, sem mudança, com o subtipo.
- O cheiro: `instanceof` ou `try/catch` em volta de chamada polimórfica.
- Correção: separar a capacidade (`Estornavel`). Pegue cedo com um teste de contrato abstrato, herdado por cada implementação.
- **Default em conflito**: a classe vence, depois a interface mais específica. No empate, sobrescreva e chame `X.super.m()`.
```

```notes
2 = "`List.of` é Liskov quebrado de propósito: o javadoc de List chama `add` de operação opcional."
```

```panel
kind = "table"
title = "As três regras do default"
header = ["Regra", "Exemplo"]
rows = [
  ["1. A classe vence", "o método herdado da superclasse ganha do default"],
  ["2. A mais específica vence", "`B extends A`: vale o default de B"],
  ["3. Empate: sobrescreva", "`Auditavel.super.tag()`"],
]
```

## Padroes.java

```java
public class Padroes {
    sealed interface Pagamento
            permits Pix, Boleto, Cartao {}
    record Parcelas(int n) {}
    record Pix(long valor) implements Pagamento {}
    record Boleto(long valor, String linha)
            implements Pagamento {}
    record Cartao(long valor, Parcelas parcelas)
            implements Pagamento {}

    static String analisar(Pagamento p) {
        return switch (p) {
            case Pix(var v) -> "pix de " + v;
            case Boleto(var v, var l) -> "boleto de " + v;
            case Cartao(var v, Parcelas(var n))
                    when n > 12 -> "parcelamento longo";
            case Cartao(var v, Parcelas(var n)) ->
                "cartao em " + n + "x";
        };
    }

    public static void main(String[] a) {
        System.out.println(analisar(new Pix(5_000)));
        System.out.println(analisar(
            new Boleto(8_000, "0019")));
        System.out.println(analisar(
            new Cartao(9_000, new Parcelas(18))));
        System.out.println(analisar(
            new Cartao(9_000, new Parcelas(3))));
    }
}
```

```output
pix de 5000
boleto de 8000
parcelamento longo
cartao em 3x
```

```notes
12 = "Sem default: se o jar com a interface ganhar um subtipo e você não recompilar, o default sintético lança MatchException."
16 = "A guarda `when` acrescenta uma condição ao case."
```

```panel
kind = "list"
title = "Record no Hibernate"
items = [
  "`@Embeddable` em record desde o Hibernate 6.2 (Spring Boot 3.1+): `Endereco`, `Dinheiro`.",
  "Projeção de leitura: `select new com.acme.ResumoPedido(p.id, p.total) from Pedido p`.",
]
```
