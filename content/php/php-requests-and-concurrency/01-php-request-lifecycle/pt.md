+++
title = "O ciclo de uma requisição"
npc = "Mestre Hollis Wren"
hello = [
  "Todo visitante encontra a minha mesa vazia, e a deixa vazia.",
  "Se quiser lembrar de alguém, anote em outro lugar.",
]
after = "Muito bem. Agora você sabe com o que cada requisição pode contar: nada."

[techniques.php-nothing-survives-request]
name = "Nada sobrevive à requisição"
desc = "O que precisa durar entre requisições vai para um armazenamento fora do script."

[techniques.php-one-request-object]
name = "Um objeto de requisição"
desc = "As superglobals são lidas uma vez, na entrada, e o resto do código recebe um objeto."

[techniques.php-headers-before-output]
name = "Cabeçalhos antes da saída"
desc = "Status e cabeçalhos são definidos antes de o primeiro byte do corpo sair."
+++

# Cada requisição começa do zero

- No PHP-FPM, a memória é montada para uma requisição e jogada fora com ela.
- O que precisa durar fica fora do script.

## ideia.md

```md
# Nada é compartilhado
- Uma requisição monta do zero as suas variáveis, objetos e valores `static`.
- Quando a resposta termina, o PHP descarta tudo.
- Ajustes feitos durante a execução, com `ini_set` ou `date_default_timezone_set`, também são desfeitos.
- A próxima requisição não os enxerga, nem no mesmo processo worker.
- O que precisa durar vai para um armazenamento: banco de dados, servidor de cache ou arquivo.
- Em troca, uma requisição não deixa um objeto quebrado para a seguinte.
- Compare com o Rust do Lambdaria: o servidor continua rodando e guarda o estado das salas na memória (`crates/server/src/room.rs`, ADR 010), o modelo oposto.
```

```panel
kind = "flow"
title = "Uma requisição"
steps = [
  "chega a requisição",
  "a memória está vazia",
  "o script roda",
  "sai a resposta",
  "a memória é descartada",
]
```

## duas_requisicoes.php

```php
<?php

declare(strict_types=1);

final class Armazem
{
    public int $total = 0;
}

function atender(Armazem $armazem): string
{
    $vistas = [];
    $vistas[] = "visita";
    $armazem->total++;

    return "na memória " . count($vistas) . ", no armazém {$armazem->total}";
}

$armazem = new Armazem();
echo atender($armazem), "\n";
echo atender($armazem), "\n";
```

```output
na memória 1, no armazém 1
na memória 1, no armazém 2
```

```notes
12 = "A lista nasce vazia em cada chamada, como a memória em cada requisição."
19 = "O objeto faz o papel de um banco de dados, que vive fora da requisição."
```

## catalogo.php

{{quiz:c1-trap-1}}

# Quem executa o seu script

- O servidor web entrega cada requisição a um worker do PHP-FPM.
- Um worker atende uma requisição por vez.

## ideia.md

```md
# O pool
- O servidor web não roda PHP: ele passa a requisição ao PHP-FPM por FastCGI.
- O FPM mantém um pool de processos workers. Ali `PHP_SAPI` vale `fpm-fcgi`.
- Cada worker atende uma requisição por vez, do início ao fim.
- `getmypid()` dá o número do processo (PID) de quem está rodando o script.
- `pm.max_children` limita os workers; requisições a mais esperam numa fila.
- Concorrência aqui é ter muitos processos lado a lado.
- Veja o manual do PHP, "FastCGI Process Manager (FPM)" e "Server API".
```

```panel
kind = "flow"
title = "Do navegador ao worker"
steps = [
  "navegador",
  "servidor web",
  "PHP-FPM",
  "um worker livre",
  "resposta",
]
```

## pool.php

```php
<?php

declare(strict_types=1);

$livre = [1 => 0, 2 => 0];
$custos = ["inicio" => 1, "exportar" => 6, "carrinho" => 1, "busca" => 1];

foreach ($custos as $pagina => $custo) {
    $worker = $livre[1] <= $livre[2] ? 1 : 2;
    $comeco = $livre[$worker];
    $livre[$worker] = $comeco + $custo;
    echo "$pagina: worker $worker, de $comeco a {$livre[$worker]}\n";
}
```

```output
inicio: worker 1, de 0 a 1
exportar: worker 2, de 0 a 6
carrinho: worker 1, de 1 a 2
busca: worker 1, de 2 a 3
```

```notes
9 = "A requisição pega o worker que fica livre primeiro."
11 = "O worker fica ocupado até a requisição acabar."
```

## incidente-timeouts.log

{{quiz:c2-incident-1}}

# Entrada e saída

- As superglobals são lidas uma vez, para um objeto.
- Os cabeçalhos só mudam enquanto nenhuma saída foi enviada.

## ideia.md

