+++
title = "Profiling e desempenho"
npc = "Mestre Teodoro Prumo"
hello = [
  "Antes de mover um tijolo, mostre onde a parede está torta.",
  "Primeiro eu conto: quantas vezes, quantas viagens. O relógio vem depois.",
]
after = "Agora você mede antes de mexer e sabe em qual número acreditar."

[techniques.php-count-queries-per-request]
name = "Contar as consultas de uma requisição"
desc = "Conte quantas viagens ao banco uma requisição faz e impeça que esse número cresça com os dados."

[techniques.php-profile-before-optimizing]
name = "Fazer profiling antes de otimizar"
desc = "Meça onde uma requisição real gasta o tempo, num ambiente como o de produção, antes de mudar código."

[techniques.php-optimize-the-autoloader]
name = "Autoloader otimizado em produção"
desc = "Gere o mapa de classes do Composer no deploy, para que as classes sejam achadas sem vasculhar pastas."
+++

# Meça primeiro

- O tempo num notebook muda a cada execução; uma contagem não.
- O número de consultas de uma requisição é fácil de contar.

## ideia.md

```md
# Conte o trabalho
- O palpite sobre a parte lenta costuma errar: meça antes de mudar o código.
- Contar trabalho é estável: consultas por requisição, chamadas, linhas lidas.
- Um invólucro do PDO, ou o log do próprio banco, dá o número de consultas.
- Teste com muito mais dados do que um banco de desenvolvimento tem.
```

## contagem.php

```php
<?php

declare(strict_types=1);

final class BancoContador
{
    public int $consultas = 0;

    public function __construct(private PDO $pdo) {}

    /** @return list<mixed> */
    public function coluna(string $sql, int ...$parametros): array
    {
        $this->consultas++;
        $comando = $this->pdo->prepare($sql);
        $comando->execute($parametros);

        return array_values($comando->fetchAll(PDO::FETCH_COLUMN));
    }
}

$pdo = new PDO('sqlite::memory:');
$pdo->exec('CREATE TABLE livros (autor INTEGER, titulo TEXT)');
$pdo->exec("INSERT INTO livros VALUES (1, 'Mares'), (2, 'Sal'), (3, 'Recife')");
$db = new BancoContador($pdo);

foreach ($db->coluna('SELECT autor FROM livros') as $autor) {
    $db->coluna('SELECT titulo FROM livros WHERE autor = ?', (int) $autor);
}
echo "consultas: {$db->consultas}\n";
```

```output
consultas: 4
```

```notes
14 = "Toda chamada ao banco passa por aqui."
27 = "Uma consulta para a lista e uma para cada autor."
```

## incidente-catalogo.log

{{quiz:c1-incident-1}}

# Lendo um perfil

- Um profiler registra quais funções rodaram, quantas vezes e por quanto tempo.
- Tempo inclusivo e exclusivo respondem perguntas diferentes.

## ideia.md

```md
# Quem gasta o tempo
- Xdebug, SPX e Blackfire são profilers para PHP.
- O tempo inclusivo conta a função e tudo o que ela chama; o exclusivo, só o código dela.
- Uma função com inclusivo alto e exclusivo baixo é lenta por causa do que chama.
- O número de chamadas importa tanto quanto o tempo de uma chamada.
- Um profiler altera o tempo que mede: lembre do custo que ele acrescenta.
- Veja a documentação do Xdebug, "Profiling".
```

## perfil.txt

```text
funcao                chamadas   inclusivo ms   exclusivo ms
tratarRequisicao             1            180              4
  montarMenu                 1             30             30
  mostrarLista               1            146             11
    formatarPreco          900            135            135
```

```notes
1 = "Um perfil resumido, com números inventados."
5 = "Quase todo o tempo de `mostrarLista` é gasto nesta função."
```

## incidente-notebook.log

{{quiz:c2-incident-1}}

# Ganhos comuns

