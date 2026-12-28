+++
title = "Design de código: smells e como evitá-los"
npc = "Marceneira Olímpia Formão"
hello = [
  "Madeira empenada a gente sente na mão antes de ver.",
  "Com código é igual: o cheiro aparece enquanto você ainda está escrevendo.",
]
after = "Agora, antes de salvar o arquivo, pergunte quanto a próxima mudança vai custar."

[techniques.price-the-next-change]
name = "Pesar a próxima mudança"
desc = "Julgue um cheiro pelo que ele encarece: onde o código muda muito, arrume primeiro; onde não muda, pode esperar."

[techniques.split-by-reason]
name = "Separar por motivo de mudar"
desc = "Método longo e classe grande se cortam onde os motivos de mudar se separam, com um nome para cada parte."

[techniques.give-values-a-type]
name = "Dar tipo ao valor"
desc = "Valores que andam juntos, ou que têm regra própria, viram um tipo que valida ao nascer."

[techniques.behavior-with-its-data]
name = "Levar o comportamento ao dado"
desc = "Quando um método vive pedindo dados a outro objeto, mova a conta para lá e peça o resultado."

[techniques.one-home-per-rule]
name = "Uma casa para cada regra"
desc = "Uma decisão, um lugar: regra copiada ou espalhada ganha um dono. Código parecido de regras diferentes fica separado."

[techniques.delete-what-nobody-uses]
name = "Apagar o que ninguém usa"
desc = "Código morto, ganchos para um futuro hipotético e comentários que traduzem código ruim saem."

[techniques.pin-then-step]
name = "Fixar e andar em passos curtos"
desc = "Antes de mexer, um teste registra o que o código faz hoje. Depois, um passo pequeno por vez, sempre no verde."

[techniques.type-per-variant]
name = "Um tipo por variante"
desc = "Um condicional repetido sobre o mesmo tipo vira uma implementação por variante."
+++

# Cheiro é custo de mudança

- Um code smell é um sinal de que mudar aquele trecho vai custar caro.
- Não é erro nem questão de gosto: o código roda.
- A conta chega na próxima alteração.

## ideia.md

```md
# Cheiro é custo de mudança
- Um **code smell** (cheiro) é uma forma no código que costuma tornar a mudança lenta ou arriscada. O programa funciona.
- **Ao escrever**, imagine o próximo pedido provável: quantos lugares você abriria, e quanto precisaria entender antes?
- **Ao revisar**, troque "está feio" por uma consequência: "para mudar o desconto, é preciso ler o envio de e-mail".
- Cheiro é pista, não sentença. Às vezes a forma estranha é a mais clara.
- O custo pesa onde o código **muda**. O histórico do repositório mostra onde isso acontece.
```

```panel
kind = "table"
title = "Gosto ou custo"
header = ["Queixa", "O que dizer no lugar"]
rows = [
  ["não gosto", "qual mudança fica cara"],
  ["está grande", "o que preciso ler para mexer"],
  ["está confuso", "qual erro é fácil cometer"],
]
```

# Inchaços

- Método longo, classe grande e lista longa de parâmetros crescem um pouco por vez.
- Grupos de dados e obsessão por primitivos escondem um conceito sem nome.

## ideia.md

```md
# Inchaços
- **Método longo**: ao escrever um comentário para abrir um bloco, extraia o bloco e use o comentário como nome.
- **Classe grande** (*god class*): métodos que usam campos diferentes e mudam por pedidos diferentes são classes diferentes.
- **Lista longa de parâmetros**: no quarto argumento, pergunte quais andam juntos.
- **Grupo de dados** (*data clump*): os mesmos três campos em várias assinaturas pedem um tipo.
- **Obsessão por primitivos**: e-mail como `String`, dinheiro como `double`. O compilador aceita trocar um pelo outro.
- O conserto é um tipo pequeno que valida ao nascer, o **value object** do DDD. Em Java, um `record`.
```

