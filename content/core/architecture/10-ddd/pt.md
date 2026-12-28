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

```kotlin name=ideia.md
# Valor sem identidade
- **Entidade** tem identidade: o pedido 4512 segue sendo ele quando muda de endereço.
- **Objeto de valor** é só os seus valores: `Dinheiro`, `Email`. Imutável; dois iguais se trocam.
- Uma nota de R$ 20 vale qualquer outra. O seu carrinho é seu, mesmo trocando metade das compras.
- Em Kotlin: **`data class` ou `value class`** com `require`. Valida ao nascer, e o `equals` vem de graça.
- `String cpf` em 40 métodos: valida aqui, esquece ali. O **CPF** (Cadastro de Pessoas Físicas) vira `value class Cpf`, e o compilador recusa um **CEP** (Código de Endereçamento Postal) no lugar dele.
```

```python name=ideia.md
# Valor sem identidade
- **Entidade** tem identidade: o pedido 4512 segue sendo ele quando muda de endereço.
- **Objeto de valor** é só os seus valores: `Dinheiro`, `Email`. Imutável; dois iguais se trocam.
- Uma nota de R$ 20 vale qualquer outra. O seu carrinho é seu, mesmo trocando metade das compras.
- Em Python: **dataclass frozen com `__post_init__`**. Valida ao nascer, e o `__eq__` vem de graça.
- `cpf: str` em 40 métodos: valida aqui, esquece ali. O **CPF** (Cadastro de Pessoas Físicas) vira `class Cpf`, e o mypy recusa um **CEP** (Código de Endereçamento Postal) no lugar dele.
```

```go name=ideia.md
# Valor sem identidade
- **Entidade** tem identidade: o pedido 4512 segue sendo ele quando muda de endereço.
- **Objeto de valor** é só os seus valores: `Dinheiro`, `Email`. Imutável; dois iguais se trocam.
- Uma nota de R$ 20 vale qualquer outra. O seu carrinho é seu, mesmo trocando metade das compras.
- Em Go: uma **struct** com campos não exportados e uma função `New...` que valida. O `==` compara campo a campo. O valor zero continua existindo.
- `cpf string` em 40 funções: valida aqui, esquece ali. O **CPF** vira um tipo `Cpf`, e o compilador recusa um **CEP** no lugar.
```

```php name=ideia.md
# Valor sem identidade
- **Entidade** tem identidade: o pedido 4512 segue sendo ele quando muda de endereço.
- **Objeto de valor** é só os seus valores: `Dinheiro`, `Email`. Imutável; dois iguais se trocam.
- Uma nota de R$ 20 vale qualquer outra. O seu carrinho é seu, mesmo trocando metade das compras.
- Em PHP: **`final readonly class` que valida no construtor**. Valida ao nascer, e o `==` compara as propriedades.
- `string $cpf` em 40 métodos: valida aqui, esquece ali. O **CPF** (Cadastro de Pessoas Físicas) vira `class Cpf`, e o PHP lança `TypeError` se um **CEP** (Código de Endereçamento Postal) aparecer no lugar dele.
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

```kotlin name=valores.kt
import java.math.BigDecimal
import java.math.RoundingMode

// construtor privado: só de() cria um Email
@ConsistentCopyVisibility
data class Email private constructor(val valor: String) {
    companion object {
        fun de(texto: String): Email {
            require(Regex("[^@]+@[^@]+\\..+")
                .matches(texto)) {
                "e-mail inválido: $texto"
            }
            return Email(texto.lowercase())
        }
    }
}

@ConsistentCopyVisibility
data class Dinheiro private constructor(
    val valor: BigDecimal,
) {
    companion object {
        fun reais(texto: String): Dinheiro {
            val v = texto.toBigDecimal()
            require(v.signum() >= 0) { "valor negativo" }
            return Dinheiro(
                v.setScale(2, RoundingMode.HALF_EVEN))
        }
    }
}

@JvmInline
value class Cpf private constructor(val valor: String) {
    companion object {
        fun de(texto: String): Cpf {
            val numeros = texto.filter { it.isDigit() }
            require(numeros.length == 11) {
                "CPF inválido: $numeros"
            }
            return Cpf(numeros)
        }
    }
}

@JvmInline
value class Cep(val valor: String)

fun cadastrar(cpf: Cpf, cep: Cep) {}
// cadastrar(cep, cpf) -> não compila

fun main() {
    println(Email.de("Ana@Loja.com") ==
        Email.de("ana@loja.com"))
    println(Dinheiro.reais("19.9") ==
        Dinheiro.reais("19.90"))
    println(Dinheiro.reais("19.9"))
    println(Cpf.de("123.456.789-09"))
    try {
        Email.de("bia@loja")
    } catch (e: IllegalArgumentException) {
        println("recusado: ${e.message}")
    }
}
```

```output
true
true
Dinheiro(valor=19.90)
Cpf(valor=12345678909)
recusado: e-mail inválido: bia@loja
```

```notes
9 = "Valida na fábrica: com o construtor privado, `de` é o único jeito de fora criar um Email."
27 = "`BigDecimal.equals` compara a escala: sem isto, 19.9 e 19.90 seriam diferentes."
48 = "Com `String, String`, a troca compilaria e o bug iria para produção."
```

```python name=valores.py
import re
from dataclasses import dataclass
from decimal import ROUND_HALF_EVEN, Decimal


@dataclass(frozen=True)
class Email:
    valor: str

    def __post_init__(self) -> None:
        if not re.fullmatch(r"[^@]+@[^@]+\..+", self.valor):
            raise ValueError(
                f"e-mail inválido: {self.valor}"
            )
        object.__setattr__(
            self, "valor", self.valor.lower()
        )


@dataclass(frozen=True)
class Dinheiro:
    valor: Decimal

    def __post_init__(self) -> None:
        if self.valor < 0:
            raise ValueError("valor negativo")
        centavos = self.valor.quantize(
            Decimal("0.01"), ROUND_HALF_EVEN
        )
        object.__setattr__(self, "valor", centavos)

    @classmethod
    def reais(cls, v: str) -> "Dinheiro":
        return cls(Decimal(v))


@dataclass(frozen=True)
class Cpf:
    valor: str

    def __post_init__(self) -> None:
        digitos = re.sub(r"\D", "", self.valor)
        if len(digitos) != 11:
            raise ValueError(f"CPF inválido: {digitos}")
        object.__setattr__(self, "valor", digitos)


@dataclass(frozen=True)
class Cep:
    valor: str


def cadastrar(cpf: Cpf, cep: Cep) -> None: ...


# cadastrar(cep, cpf) -> o mypy recusa


print(Email("Ana@Loja.com") == Email("ana@loja.com"))
print(Dinheiro.reais("19.9") == Dinheiro.reais("19.90"))
print(Dinheiro.reais("19.9"))
print(Cpf("123.456.789-09"))
try:
    Email("bia@loja")
except ValueError as e:
    print(f"recusado: {e}")
```

```output
True
True
Dinheiro(valor=Decimal('19.90'))
Cpf(valor='12345678909')
recusado: e-mail inválido: bia@loja
```

```notes
10 = "O `__post_init__` roda depois de atribuir os campos. Numa classe frozen, o `object.__setattr__` grava: valide e normalize aqui."
27 = "O `quantize` deixa todo valor com 2 casas decimais, e todos imprimem do mesmo jeito."
49 = "Com `str, str`, o mypy aceitaria a troca e o bug iria para produção."
```


```go name=valores.go
package main

import (
	"errors"
	"fmt"
	"regexp"
	"strconv"
	"strings"
)

var formatoDeEmail = regexp.MustCompile(`^[^@]+@[^@]+\..+$`)

type Email struct{ valor string }