```md
# Entrar e sair
- `$_GET`, `$_POST` e `$_SERVER` são superglobals, legíveis de qualquer lugar.
- Leia-as uma vez, na entrada, para um objeto de requisição, e passe o objeto adiante.
- Um corpo cru, como JSON, vem de `php://input`; `$_POST` guarda campos de formulário.
- Os cabeçalhos saem antes do corpo. Com saída enviada, `header()` só gera um warning.
- `ob_start()` segura a saída num buffer, então os cabeçalhos ainda podem ser definidos.
- `ob_get_contents()` lê o buffer e `ob_get_length()` dá o tamanho dele.
- `ob_get_clean()` devolve o texto e descarta o buffer; `ob_get_flush()` devolve e envia.
- Veja o manual do PHP, "Predefined Variables", "Output Control" e "header".
```

## requisicao.php

```php
<?php

declare(strict_types=1);

final readonly class Requisicao
{
    public function __construct(public string $metodo, public string $pagina) {}

    /**
     * @param array<mixed> $servidor
     * @param array<mixed> $consulta
     */
    public static function de(array $servidor, array $consulta): self
    {
        $metodo = $servidor['REQUEST_METHOD'] ?? null;
        $pagina = $consulta['page'] ?? null;

        return new self(
            is_string($metodo) ? $metodo : 'GET',
            is_string($pagina) ? $pagina : '1',
        );
    }
}

$_SERVER['REQUEST_METHOD'] = 'GET';
$_GET = ['page' => '3'];
$requisicao = Requisicao::de($_SERVER, $_GET);
echo "{$requisicao->metodo} página {$requisicao->pagina}\n";
```

```output
GET página 3
```

```notes
15 = "Entrada ausente ou estranha recebe um padrão aqui, num lugar só."
25 = "Um script de CLI não tem requisição web, então o exemplo preenche os arrays."
```

## cabecalhos.php

```php
<?php

declare(strict_types=1);

function estado(): string
{
    return headers_sent() ? "enviados" : "não enviados";
}

ob_start();
echo "Cardápio\n";
$retido = estado();
ob_end_flush();
$despejado = estado();
echo "no buffer: $retido\n";
echo "despejado: $despejado\n";
header("X-Trace: 1");
```

```output
Cardápio
no buffer: não enviados
despejado: enviados
Warning: Cannot modify header information - headers already sent by (output started at cabecalhos.php:13) in cabecalhos.php on line 17
```

```notes
12 = "O texto ainda está no buffer, então nada saiu."
17 = "Tarde demais: o warning diz o arquivo e a linha onde a saída começou."
```

## incidente-redirect.log

{{quiz:c3-incident-1}}

# O que sobrevive entre requisições

- O OPcache guarda código compilado, não os seus valores.
- Os dados duram num banco, num servidor de cache ou num arquivo.

## ideia.md

```md
# O que fica
- O OPcache guarda os scripts compilados em memória compartilhada, para não recompilar.
- Um banco de dados ou um servidor de cache atende todos os workers e máquinas.
- Um arquivo em disco permanece, mas só a própria máquina o vê.
- Uma variável PHP nunca entra nesta lista.
- Uma conexão PDO persistente fica aberta dentro de um worker, só para ele.
```

## visitas.php

```php
<?php

declare(strict_types=1);

function visitar(string $arquivo): int
{
    $total = is_file($arquivo) ? (int) file_get_contents($arquivo) : 0;
    file_put_contents($arquivo, (string) ($total + 1));

    return $total + 1;
}

$arquivo = __DIR__ . "/visitas.txt";
echo visitar($arquivo), "\n";
echo visitar($arquivo), "\n";
```

```output
1
2
```

```notes
7 = "O número vem do disco, não da memória."
8 = "Dois workers ao mesmo tempo poderiam perder uma visita; o último mestre da ilha resolve isso."
```

## incidente-conexoes.log

{{quiz:c4-incident-1}}

# Extra: servidores que continuam vivos

- Alguns servidores de aplicação iniciam uma vez e atendem muitas requisições.
- Aí a memória sobrevive, e precisa ser reiniciada com cuidado.

## ideia.md

```md
# Iniciado uma vez
- O modo worker do FrankenPHP, o RoadRunner e o Laravel Octane mantêm o PHP rodando.
- A aplicação inicia uma vez, e um laço pega uma requisição após a outra.
- Isso economiza o tempo de inicialização em cada requisição.
- O preço: objetos, statics e globais chegam às requisições seguintes.
- O dado de uma requisição precisa nascer dentro do laço, ou ser limpo depois.
```

## trabalhador.php

```php
<?php

declare(strict_types=1);

final class Cesta
{
    /** @var list<string> */
    public array $itens = [];
}

$cesta = new Cesta();
foreach (["Ana" => "pão", "Bia" => "leite"] as $cliente => $item) {
    $cesta->itens[] = $item;
    echo "$cliente: ", implode(", ", $cesta->itens), "\n";
}
```

```output
Ana: pão
Bia: pão, leite
```

```notes
11 = "Criada fora do laço, então vive pelas duas requisições."
14 = "A Bia vê o pão da Ana."
```
