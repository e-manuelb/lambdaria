+++
title = "Strings, bytes e codificação"
npc = "Mestre Octave Glyph"
hello = [
  "Você conta letras. O PHP conta bytes. Um dos dois vai se surpreender.",
  "Diga qual você quer dizer e confira o que chega antes de cortar.",
]
after = "Letra caprichada. Conte caracteres com `mb_*`, confira a codificação na porta e deixe os objetos de valor se escreverem."

[techniques.php-mb-functions-for-text]
name = "Funções `mb_*` para texto"
desc = "`strlen`, `substr` e `strtoupper` trabalham com bytes. `mb_strlen`, `mb_substr` e `mb_strtoupper` trabalham com caracteres de uma codificação multibyte como UTF-8."

[techniques.php-validate-utf8-at-input]
name = "Conferir a codificação na porta"
desc = "`mb_check_encoding($texto, \"UTF-8\")` diz se os bytes formam um texto válido. Recuse ou converta a entrada ruim onde ela chega."

[techniques.php-stringable-value-objects]
name = "`Stringable` para valores que se escrevem"
desc = "Um objeto de valor com `__toString` é dono da própria forma escrita, então todo lugar que o imprime mostra o mesmo texto."
+++

# Uma string são bytes

- `strlen` conta bytes, não letras.
- Em UTF-8 uma letra acentuada ocupa mais de um byte.

## ideia.md

```md
# Uma string são bytes
- Uma string do PHP é uma fila de bytes. Ela não sabe em que codificação eles estão.
- `strlen` conta bytes. `$s[0]` é um byte.
- O UTF-8 usa 1 byte para letras ASCII simples e de 2 a 4 para as outras.
- Então "café" tem 4 letras e 5 bytes.
- `bin2hex` mostra os bytes, dois dígitos hexadecimais cada.
- As funções `mb_*`, como `mb_strlen`, `mb_substr` e `mb_strtoupper`, trabalham em caracteres.
- Veja o manual do PHP, "Details of the String Type".
```

```notes
3 = "Posição quer dizer posição de byte."
4 = "A letra acentuada é a mais longa."
6 = "O jeito de olhar quando o texto parece errado."
```

## bytes.php

```php
<?php

declare(strict_types=1);

$palavra = "café";
echo strlen($palavra), " ", $palavra[0], " ", bin2hex("é"), "\n";
echo bin2hex($palavra[3]), "\n";
echo strlen("cafe"), "\n";
```

```output
5 c c3a9
c3
4
```

```notes
6 = "Cinco bytes, e `é` é `c3a9`."
7 = "O índice 3 é metade da letra."
8 = "ASCII puro: bytes e letras coincidem."
```

## relatorio.php

```php
<?php

declare(strict_types=1);

foreach (["Ana", "João"] as $nome) {
    echo str_pad($nome, 6, "."), "|\n";
}
```

```output
Ana...|
João.|
```

```notes
6 = "`str_pad` conta bytes: o nome acentuado ganha um ponto a menos."
```

## incidente-previa.log

{{quiz:c1-incident-1}}

# Texto com mbstring

- As funções `mb_*` contam caracteres.
- Bytes de fora podem não ser UTF-8 válido.

## ideia.md

```md
# Texto com mbstring
- `mb_strlen`, `mb_substr` e `mb_strtoupper` trabalham em caracteres. A codificação padrão é UTF-8.
- `mb_str_pad` (PHP 8.3) preenche por caracteres; `mb_trim` (PHP 8.4) também remove espaços Unicode.
- `trim` só conhece os espaços ASCII.
- `mb_check_encoding` diz se uma string é válida numa codificação.
- `mb_convert_encoding` traduz de uma codificação para outra, como ISO-8859-1 para UTF-8.
- Veja o manual do PHP, "Multibyte String".
```

```notes
2 = "Use estas para nomes, títulos e mensagens."
4 = "Um espaço inseparável sobrevive ao `trim`."
5 = "Pergunte antes de confiar."
```

## letras.php

```php
<?php

declare(strict_types=1);

$cidade = "são joão";
echo mb_strlen($cidade), " ", strlen($cidade), "\n";
echo mb_strtoupper($cidade), "\n";
echo mb_substr($cidade, 0, 3), "|\n";
echo mb_str_pad("João", 6, "."), "|\n";
$espacado = "\u{00A0}oi\u{00A0}";
echo strlen(trim($espacado)), " ", strlen(mb_trim($espacado)), "\n";
```

```output
8 10
SÃO JOÃO
são|
João..|
6 2
```

```notes
6 = "Oito caracteres em dez bytes."
10 = "`\\u{00A0}` é um espaço inseparável."
11 = "Só o `mb_trim` o remove."
```

## conferencia.php

```php
<?php

declare(strict_types=1);

$bom = "maçã";
$ruim = "ma\xE7\xE3";
var_dump(mb_check_encoding($bom, "UTF-8"), mb_check_encoding($ruim, "UTF-8"));
echo mb_convert_encoding($ruim, "UTF-8", "ISO-8859-1"), "\n";
```

```output
bool(true)
bool(false)
maçã
```

```notes
6 = "Os bytes de uma codificação antiga, a ISO-8859-1."
8 = "Diga a codificação de origem para converter."
```

## armadilha_iniciais.php

{{quiz:c2-trap-1}}

# Montando strings

- Aspas duplas leem variáveis; aspas simples não.
- Heredoc e nowdoc guardam várias linhas.

## ideia.md