func NovoEmail(v string) (Email, error) {
	if !formatoDeEmail.MatchString(v) {
		return Email{}, errors.New("email inválido: " + v)
	}
	return Email{strings.ToLower(v)}, nil
}

type Dinheiro struct{ centavos int64 }

// "19.9" e "19.90" viram o mesmo 1990
func BRL(v string) (Dinheiro, error) {
	inteiro, resto, _ := strings.Cut(v, ".")
	n, err := strconv.ParseInt(inteiro+(resto + "00")[:2], 10, 64)
	if err != nil || n < 0 || len(resto) > 2 {
		return Dinheiro{}, errors.New("valor inválido: " + v)
	}
	return Dinheiro{n}, nil
}

func (d Dinheiro) String() string {
	return fmt.Sprintf("Dinheiro{%d.%02d}", d.centavos/100, d.centavos%100)
}

type Cpf struct{ valor string }

func NovoCpf(v string) (Cpf, error) {
	d := regexp.MustCompile(`\D`).ReplaceAllString(v, "")
	if len(d) != 11 {
		return Cpf{}, errors.New("CPF inválido: " + v)
	}
	return Cpf{d}, nil
}

func (c Cpf) String() string { return "Cpf{" + c.valor + "}" }

type Cep struct{ valor string }

func cadastrar(cpf Cpf, cep Cep) {}

// cadastrar(cep, cpf) -> não compila

func main() {
	a, _ := NovoEmail("Ana@Loja.com")
	b, _ := NovoEmail("ana@loja.com")
	fmt.Println(a == b)
	x, _ := BRL("19.9")
	y, _ := BRL("19.90")
	fmt.Println(x == y)
	fmt.Println(x)
	c, _ := NovoCpf("123.456.789-09")
	fmt.Println(c)
	if _, err := NovoEmail("bia@loja"); err != nil {
		fmt.Println("recusado:", err)
	}
}
```

```output
true
true
Dinheiro{19.90}
Cpf{12345678909}
recusado: email inválido: bia@loja
```

```notes
15 = "Outros pacotes não preenchem o campo não exportado: um valor válido nasce por esta função. O valor zero `Email{}` ainda existe."
27 = "Centavos num `int64`: `19.9` e `19.90` viram o mesmo número."
52 = "Com `string, string`, a troca compilaria e o bug iria para produção."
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

```php name=valores.php
<?php

declare(strict_types=1);

final readonly class Email
{
    public string $valor;

    public function __construct(string $valor)
    {
        if (preg_match('/^[^@]+@[^@]+\..+$/', $valor) !== 1) {
            throw new InvalidArgumentException(
                "e-mail inválido: $valor",
            );
        }
        $this->valor = strtolower($valor);
    }
}

final readonly class Dinheiro
{
    private function __construct(public int $centavos)
    {
        if ($centavos < 0) {
            throw new InvalidArgumentException('valor negativo');
        }
    }

    /** @param numeric-string $texto */
    public static function reais(string $texto): self
    {
        return new self((int) bcmul($texto, '100'));
    }

    public function formatar(): string
    {
        return 'Dinheiro(' . bcdiv((string) $this->centavos, '100', 2) . ')';
    }
}

final readonly class Cpf
{
    public string $valor;

    public function __construct(string $valor)
    {
        $digitos = (string) preg_replace('/\D/', '', $valor);
        if (strlen($digitos) !== 11) {
            throw new InvalidArgumentException(
                "CPF inválido: $digitos",
            );
        }
        $this->valor = $digitos;
    }
}

final readonly class Cep
{
    public function __construct(public string $valor) {}
}

function cadastrar(Cpf $cpf, Cep $cep): void {}
// cadastrar($cep, $cpf); -> TypeError; o PHPStan acusa

// == em dois objetos compara as propriedades
var_dump(new Email('Ana@Loja.com') == new Email('ana@loja.com'));
var_dump(Dinheiro::reais('19.9') == Dinheiro::reais('19.90'));
echo Dinheiro::reais('19.9')->formatar(), PHP_EOL;
echo 'Cpf(', new Cpf('123.456.789-09')->valor, ')', PHP_EOL;
try {
    new Email('bia@loja');
} catch (InvalidArgumentException $e) {
    echo 'recusado: ', $e->getMessage(), PHP_EOL;
}
```

```output
bool(true)
bool(true)
Dinheiro(19.90)
Cpf(12345678909)
recusado: e-mail inválido: bia@loja
```

```notes
16 = "O construtor valida antes de atribuir a propriedade, então dá para reescrever o valor antes."
32 = "Os textos 19.9 e 19.90 viram os mesmos centavos, então o `==` vê um valor só."
63 = "Com duas strings soltas, a troca rodaria e o bug iria para produção."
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

```python name=ideia.md
# O agregado guarda a regra
- **Agregado**: o grupo que muda junto para proteger uma **invariante**. A assinatura e os seus usuários: no máximo N.
- No caixa rápido, "até 10 itens" se confere olhando o carrinho inteiro, não cada produto.
- A **raiz** é a única porta. Ninguém de fora segura um usuário da assinatura nem o salva direto.
- **Um repositório por raiz**, não por tabela: carrega e salva o agregado inteiro.
- Agregado não é classe mapeada por **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional). O SQLAlchemy deixa navegar e salvar qualquer coisa; o DDD pede limites.
```

```go name=ideia.md
# O agregado guarda a regra
- **Agregado**: o grupo que muda junto para proteger uma **invariante**. A assinatura e os seus usuários: no máximo N.
- No caixa rápido, "até 10 itens" se confere olhando o carrinho inteiro, não cada produto.
- A **raiz** é a única porta. Ninguém de fora segura um usuário da assinatura nem o salva direto.
- **Um repositório por raiz**, não por tabela: carrega e salva o agregado inteiro.
- Agregado não é a struct que espelha uma linha da tabela. Um repositório genérico deixa salvar qualquer tabela; o DDD pede limite.
```

```php name=ideia.md
# O agregado guarda a regra
- **Agregado**: o grupo que muda junto para proteger uma **invariante**. A assinatura e os seus usuários: no máximo N.
- No caixa rápido, "até 10 itens" se confere olhando o carrinho inteiro, não cada produto.
- A **raiz** é a única porta. Ninguém de fora segura um usuário da assinatura nem o salva direto.
- **Um repositório por raiz**, não por tabela: carrega e salva o agregado inteiro.
- Agregado não é classe mapeada por **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional). O Doctrine deixa navegar e salvar qualquer coisa; o DDD pede limites.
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

```kotlin name=agregado_assinatura.kt
@JvmInline
value class Email(val valor: String) // o do cap. 2

// entidade: muda e segue o mesmo
class Usuario(val email: Email, var nome: String)

// a raiz
class Assinatura(val id: String, val limite: Int) {
    private val usuarios = mutableListOf<Usuario>()
    var versao = 0L // o repositório controla

    fun adicionarUsuario(email: Email, nome: String) {
        check(usuarios.size < limite) {
            "limite de $limite usuários atingido"
        }
        usuarios += Usuario(email, nome)
    }

    // "ler do banco"
    fun copia() = Assinatura(id, limite).also {
        it.usuarios += usuarios
        it.versao = versao
    }
}

class Repositorio {
    private val banco = mutableMapOf<String, Assinatura>()

    fun buscar(id: String) = banco.getValue(id).copia()

    fun salvar(a: Assinatura) {
        val atual = banco[a.id]
        val igual = atual == null || atual.versao == a.versao
        check(igual) {
            "conflito: lida na versão ${a.versao}," +
                " banco está na ${atual?.versao}"
        }
        a.versao++
        banco[a.id] = a.copia()
    }
}

fun email(n: String) = Email("$n@loja.com")

fun main() {
    val repo = Repositorio()
    val nova = Assinatura("ass-1", 4)
    listOf("ana", "bia", "caio").forEach {
        nova.adicionarUsuario(email(it), it)
    }
    repo.salvar(nova)
    println("3 usuários, versão ${nova.versao}")

    val req1 = repo.buscar("ass-1")
    val req2 = repo.buscar("ass-1")
    req1.adicionarUsuario(email("davi"), "Davi")
    req2.adicionarUsuario(email("eva"), "Eva")
    repo.salvar(req1)
    println("req1 salva → versão ${req1.versao}")
    try {
        repo.salvar(req2)
    } catch (e: IllegalStateException) {
        println("req2 recusada → ${e.message}")
    }
    val denovo = repo.buscar("ass-1")
    try {
        denovo.adicionarUsuario(email("eva"), "Eva")
    } catch (e: IllegalStateException) {
        println("req2 recarrega" +
            " (versão ${denovo.versao}) → ${e.message}")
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
13 = "A regra só pode morar aqui: só a raiz vê todos os usuários."
33 = "É o `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas atualizadas = conflito."
```

```python name=agregado_assinatura.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Email:  # o do cap. 2
    valor: str