- Peça ao banco uma vez o que a página precisa.
- Alguns ganhos são ajustes do deploy.

## ideia.md

```md
# Os lugares de sempre
- Uma consulta dentro de um laço (N+1) dá lugar a uma consulta para todas as linhas.
- Um valor calculado várias vezes numa requisição pode ficar numa propriedade de um objeto.
- `composer dump-autoload --optimize` grava um mapa de classe para arquivo.
- Com `--classmap-authoritative`, uma classe fora do mapa não é procurada.
- O PHP guarda caminhos de arquivo resolvidos no cache de realpath (`realpath_cache_size`).
- Junte os pedaços num array e una com `implode`: sem separadores sobrando.
- Veja a documentação do Composer, "Autoloader optimization", e o manual do PHP, "Description of core php.ini directives", entrada `realpath_cache_size`.
```

## nomes.php

```php
<?php

declare(strict_types=1);

$nomes = [];
foreach (['ana', 'bia', 'caio'] as $hospede) {
    $nomes[] = ucfirst($hospede);
}
echo implode(', ', $nomes), "\n";
```

```output
Ana, Bia, Caio
```

```notes
9 = "O separador entra só entre os itens."
```

## deploy.sh

```bash
composer dump-autoload --optimize
composer dump-autoload --classmap-authoritative
```

```notes
1 = "Gera o mapa de classes."
2 = "Também para de procurar fora do mapa."
```

## incidente-classe.log

{{quiz:c3-incident-1}}

# Entre requisições

- No FPM, a memória do PHP acaba com a requisição.
- O que precisa sobreviver vai para o cliente ou para um servidor de cache.

## ideia.md

```md
# Fora do processo
- Uma variável ou propriedade estática dura uma requisição no FPM.
- O cache HTTP deixa o navegador ou um proxy guardar uma resposta: `Cache-Control` diz quem pode guardar e por quanto tempo.
- `private` é só o navegador do próprio visitante; `public` permite também caches compartilhados.
- Com um `ETag`, o cliente pergunta de novo, e um `304` sem corpo diz que a cópia dele ainda vale.
- Um servidor de cache como o Redis é compartilhado por todos os processos e servidores.
- Compare: os mestres do núcleo sobre estratégias de cache e sobre logs, métricas e traces.
```

## etag.php

```php
<?php

declare(strict_types=1);

function responder(string $corpo, ?string $ifNoneMatch): string
{
    $etag = '"' . hash('crc32b', $corpo) . '"';

    return $ifNoneMatch === $etag ? '304 (sem corpo)' : "200 $etag";
}

$primeira = responder('cardapio: sopa', null);
echo $primeira, "\n";
echo responder('cardapio: sopa', substr($primeira, 4)), "\n";
echo responder('cardapio: torta', substr($primeira, 4)), "\n";
```

```output
200 "ed69a1a0"
304 (sem corpo)
200 "b89d9a60"
```

```notes
7 = "A marca é derivada do conteúdo."
9 = "Mesma marca: nada a reenviar."
```

## MaisVendidos.php

{{quiz:c4-trap-1}}

# Extra: benchmarks honestos

- Um laço minúsculo pode medir outra coisa que não o programa.
- Repita, compare e anote o ambiente.

## ideia.md

```md
# Medições pequenas
- Um laço que repete uma entrada pode medir só um cache já aquecido.
- Uma execução é uma amostra; os tempos variam de uma para outra.
- Meça com o mesmo PHP, ajustes e dados da produção.
- Na linha de comando o OPcache fica desligado, a não ser que seja ligado.
```

## medicao.php

```php
<?php

declare(strict_types=1);

$cargas = 0;
$cache = [];
for ($i = 0; $i < 1000; $i++) {
    $cache['eur'] ??= ++$cargas;
}
echo "chamadas: 1000, cargas reais: $cargas\n";
```

```output
chamadas: 1000, cargas reais: 1
```

```notes
8 = "Só a primeira volta faz o trabalho de verdade."
```