```go name=ideia.md
# Inchaços
- **Método longo**: quando você escreve um comentário para abrir um bloco, extraia o bloco e use o comentário como nome.
- **Tipo grande** (a *god class* de outras linguagens): métodos que usam campos diferentes e mudam por pedidos diferentes pertencem a tipos diferentes.
- **Lista longa de parâmetros**: no quarto argumento, pergunte quais andam juntos.
- **Grupo de dados**: os mesmos três campos em várias assinaturas pedem um tipo.
- **Obsessão por primitivos**: e-mail como `string`, dinheiro como `float64`. O compilador deixa passar um onde se queria o outro.
- O conserto é um tipo pequeno que valida ao nascer, o **value object** do DDD. Em Go, um struct com campos não exportados e uma função construtora que devolve um `error`.
```

```python name=ideia.md
# Inchaços
- **Método longo**: ao escrever um comentário para abrir um bloco, extraia o bloco e use o comentário como nome.
- **Classe grande** (*god class*): métodos que usam campos diferentes e mudam por pedidos diferentes são classes diferentes.
- **Lista longa de parâmetros**: no quarto argumento, pergunte quais andam juntos.
- **Grupo de dados** (*data clump*): os mesmos três campos em várias assinaturas pedem um tipo.
- **Obsessão por primitivos**: e-mail como `str`, dinheiro como `float`. Um passa pelo outro sem erro.
- O conserto é um tipo pequeno que valida ao nascer, o **value object** do DDD. Em Python, um `@dataclass(frozen=True)` que confere no `__post_init__`. A execução não confere os type hints: quem os confere é um checador, como o mypy.
```

```typescript name=ideia.md
# Inchaços
- **Método longo**: ao escrever um comentário para abrir um bloco, extraia o bloco e use o comentário como nome.
- **Classe grande** (*god class*): métodos que usam campos diferentes e mudam por pedidos diferentes são classes diferentes.
- **Lista longa de parâmetros**: no quarto argumento, pergunte quais andam juntos.
- **Grupo de dados** (*data clump*): os mesmos três campos em várias assinaturas pedem um tipo.
- **Obsessão por primitivos**: e-mail e nome como `string`, preço e quantidade como `number`. Um passa pelo outro sem erro.
- O conserto é um tipo pequeno que valida ao nascer, o **value object** do DDD. Em TypeScript, uma classe que confere no construtor e guarda o valor num campo `#`, para um objeto parecido não passar por ela.
```

```kotlin name=ideia.md
# Inchaços
- **Método longo**: ao escrever um comentário para abrir um bloco, extraia o bloco e use o comentário como nome.
- **Classe grande** (*god class*): métodos que usam campos diferentes e mudam por pedidos diferentes são classes diferentes.
- **Lista longa de parâmetros**: no quarto argumento, pergunte quais andam juntos.
- **Grupo de dados** (*data clump*): os mesmos três campos em várias assinaturas pedem um tipo.
- **Obsessão por primitivos**: e-mail e nome como `String`, preço e quantidade como `Int`. Um passa pelo outro sem erro.
- O conserto é um tipo pequeno que valida ao nascer, o **value object** do DDD. Em Kotlin, um `value class` para um valor só ou um `data class` para o grupo, com `require` no bloco `init`.
```

```panel
kind = "table"
title = "Sinal e saída"
header = ["Sinal", "Saída"]
rows = [
  ["bloco com comentário", "extrair método"],
  ["campos em dois grupos", "extrair classe"],
  ["argumentos vizinhos", "objeto de parâmetro"],
]
```

## Convites.java

```java
public class Convites {
    record Email(String valor) {
        Email {
            if (!valor.contains("@")) throw new IllegalArgumentException("email invalido: " + valor);
        }
    }

    static String convidar(String nome, String email) {
        return "convite para " + email + " (" + nome + ")";
    }

    static String convidarTipado(String nome, Email email) {
        return "convite para " + email.valor() + " (" + nome + ")";
    }

