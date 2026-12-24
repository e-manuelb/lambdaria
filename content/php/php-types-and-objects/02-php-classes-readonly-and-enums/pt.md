+++
title = "Classes, readonly e enums"
npc = "Mestre Lucan Mintwell"
hello = [
  "Uma classe é um molde. O que importa é o que pode mudar depois da fundição.",
  "Faça o objeto nascer completo e dê às escolhas nomes que o motor confere.",
]
after = "Boa fundição. Promova, congele, copie com mudanças e deixe um enum guardar toda lista fechada."

[techniques.php-readonly-promotion]
name = "Promoção no construtor com `readonly`"
desc = "Escrever `public readonly` nos parâmetros do construtor declara, atribui e congela a propriedade numa linha, então o objeto nasce completo e não muda depois."

[techniques.php-clone-with-changes]
name = "`clone()` com mudanças em vez de setters"
desc = "`clone($objeto, [\"nome\" => $valor])` devolve um objeto novo com as mudanças e deixa o original como estava para todos que o guardam."

[techniques.php-enum-over-string-constants]
name = "Enums em vez de constantes string"
desc = "Um enum lista todos os valores válidos. Um parâmetro com esse tipo não recebe erro de digitação, e um `match` sobre ele mostra quais casos são tratados."

[techniques.php-try-from-for-input]
name = "`tryFrom` para entrada não confiável"
desc = "`from` lança `ValueError` para um valor desconhecido. `tryFrom` devolve `null`, então o texto de fora pode ser recusado com um teste comum."
+++

# Promoção no construtor

- Um construtor pode declarar e preencher propriedades de uma vez.
- Um construtor nomeado dá nome a uma regra de criação.

## ideia.md

```md
# Promoção no construtor
- Uma palavra de visibilidade num parâmetro do construtor o transforma em propriedade: declaração e atribuição numa só.
- `final` numa classe proíbe filhas. Faça disso o padrão e abra uma classe só de propósito.
- `private` esconde a propriedade de fora. Comece assim e alargue quando precisar.
- Um construtor nomeado é um método estático que monta o objeto, como `Preco::gratis()`.
- Com um construtor `private`, os nomeados são a única entrada.
- Veja o manual do PHP, "Constructor Promotion".
```

```notes
2 = "Sem uma lista separada de propriedades."
3 = "Fechada, salvo se você decidir o contrário."
5 = "O nome diz qual regra o montou."
```

## promocao.php

```php
<?php

declare(strict_types=1);

final class Assento
{
    public function __construct(
        private string $fileira,
        private int $numero = 1,
    ) {
    }

    public function rotulo(): string
    {
        return $this->fileira . "-" . $this->numero;
    }
}

echo (new Assento("C", 4))->rotulo(), "\n";
echo (new Assento(numero: 9, fileira: "F"))->rotulo(), "\n";
```

```output
C-4
F-9
```

```notes
8 = "`private`: propriedade e parâmetro em um."
20 = "Argumentos nomeados funcionam com a promoção."
```

## nomeado.php

```php
<?php

declare(strict_types=1);

final class Temperatura
{
    private function __construct(private float $celsius)
    {
    }

    public static function deFahrenheit(float $valor): self
    {
        return new self(($valor - 32) * 5 / 9);
    }

    public function mostrar(): string
    {
        return number_format($this->celsius, 1) . " C";
    }
}

echo Temperatura::deFahrenheit(212)->mostrar(), "\n";
```

```output
100.0 C
```

```notes
7 = "Ninguém de fora pode chamar `new`."
11 = "A única porta, com nome."
22 = "Lê-se como uma frase."
```

# Readonly e clone

- Uma propriedade `readonly` é escrita uma vez.
- Para mudar um valor, faça uma cópia com a mudança.

## ideia.md

```md
# Readonly e clone
- `readonly` permite uma única escrita, de dentro da classe. Uma segunda lança um `Error`.
- `readonly class` torna readonly todas as propriedades.
- O PHP 8.5 deixa o `clone` receber valores novos: `clone($ponto, ["x" => 5])` devolve uma cópia com `x` mudado.
- Essa forma escreve propriedades a partir de onde é chamada, então quem muda um `readonly` é um método da classe.
- `readonly` congela a propriedade, não o que ela aponta: um objeto guardado nela ainda pode mudar.
- Veja o manual do PHP, "Readonly properties", e a RFC "Clone with v2".
```