class Usuario:  # entidade
    def __init__(self, email: Email, nome: str) -> None:
        self.email = email
        self.nome = nome  # muda e segue o mesmo


class Assinatura:  # a raiz
    def __init__(self, id_ass: str, limite: int) -> None:
        self.id = id_ass
        self.limite = limite
        self._usuarios: list[Usuario] = []
        self.versao = 0  # o repositório controla

    def adicionar_usuario(
        self, email: Email, nome: str
    ) -> None:
        if len(self._usuarios) >= self.limite:
            raise ValueError(
                f"limite de {self.limite} usuários atingido"
            )
        self._usuarios.append(Usuario(email, nome))

    def copia(
        self,
    ) -> "Assinatura":  # "ler do banco"
        c = Assinatura(self.id, self.limite)
        c._usuarios.extend(self._usuarios)
        c.versao = self.versao
        return c


class Repositorio:
    def __init__(self) -> None:
        self.banco: dict[str, Assinatura] = {}

    def buscar(self, id_ass: str) -> Assinatura:
        return self.banco[id_ass].copia()

    def salvar(self, s: Assinatura) -> None:
        atual = self.banco.get(s.id)
        if atual and atual.versao != s.versao:
            raise RuntimeError(
                f"conflito: lida na versão {s.versao}, "
                f"banco está na {atual.versao}"
            )
        s.versao += 1
        self.banco[s.id] = s.copia()


def email_de(n: str) -> Email:
    return Email(f"{n}@loja.com")


repo = Repositorio()
nova = Assinatura("ass-1", 4)
for n in ["ana", "bia", "caio"]:
    nova.adicionar_usuario(email_de(n), n)
repo.salvar(nova)
print(f"3 usuários, versão {nova.versao}")

req1 = repo.buscar("ass-1")
req2 = repo.buscar("ass-1")
req1.adicionar_usuario(email_de("davi"), "Davi")
req2.adicionar_usuario(email_de("eva"), "Eva")
repo.salvar(req1)
print(f"req1 salva → versão {req1.versao}")
try:
    repo.salvar(req2)
except RuntimeError as e:
    print(f"req2 recusada → {e}")
retry = repo.buscar("ass-1")
try:
    retry.adicionar_usuario(email_de("eva"), "Eva")
except ValueError as e:
    print(f"req2 recarrega (versão {retry.versao}) → {e}")
```

```output
3 usuários, versão 1
req1 salva → versão 2
req2 recusada → conflito: lida na versão 1, banco está na 2
req2 recarrega (versão 2) → limite de 4 usuários atingido
```

```notes
25 = "A regra só pode morar aqui: só a raiz vê todos os usuários."
49 = "É o `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas atualizadas = conflito."
```

```go name=agregado_assinatura.go
package main

import (
	"fmt"
	"slices"
)

type Usuario struct{ email, nome string } // entidade

type Assinatura struct { // a raiz
	id       string
	limite   int
	usuarios []Usuario
	versao   int // o repositório controla
}

func (a *Assinatura) AdicionarUsuario(email, nome string) error {
	if len(a.usuarios) >= a.limite {
		return fmt.Errorf("limite de %d usuários atingido", a.limite)
	}
	a.usuarios = append(a.usuarios, Usuario{email, nome})
	return nil
}

func (a Assinatura) copiar() *Assinatura { // "lida do banco"
	a.usuarios = slices.Clone(a.usuarios)
	return &a
}

type Repositorio map[string]Assinatura

func (r Repositorio) Buscar(id string) *Assinatura {
	return r[id].copiar()
}

func (r Repositorio) Salvar(a *Assinatura) error {
	atual, achou := r[a.id]
	if achou && atual.versao != a.versao {
		return fmt.Errorf("conflito: li a versão %d,"+
			" o banco está na %d", a.versao, atual.versao)
	}
	a.versao++
	r[a.id] = *a.copiar()
	return nil
}

func email(n string) string { return n + "@loja.com" }

func main() {
	repo := Repositorio{}
	nova := &Assinatura{id: "ass-1", limite: 4}
	for _, n := range []string{"ana", "bia", "caio"} {
		nova.AdicionarUsuario(email(n), n)
	}
	repo.Salvar(nova)
	fmt.Println("3 usuários, versão", nova.versao)

	req1 := repo.Buscar("ass-1")
	req2 := repo.Buscar("ass-1")
	req1.AdicionarUsuario(email("davi"), "Davi")
	req2.AdicionarUsuario(email("eva"), "Eva")
	repo.Salvar(req1)
	fmt.Println("req1 salvou → versão", req1.versao)
	if err := repo.Salvar(req2); err != nil {
		fmt.Println("req2 recusada →", err)
	}
	outra := repo.Buscar("ass-1")
	if err := outra.AdicionarUsuario(email("eva"), "Eva"); err != nil {
		fmt.Printf("req2 recarrega (versão %d) → %v\n",
			outra.versao, err)
	}
}
```

```output
3 usuários, versão 1
req1 salvou → versão 2
req2 recusada → conflito: li a versão 1, o banco está na 2
req2 recarrega (versão 2) → limite de 4 usuários atingido
```

```notes
18 = "A regra mora aqui: a raiz vê todos os usuários."
38 = "É o `UPDATE ... WHERE id = ? AND version = ?`: 0 linhas alteradas = conflito."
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