    public static void main(String[] args) {
        System.out.println(convidar("lia@clube.org", "Lia Prado"));
        try {
            System.out.println(convidarTipado("lia@clube.org", new Email("Lia Prado")));
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
convite para Lia Prado (lia@clube.org)
email invalido: Lia Prado
```

```notes
4 = "A regra do formato mora no tipo."
17 = "Duas String trocadas: compila e sai errado."
19 = "Com o tipo, o texto errado nem vira Email."
```

```go name=convites.go
package main

import (
	"fmt"
	"strings"
)

type Email struct{ valor string }

func NovoEmail(valor string) (Email, error) {
	if !strings.Contains(valor, "@") {
		return Email{}, fmt.Errorf("e-mail inválido: %s", valor)
	}
	return Email{valor}, nil
}

func convidar(nome, email string) string {
	return "convite para " + email + " (" + nome + ")"
}

func convidarTipado(nome string, email Email) string {
	return "convite para " + email.valor + " (" + nome + ")"
}

func main() {
	fmt.Println(convidar("lia@clube.org", "Lia Prado"))
	email, err := NovoEmail("Lia Prado")
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(convidarTipado("lia@clube.org", email))
}
```

```output
convite para Lia Prado (lia@clube.org)
e-mail inválido: Lia Prado
```

```notes
11 = "A regra do formato mora no construtor."
26 = "Duas strings trocadas: compila e sai errado."
27 = "Com o construtor, o texto errado é recusado."
```

```python name=convites.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Email:
    valor: str

    def __post_init__(self) -> None:
        if "@" not in self.valor:
            raise ValueError(f"email invalido: {self.valor}")


def convidar(nome: str, email: str) -> str:
    return f"convite para {email} ({nome})"


def convidar_tipado(nome: str, email: Email) -> str:
    return f"convite para {email.valor} ({nome})"


print(convidar("lia@clube.org", "Lia Prado"))
try:
    print(convidar_tipado("lia@clube.org", Email("Lia Prado")))
except ValueError as erro:
    print(erro)
```

```output
convite para Lia Prado (lia@clube.org)
email invalido: Lia Prado
```

```notes
9 = "A regra do formato mora no tipo: roda quando o objeto é criado."
21 = "Duas strings trocadas: roda e sai errado."
23 = "Com o tipo, o texto errado nem vira Email."
```

```typescript name=convites.ts
class Email {
  readonly #valor: string;

  constructor(valor: string) {
    if (!valor.includes("@")) throw new Error(`email inválido: ${valor}`);
    this.#valor = valor;
  }

  get valor(): string {
    return this.#valor;
  }
}

function convidar(nome: string, email: string): string {
  return `convite para ${email} (${nome})`;
}

function convidarTipado(nome: string, email: Email): string {
  return `convite para ${email.valor} (${nome})`;
}

console.log(convidar("lia@clube.org", "Lia Prado"));
try {
  console.log(convidarTipado("lia@clube.org", new Email("Lia Prado")));
} catch (erro) {
  if (!(erro instanceof Error)) throw erro;
  console.log(erro.message);
}
```

```output
convite para Lia Prado (lia@clube.org)
email inválido: Lia Prado
```

```notes
5 = "A regra do formato mora no tipo."
22 = "Duas strings trocadas: compila e sai errado."
24 = "Com o tipo, o texto errado nem vira Email."
```

```kotlin name=convites.kt
@JvmInline
value class Email(val valor: String) {
    init {
        require("@" in valor) { "e-mail inválido: $valor" }
    }
}

fun convidar(nome: String, email: String) =
    "convite para $email ($nome)"

fun convidarTipado(nome: String, email: Email) =
    "convite para ${email.valor} ($nome)"

fun main() {
    println(convidar("lia@clube.org", "Lia Prado"))
    try {
        println(convidarTipado("lia@clube.org", Email("Lia Prado")))
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
convite para Lia Prado (lia@clube.org)
e-mail inválido: Lia Prado
```

```notes
4 = "A regra do formato mora no tipo."
15 = "Duas String trocadas: compila e sai errado."
17 = "Com o tipo, o texto errado nem vira Email."
```

## incidente-reserva.log

{{quiz:c2-incident-1}}

# Quem muda junto mora junto

- Uma mudança espalhada ou uma classe puxada por vários lados atrapalham quem altera.
- Acopladores: um código que sabe demais sobre o interior de outro.

## ideia.md

```md
# Impedidores de mudança e acopladores
- **Cirurgia de espingarda** (*shotgun surgery*): uma decisão, muitas edições. Ao copiar um `if` para um segundo arquivo, pare e dê a ele um dono.
- **Mudança divergente**: uma classe editada por motivos sem relação. Separe por motivo.
- **Inveja de funcionalidade** (*feature envy*): um método usa mais dados do vizinho que os próprios. Mova a conta.
- **Cadeia de mensagens** (*message chain*): `a.b().c().d()` prende o chamador a todo o caminho. Peça o que precisa ao objeto mais próximo.
- **Intimidade inapropriada**: ler ou alterar campos internos de outra classe. Dê a ela uma operação com nome.
```

```panel
kind = "table"
title = "Dois opostos"
header = ["Cheiro", "Sintoma", "Direção"]
rows = [
  ["espingarda", "um pedido, vários arquivos", "juntar"],
  ["divergente", "um arquivo, vários pedidos", "separar"],
]
```

## Mensalidade.java

```java
public class Mensalidade {
    record Plano(int base, int porAulaExtra, int aulasInclusas) {
        int valorDoMes(int aulas) {
            return base + Math.max(0, aulas - aulasInclusas) * porAulaExtra;
        }
    }

    // antes: a fatura abre o plano e faz a conta dele
    static int valorNaFatura(Plano plano, int aulas) {
        int extras = Math.max(0, aulas - plano.aulasInclusas());
        return plano.base() + extras * plano.porAulaExtra();
    }

    public static void main(String[] args) {
        Plano plano = new Plano(9000, 1500, 8);
        System.out.println("antes:  " + valorNaFatura(plano, 11));
        System.out.println("depois: " + plano.valorDoMes(11));
    }
}
```

```output
antes:  13500
depois: 13500
```

```notes
4 = "A conta usa os campos do próprio plano."
10 = "Inveja: três leituras de outro objeto."
17 = "Mesmo resultado, com um só dono."
```

```go name=mensalidade.go
package main

import "fmt"

type Plano struct{ Base, PorAulaExtra, AulasInclusas int }

func (p Plano) ValorDoMes(aulas int) int {
	return p.Base + max(0, aulas-p.AulasInclusas)*p.PorAulaExtra
}

// antes: a fatura abre o plano e faz a conta dele
func valorNaFatura(plano Plano, aulas int) int {
	extras := max(0, aulas-plano.AulasInclusas)
	return plano.Base + extras*plano.PorAulaExtra
}

func main() {
	plano := Plano{Base: 9000, PorAulaExtra: 1500, AulasInclusas: 8}
	fmt.Println("antes: ", valorNaFatura(plano, 11))
	fmt.Println("depois:", plano.ValorDoMes(11))
}
```

```output
antes:  13500
depois: 13500
```

```notes
8 = "A conta usa os campos do próprio plano."
13 = "Inveja: três leituras dos dados de outro tipo."
20 = "Mesmo resultado, com um só dono."
```

```python name=mensalidade.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Plano:
    base: int
    por_aula_extra: int
    aulas_inclusas: int

    def valor_do_mes(self, aulas: int) -> int:
        extras = max(0, aulas - self.aulas_inclusas)
        return self.base + extras * self.por_aula_extra


# antes: a fatura abre o plano e faz a conta dele
def valor_na_fatura(plano: Plano, aulas: int) -> int:
    extras = max(0, aulas - plano.aulas_inclusas)
    return plano.base + extras * plano.por_aula_extra


plano = Plano(base=9000, por_aula_extra=1500, aulas_inclusas=8)
print("antes: ", valor_na_fatura(plano, 11))
print("depois:", plano.valor_do_mes(11))
```

```output
antes:  13500
depois: 13500
```

```notes
11 = "A conta usa os campos do próprio plano."
17 = "Inveja: três leituras de outro objeto."
23 = "Mesmo resultado, com um só dono."
```

```typescript name=mensalidade.ts
class Plano {
  readonly base: number;
  readonly porAulaExtra: number;
  readonly aulasInclusas: number;

  constructor(base: number, porAulaExtra: number, aulasInclusas: number) {
    this.base = base;
    this.porAulaExtra = porAulaExtra;
    this.aulasInclusas = aulasInclusas;
  }

  valorDoMes(aulas: number): number {
    const extras = Math.max(0, aulas - this.aulasInclusas);
    return this.base + extras * this.porAulaExtra;
  }
}

// antes: a fatura abre o plano e faz a conta dele
function valorNaFatura(plano: Plano, aulas: number): number {
  const extras = Math.max(0, aulas - plano.aulasInclusas);
  return plano.base + extras * plano.porAulaExtra;
}

const plano = new Plano(9000, 1500, 8);
console.log("antes: ", valorNaFatura(plano, 11));
console.log("depois:", plano.valorDoMes(11));
```

```output
antes:  13500
depois: 13500
```

```notes
13 = "A conta usa os campos do próprio plano."
20 = "Inveja: três leituras de outro objeto."
26 = "Mesmo resultado, com um só dono."
```

```kotlin name=mensalidade.kt
data class Plano(
    val base: Int,
    val porAulaExtra: Int,
    val aulasInclusas: Int,
) {
    fun valorDoMes(aulas: Int) =
        base + maxOf(0, aulas - aulasInclusas) * porAulaExtra
}

// antes: a fatura abre o plano e faz a conta dele
fun valorNaFatura(plano: Plano, aulas: Int): Int {
    val extras = maxOf(0, aulas - plano.aulasInclusas)
    return plano.base + extras * plano.porAulaExtra
}

fun main() {
    val plano = Plano(base = 9000, porAulaExtra = 1500, aulasInclusas = 8)
    println("antes:  ${valorNaFatura(plano, 11)}")
    println("depois: ${plano.valorDoMes(11)}")
}
```

```output
antes:  13500
depois: 13500
```

```notes
7 = "A conta usa os campos do próprio plano."
12 = "Inveja: três leituras de outro objeto."
19 = "Mesmo resultado, com um só dono."
```

## incidente-moeda.txt

{{quiz:c3-incident-1}}

# Sobras

- Código duplicado, morto ou feito para um futuro que não veio custa leitura.
- Um comentário pode esconder um nome que falta.

## ideia.md

```md
# Sobras
- **Duplicação**: o problema é o mesmo **conhecimento** em dois lugares. Ao mudar a regra, um deles fica para trás.
- Trechos iguais por coincidência, de regras diferentes, podem seguir separados: juntá-los amarra mudanças sem relação.
- **Código morto**: apague. O controle de versão guarda.
- **Generalidade especulativa**: interface com uma implementação e parâmetro que ninguém passa, criados "por via das dúvidas". Escreva quando o segundo caso chegar.
- **Comentário como desodorante**: se ele traduz o código, renomeie ou extraia. Comentário que diz **por quê** fica.
```

```panel
kind = "table"
title = "Fica ou sai"
header = ["Achado", "Decisão"]
rows = [
  ["motivo de uma escolha estranha", "fica"],
  ["tradução da linha de baixo", "vira nome"],
  ["método sem chamador", "sai"],
]
```

## MultaPorAtraso.java

{{quiz:c4-trap-1}}

# Refatorar sem quebrar

- Refatorar muda a forma, não o comportamento.
- Primeiro um teste, depois passos pequenos, cada um fácil de desfazer.

## ideia.md

```md
# Refatorar sem quebrar
- **Teste antes**: sem cobertura, escreva um **teste de caracterização**, que registra o que o código faz hoje, mesmo o esquisito.
- **Passos pequenos**: uma transformação, rodar os testes, commit. Não misture correção de bug no mesmo passo.
- **Extrair método** e **introduzir objeto de parâmetro**: nome e agrupamento.
- **Trocar primitivo por value object**: um campo por vez.
- **Trocar condicional por polimorfismo**: o mesmo `if` sobre um tipo, repetido, vira uma implementação por tipo.
- Use a **refatoração da IDE** para renomear e mover: ela segue as referências que a busca e troca perde. Reflexão e configuração em texto escapam.
```

```panel
kind = "flow"
title = "Um ciclo"
steps = ["teste verde", "um passo pequeno", "teste verde", "commit"]
```

## Aluguel.java

```java
public class Aluguel {
    sealed interface Sala permits Ensaio, Palco {
        int preco(int horas);
    }

    record Ensaio() implements Sala {
        public int preco(int horas) { return horas * 40; }
    }

    record Palco() implements Sala {
        public int preco(int horas) { return horas * 90 + 25; }
    }

    static int antigo(String tipo, int horas) {
        if (tipo.equals("ENSAIO")) return horas * 40;
        return horas * 90 + 25;
    }

    public static void main(String[] args) {
        for (int horas : new int[] {1, 3}) {
            System.out.println("ensaio " + horas + "h: " + antigo("ENSAIO", horas) + " = " + new Ensaio().preco(horas));
            System.out.println("palco " + horas + "h: " + antigo("PALCO", horas) + " = " + new Palco().preco(horas));
        }
    }
}
```

```output
ensaio 1h: 40 = 40
palco 1h: 115 = 115
ensaio 3h: 120 = 120
palco 3h: 295 = 295
```

```notes
7 = "Cada variante responde pelo próprio preço."
14 = "O antigo fica até a comparação passar."
21 = "Compara os dois antes de apagar o velho."
```

```go name=aluguel.go
package main

import "fmt"

// minúsculo: outro pacote não implementa o próprio preco
type Sala interface {
	preco(horas int) int
}

type Ensaio struct{}

func (Ensaio) preco(horas int) int { return horas * 40 }

type Palco struct{}

func (Palco) preco(horas int) int { return horas*90 + 25 }

func antigo(tipo string, horas int) int {
	if tipo == "ENSAIO" {
		return horas * 40
	}
	return horas*90 + 25
}

func comparar(nome, tipo string, sala Sala, horas int) {
	fmt.Printf("%s %dh: %d = %d\n",
		nome, horas, antigo(tipo, horas), sala.preco(horas))
}

func main() {
	for _, horas := range []int{1, 3} {
		comparar("ensaio", "ENSAIO", Ensaio{}, horas)
		comparar("palco", "PALCO", Palco{}, horas)
	}
}
```

```output
ensaio 1h: 40 = 40
palco 1h: 115 = 115
ensaio 3h: 120 = 120
palco 3h: 295 = 295
```

```notes
12 = "Cada variante responde pelo próprio preço."
18 = "O antigo fica até a comparação passar."
27 = "Compara os dois antes de apagar o velho."
```

```python name=aluguel.py
from dataclasses import dataclass
from typing import Protocol


class Sala(Protocol):
    def preco(self, horas: int) -> int: ...


@dataclass(frozen=True)
class Ensaio:
    def preco(self, horas: int) -> int:
        return horas * 40


@dataclass(frozen=True)
class Palco:
    def preco(self, horas: int) -> int:
        return horas * 90 + 25


def antigo(tipo: str, horas: int) -> int:
    if tipo == "ENSAIO":
        return horas * 40
    return horas * 90 + 25


def comparar(nome: str, tipo: str, sala: Sala, horas: int) -> None:
    print(f"{nome} {horas}h: {antigo(tipo, horas)} = {sala.preco(horas)}")


for horas in (1, 3):
    comparar("ensaio", "ENSAIO", Ensaio(), horas)
    comparar("palco", "PALCO", Palco(), horas)
```

```output
ensaio 1h: 40 = 40
palco 1h: 115 = 115
ensaio 3h: 120 = 120
palco 3h: 295 = 295
```

```notes
12 = "Cada variante responde pelo próprio preço."
21 = "O antigo fica até a comparação passar."
28 = "Compara os dois antes de apagar o velho."
```

```typescript name=aluguel.ts
interface Sala {
  preco(horas: number): number;
}

class Ensaio implements Sala {
  preco(horas: number): number {
    return horas * 40;
  }
}

class Palco implements Sala {
  preco(horas: number): number {
    return horas * 90 + 25;
  }
}

function antigo(tipo: string, horas: number): number {
  if (tipo === "ENSAIO") return horas * 40;
  return horas * 90 + 25;
}

function comparar(nome: string, tipo: string, sala: Sala, horas: number): void {
  console.log(`${nome} ${horas}h: ${antigo(tipo, horas)} = ${sala.preco(horas)}`);
}

for (const horas of [1, 3]) {
  comparar("ensaio", "ENSAIO", new Ensaio(), horas);
  comparar("palco", "PALCO", new Palco(), horas);
}
```

```output
ensaio 1h: 40 = 40
palco 1h: 115 = 115
ensaio 3h: 120 = 120
palco 3h: 295 = 295
```

```notes
5 = "Cada variante responde pelo próprio preço."
17 = "O antigo fica até a comparação passar."
23 = "Compara os dois antes de apagar o velho."
```

```kotlin name=aluguel.kt
sealed interface Sala {
    fun preco(horas: Int): Int
}

data object Ensaio : Sala {
    override fun preco(horas: Int) = horas * 40
}

data object Palco : Sala {
    override fun preco(horas: Int) = horas * 90 + 25
}

fun antigo(tipo: String, horas: Int) =
    if (tipo == "ENSAIO") horas * 40 else horas * 90 + 25

fun comparar(tipo: String, sala: Sala, horas: Int) {
    val nome = tipo.lowercase()
    println("$nome ${horas}h: ${antigo(tipo, horas)} = ${sala.preco(horas)}")
}

fun main() {
    for (horas in listOf(1, 3)) {
        comparar("ENSAIO", Ensaio, horas)
        comparar("PALCO", Palco, horas)
    }
}
```

```output
ensaio 1h: 40 = 40
palco 1h: 115 = 115
ensaio 3h: 120 = 120
palco 3h: 295 = 295
```

```notes
6 = "Cada variante responde pelo próprio preço."
13 = "O antigo fica até a comparação passar."
18 = "Compara os dois antes de apagar o velho."
```

## Frete.java

{{quiz:c5-trap-1}}

## incidente-limpeza.txt

{{quiz:c5-incident-1}}

# Quando deixar como está

- Refatorar é um investimento: precisa de retorno e de rede de proteção.
- Às vezes a decisão certa é não mexer agora, e dizer isso.

## ideia.md

```md
# Quando deixar como está
- **Prazo apertado**: faça a mudança pedida, anote a dívida com um dono e uma data para voltar.
- **Código que vai sumir**: um módulo prestes a ser apagado não devolve o investimento.
- **Sem teste e sem como criar**: mudar a forma é apostar. Faça a menor alteração possível e procure um ponto onde dê para testar.
- **Código que funciona e ninguém toca**: o cheiro não cobra juros.
- Arrume o que a tarefa atravessa, não o repositório inteiro.
- Grandes reescritas paradas no meio deixam dois jeitos de fazer a mesma coisa.
```

```panel
kind = "table"
title = "Antes de começar"
header = ["Pergunta", "Se a resposta for não"]
rows = [
  ["vai mudar de novo?", "deixe"],
  ["há rede de proteção?", "crie, ou mexa o mínimo"],
  ["cabe no prazo?", "anote a dívida"],
]
```

## incidente-reescrita.txt

{{quiz:c6-incident-1}}
