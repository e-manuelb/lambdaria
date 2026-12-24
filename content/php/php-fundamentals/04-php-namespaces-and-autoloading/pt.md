+++
title = "Namespaces, arquivos e autoload"
npc = "Mestre Cassian Mordaunt"
hello = [
  "Duas classes podem ter o mesmo nome, como duas ruas, se você disser a cidade.",
  "Hoje cada nome ganha um endereço, e o PHP busca o arquivo quando precisar.",
]
after = "Muito bem. Um namespace por módulo, `require` para o que não pode faltar, e um autoloader para achar as classes."

[techniques.php-namespace-per-module]
name = "Um namespace por módulo"
desc = "Dê a cada módulo o seu namespace, como `Loja\\Cobranca`. Classes de mesmo nome deixam de colidir, e o nome completo diz onde o código mora."

[techniques.php-autoload-over-require]
name = "Autoload em vez de cadeias de `require`"
desc = "Registre um autoloader, ou use o do Composer, para cada classe ser carregada no primeiro uso. Uma classe nova não pede nenhuma linha `require` nova."

[techniques.php-require-for-essentials]
name = "`require` para o que o programa precisa"
desc = "Carregue com `require` ou `require_once` um arquivo sem o qual o script não roda, com um caminho montado a partir de `__DIR__`. Se faltar, a execução para na hora."
+++

# Namespaces

- Um namespace dá a uma classe, função ou constante um nome mais longo.
- `use` traz um nome, e `\` começa da raiz.

## ideia.md

```md
# Namespaces
- `namespace Loja\Pedidos;` vem logo depois do `declare`. Tudo o que for declarado abaixo pertence a ele.
- Um nome de classe sem `\` na frente é lido em relação ao namespace atual, onde quer que apareça: depois de `new`, num tipo ou num `catch`.
- `use Loja\Cobranca\Fatura;` permite escrever `Fatura`. `as` dá outro nome.
- Um `\` na frente é o nome completo a partir da raiz, como em `\ArrayObject`.
- Em funções e constantes, o PHP procura no namespace atual e depois no global. Classes não têm esse segundo passo.
- `Fatura::class` é o nome completo como texto.
- Veja o manual do PHP, "Namespaces overview" e "Using namespaces: Basics".
```

```notes
2 = "Uma linha, e o arquivo todo se muda para lá."
4 = "O `use` é só um apelido neste arquivo."
```

## nomes.php

```php
<?php

declare(strict_types=1);

namespace Loja\Pedidos;

const UNIDADE = "kg";

final class Pedido
{
}

function pesar(int $quilos): string
{
    return $quilos . " " . UNIDADE;
}

$lista = new \ArrayObject([1, 2]);
echo Pedido::class, "\n";
echo pesar(3), "\n";
echo count($lista), " ", strlen("caixa"), "\n";
```

```output
Loja\Pedidos\Pedido
3 kg
2 5
```

```notes
18 = "`\\`: a classe embutida, não uma deste namespace."
21 = "`count` e `strlen` são achadas no namespace global."
```

## apelidos.php

```php
<?php

declare(strict_types=1);

namespace Cobranca {
    final class Etiqueta
    {
        public string $texto = "fatura 7";
    }
}

namespace Pacote {
    final class Etiqueta
    {
        public string $texto = "caixa 7";
    }
}

namespace Loja {
    use Cobranca\Etiqueta;
    use Pacote\Etiqueta as EtiquetaCaixa;

    echo (new Etiqueta())->texto, "\n";
    echo (new EtiquetaCaixa())->texto, "\n";
}
```

```output
fatura 7
caixa 7
```

```notes
5 = "Chaves permitem vários namespaces num arquivo, usadas aqui só para mostrar os dois."
21 = "A segunda `Etiqueta` ganha outro nome."
```

## incidente-arredondamento.log

{{quiz:c1-incident-1}}

# Carregando arquivos

