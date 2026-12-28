+++
title = "Alocações e profiling"
npc = "Mestre Tito Conta-Gotas"
hello = [
  "Conte as gotas antes de culpar o cano.",
  "Palpite é de graça. Por isso vale tão pouco.",
]
after = "Muito bem. Primeiro você contou, só depois mexeu no código."

[techniques.ruby-count-allocations-first]
name = "Conte as alocações antes de otimizar"
desc = "Meça quantos objetos o código cria, mude-o e conte de novo."

[techniques.ruby-freeze-literals-in-hot-code]
name = "Congele os literais no código quente"
desc = "Com `# frozen_string_literal: true`, um literal fixo não é uma String nova a cada chamada."

[techniques.ruby-profile-before-optimizing]
name = "Perfile antes de otimizar"
desc = "Descubra para onde vão de fato o tempo ou os objetos, e mude isso."
+++

# Conte antes de mudar

- Criar e coletar objetos custa tempo.
- Um contador em volta do bloco.

## ideia.md

```md
# Conte antes de mudar
- Cada objeto que o Ruby cria é trabalho agora e, depois, trabalho para o coletor de lixo.
- `GC.stat(:total_allocated_objects)` só cresce. Leia antes e depois de um bloco: a diferença é o que foi criado no meio.
- A própria medição pode somar um ou dois objetos. Rode o código 1.000 vezes e use divisão inteira: esse ruído some e sobram os objetos por chamada.
- As contagens dependem da versão do Ruby, então compare antes e depois na mesma.
- Veja a documentação do Ruby, \"GC\" (`stat`).
```

## contar.rb

```ruby
def alocacoes
  antes = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - antes
end

def por_chamada(&)
  alocacoes { 1_000.times(&) } / 1_000
end

barco = "gaivota"
puts(por_chamada { "kg" })
puts(por_chamada { :kg })
puts(por_chamada { barco.upcase })
puts(por_chamada { barco.upcase.reverse })
```

```output
1
0
1
2
```

```notes
12 = "Um literal String é um objeto novo."
13 = "Um Symbol não é."
15 = "Dois passos, duas Strings novas."
```

# Pergunte a um profiler de memória

- Qual classe, qual linha.
- Alocados e retidos.

## ideia.md

```md
# Pergunte a um profiler de memória
- A gem `memory_profiler` roda um bloco e registra cada objeto criado nele.
- **Alocados** (allocated) conta tudo o que foi criado. **Retidos** (retained) conta o que continua vivo depois do bloco e de uma coleta.
- O relatório tem linhas por classe e por local (arquivo e linha), para alocados e para retidos: `allocated_objects_by_class`, `retained_objects_by_location` e assim por diante.
- `report.pretty_print` imprime tudo. É longo, então escolha as linhas de que precisa.
- O rastreamento deixa o programa bem mais lento: use numa amostra do trabalho, não no tráfego real.
- Compare: o alocador que conta, em `rust-profiling-and-benchmarks`.
- Veja a documentação do `memory_profiler`, README.
```

## relatorio.rb

```ruby
require "memory_profiler"

guardados = []

def rotulo(caixa) = "caixa-".dup << caixa.to_s

relatorio = MemoryProfiler.report do
  500.times do |caixa|
    texto = rotulo(caixa)
    guardados << texto if caixa < 100
  end
end

puts "alocados: #{relatorio.total_allocated}"
puts "retidos: #{relatorio.total_retained}"
relatorio.allocated_objects_by_class.each { |linha| puts "#{linha[:data]} #{linha[:count]}" }
relatorio.allocated_objects_by_location.each do |linha|
  puts "#{File.basename(linha[:data])} #{linha[:count]}"
end
```

```output
alocados: 1500
retidos: 100
String 1500
relatorio.rb:5 1500
```

```notes
5 = "Três Strings por chamada."
10 = "Só estas sobrevivem ao bloco."
```

## incidente-endpoint.log

{{quiz:c2-incident-1}}

# Mais barato na contagem

- Menos objetos para o mesmo resultado.
- Conte as duas versões.

## ideia.md

```md
# Mais barato na contagem
- `# frozen_string_literal: true`, no topo do arquivo, congela os literais dele. Um literal de texto fixo passa a ser um único objeto compartilhado.
- `+""` dá uma String mutável quando você precisa. `<<` a altera no lugar; `+` e `+=` montam outra.
- Cada passo de um encadeamento como `map` e depois `select` monta o próprio Array, e o que o bloco criar para cada elemento. `each_with_object` junta num resultado só.
- Um Symbol é um objeto por nome. Um Hash com chaves Symbol não precisa de uma String nova para consultar.
- Isso importa no código que roda muitas vezes. No resto, escreva o que se lê melhor.
```

## montar.rb

```ruby
# frozen_string_literal: true

def alocacoes
  antes = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - antes
end

def por_item(&)
  alocacoes(&) / 1_000
end

linhas = Array.new(1_000) { |id| [id, "barco"] }
encadeado = por_item do
  linhas.map { |id, nome| [id, nome.upcase] }.select { |_, nome| nome.start_with?("B") }.to_h
end
direto = por_item do
  linhas.each_with_object({}) do |(id, nome), achados|
    maiusculo = nome.upcase
    achados[id] = maiusculo if maiusculo.start_with?("B")
  end