```notes
2 = "Uma vez, e nunca mais."
4 = "O original fica como estava."
6 = "O limite da promessa."
```

## somente_leitura.php

```php
<?php

declare(strict_types=1);

final class Recibo
{
    public function __construct(public readonly int $total)
    {
    }
}

/** @return array<string, mixed> */
function mudancasPedidas(): array
{
    return ["total" => 1];
}

$recibo = new Recibo(70);
echo $recibo->total, "\n";
try {
    foreach (mudancasPedidas() as $nome => $valor) {
        $recibo->$nome = $valor;
    }
} catch (Error $erro) {
    echo $erro->getMessage(), "\n";
}
echo $recibo->total, "\n";
```

```output
70
Cannot modify readonly property Recibo::$total
70
```

```notes
7 = "Pública para ler, escrita só dentro da classe."
22 = "Uma escrita de fora é recusada."
27 = "Nada mudou."
```

## copia.php

```php
<?php

declare(strict_types=1);

final readonly class Bilhete
{
    public function __construct(
        public string $dono,
        public int $assento,
    ) {
    }

    public function movidoPara(int $assento): self
    {
        return clone($this, ["assento" => $assento]);
    }
}

$primeiro = new Bilhete("Ana", 3);
$segundo = $primeiro->movidoPara(8);
echo $primeiro->assento, " ", $segundo->assento, " ", $segundo->dono, "\n";
```

```output
3 8 Ana
```

```notes
5 = "Toda propriedade é readonly."
15 = "Uma cópia com um valor mudado."
21 = "O primeiro bilhete fica intacto."
```

## incidente-desconto.log

{{quiz:c2-incident-1}}

## armadilha_carrinho.php

{{quiz:c2-trap-1}}

# Enums

- Um enum é uma lista fechada de valores.
- Um enum com valor liga cada caso a uma string ou um int.

## ideia.md

```md
# Enums
- `enum Cor { case Vermelha; case Azul; }` é um enum puro: cada caso é um objeto do tipo.
- `enum Nivel: string` tem valor: cada caso carrega um `value` escalar.
- Enums podem ter métodos, constantes e interfaces, mas não propriedades.
- `Nivel::cases()` devolve todos os casos em ordem.
- `Nivel::from("baixo")` devolve o caso ou lança `ValueError`; `tryFrom` devolve `null`.
- Um `match` sobre um enum sem `default` falha alto num caso esquecido.
- Veja o manual do PHP, "Enumerations".
```

```notes
3 = "O valor é o que vai para um banco ou um formulário."
5 = "Bom para listar opções."
6 = "Duas entradas, dois comportamentos com valor ruim."
```

## niveis.php

```php
<?php

declare(strict_types=1);

enum Nivel: string
{
    case Baixo = "baixo";
    case Alto = "alto";

    public function cor(): string
    {
        return match ($this) {
            self::Baixo => "verde",
            self::Alto => "vermelho",
        };
    }
}

foreach (Nivel::cases() as $nivel) {
    echo $nivel->name, " ", $nivel->value, " ", $nivel->cor(), "\n";
}
```

```output
Baixo baixo verde
Alto alto vermelho
```

```notes
7 = "Cada caso carrega seu valor guardado."
12 = "Sem `default`: um caso novo precisa ser tratado."
19 = "A lista vem do próprio enum."
```

## da_entrada.php

```php
<?php

declare(strict_types=1);

enum Tamanho: int
{
    case Pequeno = 1;
    case Grande = 3;
}

var_dump(Tamanho::tryFrom(3));
var_dump(Tamanho::tryFrom(2));
try {
    Tamanho::from(2);
} catch (ValueError $erro) {
    echo $erro->getMessage(), "\n";
}
```

```output
enum(Tamanho::Grande)
NULL
2 is not a valid backing value for enum Tamanho
```

```notes
11 = "Um valor conhecido dá o caso."
12 = "Um desconhecido dá `null`."
14 = "`from` insiste e lança."
```