- `require` e `include` executam outro arquivo.
- `_once` carrega o arquivo só na primeira vez.

## ideia.md

```md
# Carregando arquivos
- `require` e `include` leem outro arquivo e o executam naquele ponto. O arquivo pode dar `return` num valor, que a instrução devolve.
- Se o arquivo falta, `include` gera warnings e devolve `false`, e o script segue. `require` para tudo com um erro fatal.
- `require_once` e `include_once` pulam um arquivo que já foi carregado.
- `__DIR__` é a pasta do arquivo atual. Já um caminho que começa com `./` é lido a partir do diretório de trabalho do processo, o que `getcwd()` devolve.
- Veja o manual do PHP, "require" e "include".
```

```notes
3 = "A diferença só aparece quando algo dá errado."
5 = "Monte caminhos a partir do arquivo, não de onde você rodou."
```

## uma_vez.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/sino.php", "<?php echo \"dong\\n\";\n");
require_once __DIR__ . "/sino.php";
require_once __DIR__ . "/sino.php";
echo "de novo:\n";
require __DIR__ . "/sino.php";
```

```output
dong
de novo:
dong
```

```notes
5 = "O exemplo escreve o arquivo pequeno que carrega."
7 = "Já carregado, então nada acontece."
9 = "O `require` simples o executa de novo."
```

## ausente.php

```php
<?php

declare(strict_types=1);

$tema = include __DIR__ . "/tema.php";
var_dump($tema);
echo "ainda rodando\n";
require __DIR__ . "/tema.php";
echo "nunca impresso\n";
```

```output
bool(false)
ainda rodando
Warning: include(tema.php): Failed to open stream: No such file or directory in ausente.php on line 5
Warning: include(): Failed opening 'tema.php' for inclusion (include_path='.:/usr/local/lib/php') in ausente.php on line 5
Warning: require(tema.php): Failed to open stream: No such file or directory in ausente.php on line 8
Fatal error: Uncaught Error: Failed opening required 'tema.php' (include_path='.:/usr/local/lib/php') in ausente.php:8
Stack trace:
#0 {main}
  thrown in ausente.php on line 8
```

```notes
5 = "Não existe: dois warnings e `false`."
8 = "A mesma falta agora é fatal."
```

## incidente-taxas.log

{{quiz:c2-incident-1}}

# Autoload

- Um autoloader carrega uma classe no primeiro uso.
- A PSR-4 liga namespaces a pastas.

## ideia.md

```md
# Autoload
- `spl_autoload_register` recebe um callable. O PHP o chama com o nome completo da classe, sem `\` na frente, quando o código precisa de uma classe ainda não definida.
- O callable transforma o nome num caminho e faz o `require` do arquivo.
- A PSR-4 é a regra combinada: um prefixo de namespace vale por uma pasta base, cada parte seguinte do nome é uma subpasta, e a última é o arquivo, uma classe por arquivo.
- Com `App\` ligado a `src/`, a árvore `src/Mail/Sender.php` guarda `App\Mail\Sender`.
- Veja o manual do PHP, "Autoloading Classes", e a PSR-4, Autoloader.
```

```notes
2 = "Preguiçoso: nada carrega até uma classe ser necessária."
4 = "Todo o mapeamento numa frase."
```