```php name=agregado_assinatura.php
<?php

declare(strict_types=1);

final readonly class Email // o do cap. 2
{
    public function __construct(public string $valor) {}
}

final class Usuario // entidade
{
    public function __construct(
        public readonly Email $email,
        public string $nome, // muda e segue o mesmo
    ) {}
}

final class Assinatura // a raiz
{
    /** @var list<Usuario> */
    private array $usuarios = [];
    public int $versao = 0; // o repositório controla

    public function __construct(
        public readonly string $id,
        public readonly int $limite,
    ) {}

    public function adicionarUsuario(Email $email, string $nome): void
    {
        if (count($this->usuarios) >= $this->limite) {
            throw new DomainException(
                "limite de {$this->limite} usuários atingido",
            );
        }
        $this->usuarios[] = new Usuario($email, $nome);
    }
}

final class Repositorio
{
    /** @var array<string, Assinatura> */
    private array $banco = [];

    public function buscar(string $id): Assinatura
    {
        return clone $this->banco[$id]; // "ler do banco"
    }

    public function salvar(Assinatura $a): void
    {
        $atual = $this->banco[$a->id] ?? null;
        if ($atual !== null && $atual->versao !== $a->versao) {
            throw new RuntimeException(
                "conflito: lida na versão {$a->versao},"
                . " banco está na {$atual->versao}",
            );
        }
        $a->versao++;
        $this->banco[$a->id] = clone $a;
    }
}

function email(string $nome): Email
{
    return new Email("$nome@loja.com");
}

$repo = new Repositorio();
$nova = new Assinatura('ass-1', 4);
foreach (['ana', 'bia', 'caio'] as $nome) {
    $nova->adicionarUsuario(email($nome), $nome);
}
$repo->salvar($nova);
echo "3 usuários, versão {$nova->versao}", PHP_EOL;

$req1 = $repo->buscar('ass-1');
$req2 = $repo->buscar('ass-1');
$req1->adicionarUsuario(email('davi'), 'Davi');
$req2->adicionarUsuario(email('eva'), 'Eva');
$repo->salvar($req1);
echo "req1 salva → versão {$req1->versao}", PHP_EOL;
try {
    $repo->salvar($req2);
} catch (RuntimeException $e) {
    echo 'req2 recusada → ', $e->getMessage(), PHP_EOL;
}
$retry = $repo->buscar('ass-1');
try {
    $retry->adicionarUsuario(email('eva'), 'Eva');
} catch (DomainException $e) {
    echo "req2 recarrega (versão {$retry->versao}) → ",
        $e->getMessage(), PHP_EOL;
}
```

```output
3 usuários, versão 1
req1 salva → versão 2
req2 recusada → conflito: lida na versão 1, banco está na 2
req2 recarrega (versão 2) → limite de 4 usuários atingido
```

```notes
31 = "A regra só pode morar aqui: só a raiz vê todos os usuários."
53 = "É o `UPDATE ... WHERE id = ? AND versao = ?`: 0 linhas atualizadas = conflito."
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
track = "kotlin"
title = "Com Spring e Kotlin"
items = [
  "`@Version` na raiz.",
  "Filhos com `@OneToMany(cascade = [CascadeType.ALL], orphanRemoval = true)`.",
  "Sem `UsuarioDaAssinaturaRepository`.",
  "O conflito chega como `ObjectOptimisticLockingFailureException`: recarregue e tente de novo.",
  "Editar campo de um filho existente não sobe a versão da raiz: use `OPTIMISTIC_FORCE_INCREMENT`.",
]
```

```panel
kind = "list"
track = "python"
title = "Com SQLAlchemy"
items = [
  "`version_id_col` na raiz.",
  'Filhos com `relationship(cascade="all, delete-orphan")`.',
  "Sem `UsuarioDaAssinaturaRepository`.",
  "O conflito chega como `StaleDataError`: recarregue e tente de novo.",
  "Mudar só os filhos, mesmo adicionando um, não sobe a versão da raiz: mude também uma coluna da raiz.",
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

```kotlin name=ideia.md
# Fronteiras: id, evento e tradutor
- Outro agregado, **só pelo id**: `clienteId: Long`, não `@ManyToOne val cliente: Cliente`.
- **Uma transação muda um agregado.** O resto muda depois, cada um na sua.
- Quem avisa é o **evento de domínio**, no passado: `FaturaFechada`.
- A demora entre os dois é **consistência eventual**, combinada com o negócio.
- **Conformista**: adoto o modelo de fora como ele vem.
- **Camada anticorrupção**: um tradutor na fronteira põe o modelo de fora na minha língua, num lugar só.
```

```notes
4 = "No Spring Data, `AbstractAggregateRoot.registerEvent` publica no `save()`, em memória e dentro da transação. Só o `@TransactionalEventListener` espera o commit."
```

```python name=ideia.md
# Fronteiras: id, evento e tradutor
- Outro agregado, **só pelo id**: `cliente_id: int`, não um `relationship` para `Cliente`.
- **Uma transação muda um agregado.** O resto muda depois, cada um na sua.
- Quem avisa é o **evento de domínio**, no passado: `FaturaFechada`.
- A demora entre os dois é **consistência eventual**, combinada com o negócio.
- **Conformista**: adoto o modelo de fora como ele vem.
- **Camada anticorrupção**: um tradutor na fronteira põe o modelo de fora na minha língua, num lugar só.
```

```notes
4 = "Os eventos do SQLAlchemy são ganchos de persistência, não de domínio. Uma saída: a raiz guarda uma lista e o serviço de aplicação publica depois do commit."
```

```go name=ideia.md
# Fronteiras: id, evento e tradutor
- Outro agregado, **só por id**: `ClienteID int64`, não um campo `*Cliente`.
- **Uma transação muda um agregado.** O resto muda depois, cada um na sua.
- Quem avisa é o **evento de domínio**, no passado: `FaturaFechada`.
- A demora entre os dois é **consistência eventual**, combinada com o negócio.
- **Conformista**: adoto o modelo de fora como ele vem.
- **Camada anticorrupção**: um tradutor na fronteira põe o modelo de fora na minha língua, num lugar só.
```

```notes
4 = "Em Go nenhum framework publica por você: a raiz junta os eventos num slice, e o serviço de aplicação os grava numa outbox, na mesma transação."
```

```php name=ideia.md
# Fronteiras: id, evento e tradutor
- Outro agregado, **só pelo id**: `int $clienteId`, não um `#[ORM\ManyToOne]` para `Cliente`.
- **Uma transação muda um agregado.** O resto muda depois, cada um na sua.
- Quem avisa é o **evento de domínio**, no passado: `FaturaFechada`.
- A demora entre os dois é **consistência eventual**, combinada com o negócio.
- **Conformista**: adoto o modelo de fora como ele vem.
- **Camada anticorrupção**: um tradutor na fronteira põe o modelo de fora na minha língua, num lugar só.
```

```notes
4 = "Os lifecycle events do Doctrine são ganchos de persistência, não de domínio. Uma saída: a raiz guarda uma lista e o serviço de aplicação publica depois do commit."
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

```kotlin name=camada_anticorrupcao.kt
import java.math.BigDecimal

// modelo do gateway: não controlamos
data class CobrancaGateway(
    val chargeId: String,
    val amountCents: Long,
    val status: String,
    val declineCode: String? = null,
)

// a nossa língua, no contexto de Pagamentos
enum class Situacao {
    APROVADO, RECUSADO_SEM_SALDO, RECUSADO_OUTRO
}

data class Pagamento(
    val idExterno: String,
    val valor: BigDecimal,
    val situacao: Situacao,
)

// o único lugar que conhece o gateway
fun traduzir(c: CobrancaGateway): Pagamento {
    val situacao = when (c.status) {
        "succeeded", "captured" -> Situacao.APROVADO
        "declined" ->
            if (c.declineCode == "insufficient_funds")
                Situacao.RECUSADO_SEM_SALDO
            else Situacao.RECUSADO_OUTRO
        else -> throw IllegalArgumentException(
            "status desconhecido: ${c.status}")
    }
    val valor = BigDecimal.valueOf(c.amountCents, 2)
    return Pagamento(c.chargeId, valor, situacao)
}

fun main() {
    val respostas = listOf(
        CobrancaGateway("ch_1", 18000, "succeeded"),
        CobrancaGateway("ch_2", 18000, "captured"),
        CobrancaGateway("ch_3", 4990, "declined",
            "insufficient_funds"),
        CobrancaGateway("ch_4", 100, "chargeback_opened"),
    )
    for (c in respostas) {
        try {
            val p = traduzir(c)
            println("${c.status} → ${p.situacao}" +
                " R$ ${p.valor}")
        } catch (e: IllegalArgumentException) {
            println("barrado: ${e.message}")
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
25 = "Duas versões da API do gateway, um conceito nosso."
30 = "Novidade de fora é barrada aqui, não vaza para o domínio."
33 = "Centavos viram `BigDecimal` com 2 casas: `amountCents` não passa da fronteira."
```