## incidente-situacao.log

{{quiz:c3-incident-1}}

# Hooks e visibilidade

- Uma propriedade pode rodar código ao ser lida ou escrita.
- Ler pode ser público enquanto escrever continua privado.

## ideia.md

```md
# Hooks e visibilidade
- Property hooks do PHP 8.4: `get` calcula um valor na leitura, `set` confere ou muda na escrita.
- Hooks substituem pares de getter e setter, e quem chama mantém a sintaxe comum de propriedade.
- Uma propriedade só com hook `get` que lê outras propriedades não guarda nada.
- `public private(set)` deixa todos lerem e só a classe escrever.
- O PHP 8.4 também permite `new Nome()->metodo()` sem parênteses extras.
- Veja o manual do PHP, "Property Hooks" e "Asymmetric Property Visibility".
```

```notes
2 = "Código na propriedade, não em volta dela."
4 = "Calculada a cada vez."
5 = "Duas visibilidades numa propriedade."
```

## hooks.php

```php
<?php

declare(strict_types=1);

final class Encomenda
{
    public string $cidade {
        set => ucfirst(trim($value));
    }

    public string $rotulo {
        get => "para " . $this->cidade;
    }

    public function __construct(string $cidade)
    {
        $this->cidade = $cidade;
    }
}

$encomenda = new Encomenda("  recife ");
echo $encomenda->rotulo, "\n";
$encomenda->cidade = "natal";
echo $encomenda->rotulo, "\n";
```

```output
para Recife
para Natal
```

```notes
8 = "Toda escrita passa aqui."
12 = "Montado a cada leitura."
23 = "Atribuição comum, e o hook roda."
```

## visibilidade.php

```php
<?php

declare(strict_types=1);

final class Contador
{
    public private(set) int $visitas = 0;

    public function visitar(): static
    {
        $this->visitas++;
        return $this;
    }
}

echo new Contador()->visitar()->visitar()->visitas, "\n";
```

```output
2
```

```notes
7 = "Lê-se em qualquer lugar, escreve-se só aqui."
16 = "Sem parênteses em volta do `new` (PHP 8.4)."
```

## incidente-almoxarifado.log

{{quiz:c4-incident-1}}

# Extra: traits e classes abstratas

- Um trait copia métodos para dentro de uma classe.
- Uma classe abstrata divide código e exige o resto.

## ideia.md

```md
# Traits e classes abstratas
- Um `trait` é um bloco de métodos e propriedades que a classe incorpora com `use`. Não é um tipo.
- Duas classes com o mesmo trait dividem código, não um pai: não há `instanceof` do trait.
- Uma classe `abstract` não pode ser instanciada. Ela pode deixar métodos `abstract` para as filhas.
- Uma interface só diz o que precisa existir. A classe implementa várias, mas estende uma só.
- Prefira uma interface pequena na fronteira e um trait para pouco código repetido.
- Veja o manual do PHP, "Traits" e "Class Abstraction".
```

```notes
3 = "Reúso sem relação de tipo."
4 = "Uma base pela metade."
5 = "Um pai, várias promessas."
```

## mistura.php

```php
<?php

declare(strict_types=1);

trait Cumprimenta
{
    public function cumprimentar(): string
    {
        return "oi, sou " . $this->nome();
    }

    abstract public function nome(): string;
}

abstract class Profissional
{
    abstract public function funcao(): string;
}

final class Padeiro extends Profissional
{
    use Cumprimenta;

    public function nome(): string
    {
        return "Bia";
    }

    public function funcao(): string
    {
        return "padeiro";
    }
}

$padeiro = new Padeiro();
echo $padeiro->cumprimentar(), ", ", $padeiro->funcao(), "\n";
var_dump(get_parent_class($padeiro), class_uses($padeiro));
```

```output
oi, sou Bia, padeiro
string(12) "Profissional"
array(1) {
  ["Cumprimenta"]=>
  string(11) "Cumprimenta"
}
```

```notes
12 = "O trait pede isto à classe."
22 = "Os métodos são copiados para dentro."
37 = "O pai é um tipo; o trait só aparece na lista."
```