## carregador.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/Lampada.php", "<?php namespace App; class Lampada {}\n");
spl_autoload_register(static function (string $classe): void {
    echo "pediram ", $classe, "\n";
    $nome = substr(strrchr($classe, "\\"), 1);
    require __DIR__ . "/" . $nome . ".php";
});
echo "antes\n";
var_dump(class_exists("App\\Lampada"));
var_dump(class_exists("App\\Lampada"));
echo "depois\n";
```

```output
antes
pediram App\Lampada
bool(true)
bool(true)
depois
```

```notes
6 = "O autoloader só é registrado aqui, não executado."
12 = "Primeira vez que a classe é necessária: o PHP a pede."
13 = "Já definida: sem segunda chamada."
```

## armadilha_fatura.php

{{quiz:c3-trap-1}}

## incidente-entrega.log

{{quiz:c3-incident-1}}

# Constantes

- `const` é fixado quando o arquivo é compilado, `define` quando ele roda.
- Constantes de classe podem ter tipo e ser `final`.

## ideia.md

```md
# Constantes
- `const LIMITE = 3;` no nível do arquivo ou numa classe pede uma expressão constante: sem variáveis e sem chamadas comuns de função.
- `define("LIMITE", $valor)` é uma chamada de função, então cabe num `if` e aceita um valor calculado na execução.
- Um nome dado ao `define` é global, a menos que a string traga um namespace.
- Uma constante de classe se lê com `Classe::NOME`. Dentro da classe, `self::NOME` é a classe onde essa linha está escrita, e `static::NOME` a classe em que a chamada foi feita.
- Desde o PHP 8.3, uma constante de classe pode ter tipo: `const int MAXIMO = 3;`.
- `final const` não pode ser redefinida por uma classe filha.
- Veja o manual do PHP, "Class Constants" e "define".
```

```notes
2 = "Valores fixos que o compilador já conhece."
7 = "O `final` tranca o valor para as classes filhas."
```

## constantes.php

```php
<?php

declare(strict_types=1);

const HORAS_TURNO = 8;
const HORAS_SEMANA = HORAS_TURNO * 5;

$porta = (int) "8080";
if (!defined("PORTA_APP")) {
    define("PORTA_APP", $porta);
}
echo HORAS_SEMANA, " ", PORTA_APP, "\n";

final class Portao
{
    public const string ESTADO = "fechado";

    public static function descrever(): string
    {
        return "o portao esta " . self::ESTADO;
    }
}

echo Portao::ESTADO, "\n";
echo Portao::descrever(), "\n";
```

```output
40 8080
fechado
o portao esta fechado
```

```notes
6 = "Uma constante pode ser montada a partir de outra."
10 = "O valor vem de uma variável, então `define`."
16 = "Uma constante de classe com tipo."
```

# Extra: o autoloader do Composer

- O Composer escreve o autoloader a partir do `composer.json`.
- Um `require` substitui uma cadeia deles.

## ideia.md

```md
# Extra: o autoloader do Composer
- Em `autoload.psr-4`, o `composer.json` diz qual prefixo mora em qual pasta.
- `composer dump-autoload` escreve o `vendor/autoload.php`, e o `composer install` também.
- O script de entrada faz `require` desse único arquivo. Antes do autoload, cada arquivo listava à mão os que precisava, na ordem certa.
- O autoload funciona pelos nomes de classes, interfaces, traits e enums. Outro código, como funções soltas, vai em `autoload.files`.
- A ilha 7 trata do Composer. Veja o manual do PHP, "Autoloading Classes", e a PSR-4, Autoloader.
```

```notes
2 = "O mapeamento mora num só lugar."
4 = "A ordem deixa de importar."
```

## composer.json

```json
{
    "autoload": {
        "psr-4": {
            "App\\": "src/"
        }
    }
}
```

```notes
4 = "O prefixo termina com uma barra invertida, dobrada no JSON."
```

## sob_demanda.php

```php
<?php

declare(strict_types=1);

file_put_contents(__DIR__ . "/Mapa.php", "<?php class Mapa {}\n");
file_put_contents(__DIR__ . "/Bussola.php", "<?php class Bussola {}\n");
spl_autoload_register(static function (string $classe): void {
    require __DIR__ . "/" . $classe . ".php";
});
class_exists("Mapa");
foreach (["Mapa", "Bussola"] as $nome) {
    echo $nome, " ", var_export(class_exists($nome, false), true), "\n";
}
```

```output
Mapa true
Bussola false
```

```notes
10 = "Só esta classe é usada."
12 = "O `false` pergunta sem disparar o autoloader."
```