```md
# Montando strings
- Entre aspas duplas, `$nome` e `{$pedido->total}` são substituídos. Entre aspas simples, nada é.
- As chaves também servem para entradas de array: `{$linha['id']}`.
- Heredoc (`<<<TXT`) age como aspas duplas; nowdoc (`<<<'TXT'`) como aspas simples.
- `sprintf` formata números; `implode` junta uma lista com um separador.
- Acrescentar com `.=` num laço é normal: a string cresce no lugar.
- Veja o manual do PHP, "Strings" e "Heredoc".
```

```notes
2 = "As chaves dizem onde a expressão termina."
4 = "As aspas em volta do rótulo decidem."
6 = "Não precisa de uma classe construtora."
```

## interpolacao.php

```php
<?php

declare(strict_types=1);

$item = "corda";
$estoque = ["corda" => 3];
echo "item: $item\n";
echo "restam: {$estoque['corda']} {$item}s\n";
echo 'cru: {$item}', "\n";
$linhas = [];
foreach ($estoque as $nome => $quantos) {
    $linhas[] = sprintf("%s=%02d", $nome, $quantos);
}
echo implode("; ", $linhas), "\n";
```

```output
item: corda
restam: 3 cordas
cru: {$item}
corda=03
```

```notes
8 = "As chaves separam a variável do `s`."
9 = "Aspas simples mantêm o texto como foi escrito."
12 = "Dois dígitos, completados com zero."
```

## blocos.php

```php
<?php

declare(strict_types=1);

$hospede = "Bia";
echo <<<TXT
    Olá, $hospede.
    Seu quarto está pronto.
    TXT;
echo "\n";
echo <<<'TXT'
    Olá, $hospede.
    TXT;
echo "\n";
```

```output
Olá, Bia.
Seu quarto está pronto.
Olá, $hospede.
```

```notes
6 = "Heredoc: as variáveis são substituídas."
9 = "O recuo da linha final é retirado de todas as linhas."
11 = "Nowdoc: nada é substituído."
```

## incidente-email.log

{{quiz:c3-incident-1}}

# Buscando e imprimindo

- `str_contains` e suas irmãs respondem sim ou não.
- Um objeto com `__toString` pode ser impresso.

## ideia.md

```md
# Buscando e imprimindo
- `str_contains`, `str_starts_with` e `str_ends_with` devolvem um `bool`. Elas comparam bytes.
- `explode(",", $texto, 2)` dá no máximo 2 pedaços: o último guarda o resto.
- `strcmp` devolve um número negativo, zero ou positivo, para ordenar. Para igualdade use `===`.
- Uma classe com `__toString` implementa `Stringable`, então seus objetos servem onde se lê uma string.
- Com strict types, um objeto `Stringable` passado a um parâmetro `string` é recusado; `(string)` o converte.
- Veja o manual do PHP, "Stringable".
```

```notes
3 = "Um limite protege o último campo."
4 = "Ordem, não igualdade."
6 = "A conversão é explícita."
```

## busca.php

```php
<?php

declare(strict_types=1);

$linha = "tema=escuro=alto";
var_dump(str_contains($linha, "escuro"), str_starts_with($linha, "Tema"));
[$chave, $valor] = explode("=", $linha, 2);
echo $chave, " | ", $valor, "\n";
echo strcmp("abacate", "banana") <=> 0, " ", strcmp("b", "b"), "\n";
```

```output
bool(true)
bool(false)
tema | escuro=alto
-1 0
```

```notes
6 = "Maiúscula conta."
7 = "Dois pedaços: o segundo mantém o `=`."
9 = "Só o sinal tem significado."
```

## texto_proprio.php

```php
<?php

declare(strict_types=1);

final readonly class Placa implements Stringable
{
    public function __construct(private string $letras, private int $numero)
    {
    }

    public function __toString(): string
    {
        return sprintf("%s-%04d", mb_strtoupper($this->letras), $this->numero);
    }
}

$placa = new Placa("abc", 42);
echo "carro ", $placa, "\n";
echo str_replace("-", " ", (string) $placa), "\n";
```

```output
carro ABC-0042
ABC 0042
```

```notes
11 = "O único lugar que decide a forma escrita."
18 = "O `echo` pede o texto ao objeto."
19 = "Converta quando a função quer uma `string`."
```

## incidente-slug.log

{{quiz:c4-incident-1}}

# Extra: formatação por localidade

- O `intl` sabe como cada lugar escreve números e dinheiro.
- Diga a localidade; não monte o formato na mão.

## ideia.md

```md
# Formatação por localidade
- A extensão `intl` oferece o `NumberFormatter`, criado a partir de uma localidade como `pt_BR` ou `en_US`.
- `formatCurrency` recebe o valor e um código de moeda como `BRL` ou `USD`.
- A localidade decide os separadores e o lugar do símbolo; o código da moeda decide qual é o dinheiro.
- O resultado é UTF-8 e pode trazer um espaço inseparável, então compare com cuidado.
- Veja o manual do PHP, "NumberFormatter".
```

```notes
3 = "Código e localidade são escolhas separadas."
5 = "Um espaço que não é o espaço do ASCII."
```

## dinheiro.php

```php
<?php

declare(strict_types=1);

foreach (["pt_BR", "en_US"] as $localidade) {
    $formatador = new NumberFormatter($localidade, NumberFormatter::CURRENCY);
    $texto = (string) $formatador->formatCurrency(1234.5, "BRL");
    echo $localidade, ": ", $texto, " (", mb_strlen($texto), ")\n";
}
```

```output
pt_BR: R$ 1.234,50 (11)
en_US: R$1,234.50 (10)
```

```notes
6 = "Um formatador por localidade."
7 = "O mesmo dinheiro, escrito de dois jeitos."
```