```python name=camada_anticorrupcao.py
from dataclasses import dataclass
from decimal import Decimal
from enum import Enum, auto


# modelo do gateway: não controlamos
@dataclass(frozen=True)
class GatewayCharge:
    charge_id: str
    amount_cents: int
    status: str
    decline_code: str | None = None


# a nossa língua, no contexto de Pagamentos
class Situacao(Enum):
    APROVADO = auto()
    RECUSADO_SEM_SALDO = auto()
    RECUSADO_OUTRO = auto()


@dataclass(frozen=True)
class Pagamento:
    id_externo: str
    valor: Decimal
    status: Situacao


# o único lugar que conhece o gateway
def traduzir(c: GatewayCharge) -> Pagamento:
    match c.status:
        case "succeeded" | "captured":
            s = Situacao.APROVADO
        case "declined" if (
            c.decline_code == "insufficient_funds"
        ):
            s = Situacao.RECUSADO_SEM_SALDO
        case "declined":
            s = Situacao.RECUSADO_OUTRO
        case _:
            raise ValueError(
                f"status desconhecido: {c.status}"
            )
    valor = Decimal(c.amount_cents).scaleb(-2)
    return Pagamento(c.charge_id, valor, s)


respostas = [
    GatewayCharge("ch_1", 18000, "succeeded"),
    GatewayCharge("ch_2", 18000, "captured"),
    GatewayCharge(
        "ch_3", 4990, "declined", "insufficient_funds"
    ),
    GatewayCharge("ch_4", 100, "chargeback_opened"),
]
for c in respostas:
    try:
        p = traduzir(c)
        print(f"{c.status} → {p.status.name} R$ {p.valor}")
    except ValueError as e:
        print(f"barrado: {e}")
```

```output
succeeded → APROVADO R$ 180.00
captured → APROVADO R$ 180.00
declined → RECUSADO_SEM_SALDO R$ 49.90
barrado: status desconhecido: chargeback_opened
```

```notes
32 = "Duas versões da API do gateway, um conceito nosso."
40 = "Novidade de fora é barrada aqui, não vaza para o domínio."
44 = "Centavos viram `Decimal` com 2 casas: `amount_cents` não passa da fronteira."
```


```go name=camada_anticorrupcao.go
package main

import "fmt"

// modelo do gateway: não controlamos
type cobrancaDoGateway struct {
	chargeID    string
	amountCents int64
	status      string
	declineCode string
}

// a nossa linguagem, no contexto de Pagamentos
type Status string

const (
	Aprovado         Status = "APROVADO"
	RecusadoSemSaldo Status = "RECUSADO_SEM_SALDO"
	RecusadoOutro    Status = "RECUSADO_OUTRO"
)

type Pagamento struct {
	IDExterno string
	Centavos  int64
	Status    Status
}

// o único lugar que conhece o gateway
func traduzir(c cobrancaDoGateway) (Pagamento, error) {
	var s Status
	switch c.status {
	case "succeeded", "captured":
		s = Aprovado
	case "declined":
		s = RecusadoOutro
		if c.declineCode == "insufficient_funds" {
			s = RecusadoSemSaldo
		}
	default:
		return Pagamento{}, fmt.Errorf("status desconhecido: %s", c.status)
	}
	return Pagamento{c.chargeID, c.amountCents, s}, nil
}

func main() {
	respostas := []cobrancaDoGateway{
		{"ch_1", 18000, "succeeded", ""},
		{"ch_2", 18000, "captured", ""},
		{"ch_3", 4990, "declined", "insufficient_funds"},
		{"ch_4", 100, "chargeback_opened", ""},
	}
	for _, c := range respostas {
		p, err := traduzir(c)
		if err != nil {
			fmt.Println("barrado:", err)
			continue
		}
		fmt.Printf("%s → %s R$ %d.%02d\n",
			c.status, p.Status, p.Centavos/100, p.Centavos%100)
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
32 = "Duas versões da API do gateway, um só conceito nosso."
40 = "O que vier de novo lá de fora para aqui, não vaza para o domínio."
42 = "Os centavos seguem num `int64`, com o nosso nome: `amountCents` não passa da fronteira."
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

```php name=camada_anticorrupcao.php
<?php

declare(strict_types=1);

// modelo do gateway: não controlamos
final readonly class GatewayCharge
{
    public function __construct(
        public string $charge_id,
        public int $amount_cents,
        public string $status,
        public ?string $decline_code = null,
    ) {}
}

// a nossa língua, no contexto de Pagamentos
enum Situacao
{
    case APROVADO;
    case RECUSADO_SEM_SALDO;
    case RECUSADO_OUTRO;
}

final readonly class Pagamento
{
    public function __construct(
        public string $idExterno,
        public string $valor,
        public Situacao $situacao,
    ) {}
}

// o único lugar que conhece o gateway
function traduzir(GatewayCharge $c): Pagamento
{
    $situacao = match ($c->status) {
        'succeeded', 'captured' => Situacao::APROVADO,
        'declined' => $c->decline_code === 'insufficient_funds'
            ? Situacao::RECUSADO_SEM_SALDO
            : Situacao::RECUSADO_OUTRO,
        default => throw new UnexpectedValueException(
            "status desconhecido: {$c->status}",
        ),
    };
    $valor = bcdiv((string) $c->amount_cents, '100', 2);
    return new Pagamento($c->charge_id, $valor, $situacao);
}