end
puts encadeado
puts direto

diario = +""
puts(por_item { 1_000.times { diario << "x" } })
texto = ""
puts(por_item { 1_000.times { texto += "x" } })
```

```output
2
1
0
1
```

```notes
15 = "Um par (Array) e uma String por linha."
19 = "Só a String."
27 = "Acrescenta à mesma String."
29 = "Uma String nova a cada vez."
```

## chaves.rb

```ruby
def alocacoes
  antes = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - antes
end

def por_chamada(&)
  alocacoes { 1_000.times(&) } / 1_000
end

por_texto = { "kg" => 3 }
por_nome = { kg: 3 }
puts(por_chamada { por_texto.fetch("kg") })
puts(por_chamada { por_nome.fetch(:kg) })
```

```output
1
0
```

```notes
13 = "Sem o comentário mágico: uma String nova como chave."
```

## chaves_congeladas.rb

```ruby
# frozen_string_literal: true

def alocacoes
  antes = GC.stat(:total_allocated_objects)
  yield
  GC.stat(:total_allocated_objects) - antes
end

def por_chamada(&)
  alocacoes { 1_000.times(&) } / 1_000
end

por_texto = { "kg" => 3 }
puts(por_chamada { por_texto.fetch("kg") })
```

```output
0
```

```notes
14 = "Em chaves.rb, sem o comentário, deu 1."
```

## armadilha_nomes.rb

{{quiz:c3-trap-1}}

# Tempo, como ideia

- Os segundos mudam a cada execução.
- As contagens não.

## ideia.md

```md
# Tempo, como ideia
- `Benchmark.realtime` devolve os segundos que o bloco levou. A gem `benchmark-ips` repete o bloco por alguns segundos e informa execuções por segundo.
- O tempo depende da máquina, do que mais está rodando, de calor e energia, do aquecimento e do JIT.
- Compare duas versões na mesma máquina, na mesma execução, e repita. Diferença menor que o ruído não quer dizer nada.
- Um trecho pequeno mais rápido não é uma requisição mais rápida: veja quanto da requisição ele era.
- Por isso estas lições imprimem contagens e mostram tempos só como um exemplo registrado.
- Veja a documentação do Ruby, \"Benchmark\", e a do `benchmark-ips`.
```

## medir.rb

```ruby
require "benchmark"
require "benchmark/ips"

nomes = Array.new(1_000) { "barco" }

segundos = Benchmark.realtime do
  100.times { nomes.map(&:upcase).map { |nome| nome + "!" } }
end
puts "100 execuções: #{segundos.round(3)} s"

Benchmark.ips do |x|
  x.report("duas passadas") do
    nomes.map(&:upcase).map { |nome| nome + "!" }
  end
  x.report("uma passada") do
    nomes.map { |nome| nome.upcase << "!" }
  end
  x.compare!
end
```

## saida.txt

```text
# Uma execução num notebook. A sua será diferente.
100 execuções: 0.012 s
ruby 4.0.10 (2026-11-19 revision a704b7cd95) +PRISM [arm64-darwin27]
Warming up --------------------------------------
       duas passadas   965.000 i/100ms
         uma passada     1.464k i/100ms
Calculating -------------------------------------
       duas passadas      9.375k (± 1.7%) i/s  (106.67 μs/i) -     47.285k in   5.043846s
         uma passada     14.884k (± 2.0%) i/s   (67.19 μs/i) -     74.664k in   5.016425s

Comparison:
  uma passada:    14883.9 i/s
duas passadas:     9374.8 i/s - 1.59x  slower
```

## incidente-capacidade.log

{{quiz:c4-incident-1}}

# Extra: profilers por amostragem

- Perguntar onde, muitas vezes por segundo.
- Ler o flame graph.

## ideia.md

```md
# Extra: profilers por amostragem
- Um **profiler por amostragem** olha a pilha muitas vezes por segundo. Os métodos vistos com frequência são onde o tempo vai. Custa bem menos que rastrear cada objeto.
- `stackprof` é uma gem que você põe em volta do código. O modo `:cpu` conta o tempo no processador; `:wall` conta todo o tempo decorrido, esperas inclusive.
- `rbspy` é um programa à parte que lê de fora as pilhas de um processo Ruby em execução, sem mudar o código dele. Pode exigir permissões extras.
- No relatório, **total** inclui os métodos chamados a partir do quadro; **self** (`SAMPLES` no stackprof) é o tempo no próprio quadro.
- Um **flame graph** desenha as pilhas: a largura é a fatia das amostras, não a ordem no tempo.
```

## amostrar.rb

```ruby
require "stackprof"

def total(linhas) = linhas.sum { |linha| linha.to_s.reverse.to_i }

linhas = Array.new(10_000) { |i| i }
# raw: true guarda as pilhas que o flame graph usa
StackProf.run(mode: :cpu, raw: true, out: "perfil.dump") do
  300.times { total(linhas) }
end
```

## perfil.sh

```bash
bundle exec stackprof perfil.dump --text
bundle exec stackprof --d3-flamegraph perfil.dump > flame.html

# de fora, num processo em execução
sudo rbspy record --pid 4321
```

## incidente-cache.log

{{quiz:c5-incident-1}}