$respostas = [
    new GatewayCharge('ch_1', 18000, 'succeeded'),
    new GatewayCharge('ch_2', 18000, 'captured'),
    new GatewayCharge(
        'ch_3', 4990, 'declined', 'insufficient_funds'),
    new GatewayCharge('ch_4', 100, 'chargeback_opened'),
];
foreach ($respostas as $c) {
    try {
        $p = traduzir($c);
        echo "{$c->status} → {$p->situacao->name}",
            ' R$ ', $p->valor, PHP_EOL;
    } catch (UnexpectedValueException $e) {
        echo 'barrado: ', $e->getMessage(), PHP_EOL;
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
37 = "Duas versões da API do gateway, um conceito nosso."
41 = "Novidade de fora é barrada aqui, não vaza para o domínio."
45 = "Centavos viram uma string decimal com 2 casas: `amount_cents` não passa da fronteira."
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

```python name=ideia.md
# Um juiz para dois times
A regra "quem pode transferir para quem" não é de nenhuma carteira, então um juiz a guarda.
- **Serviço de domínio**: sem estado, com nome do negócio (`PoliticaDeTransferencia`).
- **Serviço de aplicação**: `with session.begin():`, repositórios, eventos. Sem `if` de negócio.
- Limite de crédito entre contas: o serviço recebe os totais e **decide**; o agregado `LinhaDeCredito` ainda protege gastos simultâneos.
- Tente antes a raiz ou um objeto de valor: serviço para tudo deixa as entidades vazias.
```

```go name=ideia.md
# Um juiz para dois times
A regra "quem pode transferir para quem" não é de nenhuma carteira, então um juiz a guarda.
- **Serviço de domínio**: sem estado, com nome do negócio (`PoliticaDeTransferencia`).
- **Serviço de aplicação**: `db.BeginTx`, repositórios, eventos. Nenhum `if` de negócio.
- Limite de crédito entre contas: o serviço recebe os totais e **decide**; o agregado `LinhaDeCredito` ainda protege gastos simultâneos.
- Tente antes a raiz ou um objeto de valor: serviço para tudo deixa as entidades vazias.
```

```php name=ideia.md
# Um juiz para dois times
A regra "quem pode transferir para quem" não é de nenhuma carteira, então um juiz a guarda.
- **Serviço de domínio**: sem estado, com nome do negócio (`PoliticaDeTransferencia`).
- **Serviço de aplicação**: `$em->wrapInTransaction()`, repositórios, eventos. Sem `if` de negócio.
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

```kotlin name=regra_transferencia.kt
data class Conta(val dono: String, val saldo: Int)

// serviço de domínio: regra, sem estado
class PoliticaDeTransferencia {
    fun avaliar(de: Conta, para: Conta, valor: Int) = when {
        de.dono == para.dono -> "mesmo dono"
        de.saldo < valor -> "saldo insuficiente"
        else -> "permitida"
    }
}

fun main() {
    val politica = PoliticaDeTransferencia()
    val ana = Conta("ana", 5000)
    val bia = Conta("bia", 100)
    println(politica.avaliar(ana, bia, 3000))
    println(politica.avaliar(bia, ana, 3000))
}
```

```output
permitida
saldo insuficiente
```

```notes
4 = "Sem propriedade: a mesma instância atende todos os pedidos."
```

```python name=regra_transferencia.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Conta:
    dono: str
    saldo: int


# serviço de domínio: regra, sem estado
class PoliticaDeTransferencia:
    def avaliar(
        self, de: Conta, para: Conta, valor: int
    ) -> str:
        if de.dono == para.dono:
            return "mesmo dono"
        if de.saldo < valor:
            return "saldo insuficiente"
        return "permitida"


politica = PoliticaDeTransferencia()
ana = Conta("ana", 5000)
bia = Conta("bia", 100)
print(politica.avaliar(ana, bia, 3000))
print(politica.avaliar(bia, ana, 3000))
```

```output
permitida
saldo insuficiente
```

```notes
11 = "Sem atributo: a mesma instância atende todos os pedidos."
```


```go name=regra_transferencia.go
package main

import "fmt"

type Carteira struct {
	dono  string
	saldo int
}

// serviço de domínio: regra de negócio, sem estado
type PoliticaDeTransferencia struct{}

func (PoliticaDeTransferencia) Avaliar(de, para Carteira, centavos int) string {
	if de.dono == para.dono {
		return "mesmo dono"
	}
	if de.saldo < centavos {
		return "saldo insuficiente"
	}
	return "permitida"
}

func main() {
	var politica PoliticaDeTransferencia
	ana := Carteira{"ana", 5000}
	bia := Carteira{"bia", 100}
	fmt.Println(politica.Avaliar(ana, bia, 3000))
	fmt.Println(politica.Avaliar(bia, ana, 3000))
}
```

```output
permitida
saldo insuficiente
```

```notes
11 = "Sem campo: o mesmo valor atende todas as requisições."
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

```php name=regra_transferencia.php
<?php

declare(strict_types=1);

final readonly class Conta
{
    public function __construct(
        public string $dono,
        public int $saldo,
    ) {}
}

// serviço de domínio: regra, sem estado
final class PoliticaDeTransferencia
{
    public function avaliar(Conta $de, Conta $para, int $centavos): string
    {
        if ($de->dono === $para->dono) {
            return 'mesmo dono';
        }
        if ($de->saldo < $centavos) {
            return 'saldo insuficiente';
        }
        return 'permitida';
    }
}

$politica = new PoliticaDeTransferencia();
$ana = new Conta('ana', 5000);
$bia = new Conta('bia', 100);
echo $politica->avaliar($ana, $bia, 3000), PHP_EOL;
echo $politica->avaliar($bia, $ana, 3000), PHP_EOL;
```

```output
permitida
saldo insuficiente
```

```notes
14 = "Sem propriedade: a mesma instância atende todos os pedidos."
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

```python name=ideia.md
# A pasta inteira, não folhas soltas
O arquivo entrega a pasta completa e a recebe completa.
- `PedidoRepository` sim; `ItemDoPedidoRepository` não: item salvo sozinho pula as regras da raiz.
- Dentro: `relationship(cascade="all, delete-orphan")`, então tirar da lista apaga a linha.
- Entre agregados: nunca faça cascade para outra raiz; apagar levaria dados alheios.
- `DetachedInstanceError`: a sessão fechou. Carregue na consulta com `selectinload` ou `joinedload`.
- Relatório não pede repositório por tabela: consulte um modelo de leitura.
```

```go name=ideia.md
# A pasta inteira, não folhas soltas
O arquivo entrega a pasta completa e a recebe completa.
- `PedidoRepository` sim; `ItemDoPedidoRepository` não: item salvo sozinho pula as regras da raiz.
- Dentro: o `Salvar` grava a raiz e os filhos numa transação e apaga as linhas dos filhos que saíram do slice.
- Entre: o repositório de uma raiz nunca apaga outra raiz; levaria dados de outro.
- Nada carrega sozinho depois: o repositório da raiz busca o que precisa, com um `JOIN` ou mais uma consulta.
- Relatório não pede repositório por tabela: consulte um modelo de leitura.
```

```php name=ideia.md
# A pasta inteira, não folhas soltas
O arquivo entrega a pasta completa e a recebe completa.
- `PedidoRepository` sim; `ItemDoPedidoRepository` não: item salvo sozinho pula as regras da raiz.
- Dentro: `cascade: ['persist', 'remove']` e `orphanRemoval: true`, então tirar da lista apaga a linha.
- Entre agregados: nunca faça cascade para outra raiz; apagar levaria dados alheios.
- Coleção lazy consulta no primeiro acesso: numa lista de raízes, isso é N+1. Use um fetch join.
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

```kotlin name=agregado_inteiro.kt
class Lista(val id: String, faixas: List<String>) {
    val faixas = faixas.toMutableList()
}

// um repositório da raiz; nenhum das faixas
class Listas {
    private val linhas =
        mutableMapOf<String, List<String>>()

    fun salvar(l: Lista) {
        linhas[l.id] = l.faixas.toList()
    }

    fun porId(id: String) = Lista(id, linhas.getValue(id))
}

fun main() {
    val repo = Listas()
    repo.salvar(Lista("p1",
        listOf("intro", "solo", "outro")))
    val lida = repo.porId("p1")
    lida.faixas.remove("solo")
    println("antes de salvar:  ${repo.porId("p1").faixas}")
    repo.salvar(lida)
    println("depois de salvar: ${repo.porId("p1").faixas}")
}
```

```output
antes de salvar:  [intro, solo, outro]
depois de salvar: [intro, outro]
```

```notes
6 = "O repositório fala em listas, nunca em faixas soltas."
```

```python name=agregado_inteiro.py
class Lista:
    def __init__(
        self, id_lista: str, faixas: list[str]
    ) -> None:
        self.id = id_lista
        self.faixas = list(faixas)


# um repositório da raiz; nenhum das faixas
class Listas:
    def __init__(self) -> None:
        self.linhas: dict[str, tuple[str, ...]] = {}

    def salvar(self, p: Lista) -> None:
        self.linhas[p.id] = tuple(p.faixas)

    def por_id(self, id_lista: str) -> Lista:
        return Lista(
            id_lista, list(self.linhas[id_lista])
        )


repo = Listas()
repo.salvar(Lista("p1", ["intro", "solo", "outro"]))
lida = repo.por_id("p1")
lida.faixas.remove("solo")
print(f"antes de salvar:  {repo.por_id('p1').faixas}")
repo.salvar(lida)
print(f"depois de salvar: {repo.por_id('p1').faixas}")
```

```output
antes de salvar:  ['intro', 'solo', 'outro']
depois de salvar: ['intro', 'outro']
```

```notes
10 = "O repositório fala em listas, nunca em faixas soltas."
```


```go name=agregado_inteiro.go
package main

import (
	"fmt"
	"slices"
)

type Playlist struct {
	id     string
	faixas []string
}

// um repositório para a raiz; nenhum para faixas
type Playlists map[string][]string

func (r Playlists) Salvar(p Playlist) {
	r[p.id] = slices.Clone(p.faixas)
}

func (r Playlists) PorID(id string) Playlist {
	return Playlist{id, slices.Clone(r[id])}
}

func main() {
	repo := Playlists{}
	repo.Salvar(Playlist{"p1", []string{"intro", "solo", "final"}})
	carregada := repo.PorID("p1")
	carregada.faixas = slices.DeleteFunc(carregada.faixas,
		func(f string) bool { return f == "solo" })
	fmt.Println("antes de salvar: ", repo.PorID("p1").faixas)
	repo.Salvar(carregada)
	fmt.Println("depois de salvar:", repo.PorID("p1").faixas)
}
```

```output
antes de salvar:  [intro solo final]
depois de salvar: [intro final]
```

```notes
14 = "O repositório fala em playlists inteiras, nunca em uma faixa solta."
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

```php name=agregado_inteiro.php
<?php

declare(strict_types=1);

final class Lista
{
    /** @param list<string> $faixas */
    public function __construct(
        public readonly string $id,
        public array $faixas,
    ) {}
}

// um repositório da raiz; nenhum das faixas
final class Listas
{
    /** @var array<string, list<string>> */
    private array $linhas = [];

    public function salvar(Lista $l): void
    {
        $this->linhas[$l->id] = $l->faixas;
    }

    public function porId(string $id): Lista
    {
        return new Lista($id, $this->linhas[$id]);
    }
}

/** @param list<string> $faixas */
function mostra(array $faixas): string
{
    return '[' . implode(', ', $faixas) . ']';
}

$repo = new Listas();
$repo->salvar(new Lista('p1', ['intro', 'solo', 'outro']));
$lida = $repo->porId('p1');
$lida->faixas = array_values(
    array_diff($lida->faixas, ['solo']),
);
echo 'antes de salvar:  ', mostra($repo->porId('p1')->faixas), PHP_EOL;
$repo->salvar($lida);
echo 'depois de salvar: ', mostra($repo->porId('p1')->faixas), PHP_EOL;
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

```kotlin name=ideia.md
# Certidão de nascimento sai uma vez
Mostrar a certidão de novo não é um novo nascimento.
- `Pedido()` mais cinco `var` preenchidas depois deixa um pedido pela metade que alguém pode salvar.
- **Método de fábrica na raiz**: `leilao.darLance(...)` cria o lance com as regras do leilão.
- **Fábrica separada**: muitos colaboradores, ou vários tipos a escolher.
- **Reconstituição** (do banco) não pode gerar evento de "criado" nem aplicar o limite de hoje a registro antigo.
```

```python name=ideia.md
# Certidão de nascimento sai uma vez
Mostrar a certidão de novo não é um novo nascimento.
- `Pedido()` mais cinco atribuições deixa um pedido pela metade que alguém pode salvar.
- **Método de fábrica na raiz**: `leilao.dar_lance(...)` cria o lance com as regras do leilão.
- **Fábrica separada**: muitos colaboradores, ou vários tipos a escolher.
- **Reconstituição** (do banco) não pode gerar evento de "criado" nem aplicar o limite de hoje a registro antigo.
```

```php name=ideia.md
# Certidão de nascimento sai uma vez
Mostrar a certidão de novo não é um novo nascimento.
- `new Pedido()` mais cinco setters deixa um pedido pela metade que alguém pode salvar.
- **Método de fábrica na raiz**: `$leilao->darLance(...)` cria o lance com as regras do leilão.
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

```kotlin name=nascer_e_carregar.kt
class Emprestimo private constructor(
    val livro: String,
    val dias: Int,
) {
    val eventos = mutableListOf<String>()

    companion object {
        // criação: valida as regras de hoje
        fun abrir(livro: String, dias: Int): Emprestimo {
            require(dias <= 14) { "no máximo 14 dias" }
            val novo = Emprestimo(livro, dias)
            novo.eventos += "EmprestimoAberto"
            return novo
        }

        // reconstituição: isso já aconteceu
        fun restaurar(livro: String, dias: Int) =
            Emprestimo(livro, dias)
    }
}

fun main() {
    println("novo: " +
        Emprestimo.abrir("Duna", 7).eventos)
    println("carregado: " +
        Emprestimo.restaurar("Duna", 30).eventos)
    try {
        Emprestimo.abrir("Duna", 30)
    } catch (e: IllegalArgumentException) {
        println("recusado: ${e.message}")
    }
}
```

```output
novo: [EmprestimoAberto]
carregado: []
recusado: no máximo 14 dias
```

```notes
9 = "Único jeito de criar um empréstimo: valida e registra o evento."
17 = "Sem validar, sem evento: o empréstimo já existe."
```

```python name=nascer_e_carregar.py
class Emprestimo:
    def __init__(self, livro: str, dias: int) -> None:
        self.livro = livro
        self.dias = dias
        self.eventos: list[str] = []

    # criação: valida as regras de hoje
    @classmethod
    def abrir(cls, livro: str, dias: int) -> "Emprestimo":
        if dias > 14:
            raise ValueError("no máximo 14 dias")
        novo = cls(livro, dias)
        novo.eventos.append("EmprestimoAberto")
        return novo

    # reconstituição: isso já aconteceu
    @classmethod
    def restaurar(
        cls, livro: str, dias: int
    ) -> "Emprestimo":
        return cls(livro, dias)


print(f"novo: {Emprestimo.abrir('Duna', 7).eventos}")
print(
    f"carregado: {Emprestimo.restaurar('Duna', 30).eventos}"
)
try:
    Emprestimo.abrir("Duna", 30)
except ValueError as e:
    print(f"recusado: {e}")
```

```output
novo: ['EmprestimoAberto']
carregado: []
recusado: no máximo 14 dias
```

```notes
9 = "Quem cria um empréstimo chama este: ele valida e registra o evento."
18 = "Sem validar, sem evento: o empréstimo já existe."
```


```go name=nascer_e_carregar.go
package main

import (
	"errors"
	"fmt"
)

type Emprestimo struct {
	livro   string
	dias    int
	eventos []string
}

// criação: confere as regras de hoje
func AbrirEmprestimo(livro string, dias int) (*Emprestimo, error) {
	if dias > 14 {
		return nil, errors.New("no máximo 14 dias")
	}
	e := &Emprestimo{livro: livro, dias: dias}
	e.eventos = append(e.eventos, "EmprestimoAberto")
	return e, nil
}

// reconstituição: já aconteceu
func RestaurarEmprestimo(livro string, dias int) *Emprestimo {
	return &Emprestimo{livro: livro, dias: dias}
}

func main() {
	novo, _ := AbrirEmprestimo("Duna", 7)
	fmt.Println("novo:", novo.eventos)
	fmt.Println("carregado:", RestaurarEmprestimo("Duna", 30).eventos)
	if _, err := AbrirEmprestimo("Duna", 30); err != nil {
		fmt.Println("recusado:", err)
	}
}
```

```output
novo: [EmprestimoAberto]
carregado: []
recusado: no máximo 14 dias
```

```notes
15 = "O caminho de um empréstimo novo: confere e registra o evento."
26 = "Sem conferir e sem evento: o empréstimo já existe."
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

```php name=nascer_e_carregar.php
<?php

declare(strict_types=1);

final class Emprestimo
{
    /** @var list<string> */
    public array $eventos = [];

    private function __construct(
        public readonly string $livro,
        public readonly int $dias,
    ) {}

    // criação: valida as regras de hoje
    public static function abrir(string $livro, int $dias): self
    {
        if ($dias > 14) {
            throw new InvalidArgumentException('no máximo 14 dias');
        }
        $novo = new self($livro, $dias);
        $novo->eventos[] = 'EmprestimoAberto';
        return $novo;
    }

    // reconstituição: isso já aconteceu
    public static function restaurar(string $livro, int $dias): self
    {
        return new self($livro, $dias);
    }
}

function mostra(Emprestimo $novo): string
{
    return '[' . implode(', ', $novo->eventos) . ']';
}

echo 'novo: ', mostra(Emprestimo::abrir('Duna', 7)), PHP_EOL;
echo 'carregado: ', mostra(Emprestimo::restaurar('Duna', 30)), PHP_EOL;
try {
    Emprestimo::abrir('Duna', 30);
} catch (InvalidArgumentException $e) {
    echo 'recusado: ', $e->getMessage(), PHP_EOL;
}
```

```output
novo: [EmprestimoAberto]
carregado: []
recusado: no máximo 14 dias
```

```notes
16 = "Único jeito de criar um empréstimo: valida e registra o evento."
27 = "Sem validar, sem evento: o empréstimo já existe."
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

```kotlin name=reserva_de_email.kt
fun main() {
    val email = "ana@loja.com"

    // consultar antes: tabela sem UNIQUE
    val usuarios = mutableListOf<String>()
    val livreA = email !in usuarios
    val livreB = email !in usuarios
    if (livreA) usuarios += email // req A
    if (livreB) usuarios += email // req B
    println("consulta antes: $usuarios")

    // chave única: o e-mail é a identidade
    val reservas = mutableMapOf<String, String>()
    for (req in listOf("req A", "req B")) {
        val dono = reservas.putIfAbsent(email, req)
        val fim = dono?.let { "já cadastrado por $it" }
            ?: "reservou"
        println("$req → $fim")
    }
}
```

```output
consulta antes: [ana@loja.com, ana@loja.com]
req A → reservou
req B → já cadastrado por req A
```

```notes
15 = "É o papel do UNIQUE: a colisão acontece na gravação, não na consulta."
```

```python name=reserva_de_email.py
email = "ana@loja.com"

# consultar antes: tabela sem UNIQUE
usuarios: list[str] = []
livre_a = email not in usuarios
livre_b = email not in usuarios
if livre_a:
    usuarios.append(email)  # req A
if livre_b:
    usuarios.append(email)  # req B
print(f"consulta antes: {usuarios}")

# chave única: o e-mail é a identidade
reservas: dict[str, str] = {}
for req in ["req A", "req B"]:
    dono = reservas.setdefault(email, req)
    print(
        f"{req} → "
        + (
            "reservou"
            if dono == req
            else f"já cadastrado por {dono}"
        )
    )
```

```output
consulta antes: ['ana@loja.com', 'ana@loja.com']
req A → reservou
req B → já cadastrado por req A
```

```notes
16 = "É o papel do UNIQUE: a colisão acontece na gravação, não na consulta."
```


```go name=reserva_de_email.go
package main

import (
	"fmt"
	"slices"
)

func main() {
	email := "ana@loja.com"

	// consultar antes: tabela sem UNIQUE
	var usuarios []string
	livreA := !slices.Contains(usuarios, email)
	livreB := !slices.Contains(usuarios, email)
	if livreA {
		usuarios = append(usuarios, email) // req A
	}
	if livreB {
		usuarios = append(usuarios, email) // req B
	}
	fmt.Println("consultar antes:", usuarios)

	// chave única: o email é a identidade
	reservas := map[string]string{}
	for _, req := range []string{"req A", "req B"} {
		if dono, ocupado := reservas[email]; ocupado {
			fmt.Println(req, "→ já cadastrado por", dono)
			continue
		}
		reservas[email] = req
		fmt.Println(req, "→ reservado")
	}
}
```

```output
consultar antes: [ana@loja.com ana@loja.com]
req A → reservado
req B → já cadastrado por req A
```

```notes
30 = "Faz o papel do UNIQUE: a colisão aparece na gravação. Um map de Go dividido entre goroutines também pede um `sync.Mutex` em volta de conferir e gravar."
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

```php name=reserva_de_email.php
<?php

declare(strict_types=1);

final class TabelaUsuarios // sem UNIQUE
{
    /** @var list<string> */
    public array $emails = [];

    public function has(string $email): bool
    {
        return in_array($email, $this->emails, true);
    }
}

final class Reservas // chave única: o e-mail
{
    /** @var array<string, string> */
    private array $donos = [];

    /** devolve quem já tinha a chave, ou null */
    public function putIfAbsent(string $email, string $dono): ?string
    {
        $atual = $this->donos[$email] ?? null;
        $this->donos[$email] = $atual ?? $dono;
        return $atual;
    }
}

$email = 'ana@loja.com';

// consultar antes: tabela sem UNIQUE
$usuarios = new TabelaUsuarios();
$livreA = !$usuarios->has($email);
$livreB = !$usuarios->has($email);
if ($livreA) {
    $usuarios->emails[] = $email; // req A
}
if ($livreB) {
    $usuarios->emails[] = $email; // req B
}
echo 'consulta antes: [', implode(', ', $usuarios->emails), ']', PHP_EOL;

// chave única: o e-mail é a identidade
$reservas = new Reservas();
foreach (['req A', 'req B'] as $req) {
    $dono = $reservas->putIfAbsent($email, $req);
    echo "$req → ", $dono === null
        ? 'reservou'
        : "já cadastrado por $dono", PHP_EOL;
}
```

```output
consulta antes: [ana@loja.com, ana@loja.com]
req A → reservou
req B → já cadastrado por req A
```

```notes
47 = "É o papel do UNIQUE: a colisão acontece na gravação, não na consulta."
```

## evento-para-fora.md

```md
# Do evento de domínio ao outro serviço
- **Evento de domínio** usa o modelo interno e muda com ele. **Evento de integração** é contrato: esquema, versão, consumidores que não controlo.
- O `AbstractAggregateRoot` publica em memória no `save()`. Antes do commit, pode sair evento de rollback; depois, um crash perde o evento.
- Saída: outbox na mesma transação, ou o registro de publicação do Spring Modulith. Detalhes em Entrega garantida.
- "Deixa a gente ler suas tabelas?" Não: **serviço aberto com linguagem publicada**, uma API ou eventos com esquema documentado.
```

```python name=evento-para-fora.md
# Do evento de domínio ao outro serviço
- **Evento de domínio** usa o modelo interno e muda com ele. **Evento de integração** é contrato: esquema, versão, consumidores que não controlo.
- Os eventos que a raiz junta numa lista ficam em memória. Publicados antes do commit, pode sair evento de rollback; depois, um crash perde o evento.
- Saída: outbox na mesma transação. Detalhes em Entrega garantida.
- "Deixa a gente ler suas tabelas?" Não: **serviço aberto com linguagem publicada**, uma API ou eventos com esquema documentado.
```

```go name=evento-para-fora.md
# Do evento de domínio ao outro serviço
- **Evento de domínio** usa o modelo interno e muda com ele. **Evento de integração** é contrato: esquema, versão, consumidores que não controlo.
- Um handler chamado em memória, no mesmo processo: antes do commit, pode sair um evento desfeito; depois, uma queda perde o evento.
- Saída: outbox na mesma transação. Detalhes em Entrega garantida.
- "Deixa a gente ler suas tabelas?" Não: **serviço aberto com linguagem publicada**, uma API ou eventos com esquema documentado.
```

```php name=evento-para-fora.md
# Do evento de domínio ao outro serviço
- **Evento de domínio** usa o modelo interno e muda com ele. **Evento de integração** é contrato: esquema, versão, consumidores que não controlo.
- Os eventos que a raiz junta num array ficam em memória. Publicados antes do commit, pode sair evento de rollback; depois, um crash perde o evento.
- Saída: outbox na mesma transação. Detalhes em Entrega garantida.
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
