+++
title = "Ractors"
npc = "Mestra Dalva Arenito"
hello = [
  "Aqui cada piscina tem o próprio fogão e a própria colher.",
  "O que passa de uma para outra é copiado, congelado ou entregue de vez.",
]
after = "Muito bem. Várias piscinas fervem lado a lado e nada vaza entre elas."

[techniques.ruby-share-before-sending-to-ractor]
name = "Torne o dado compartilhável antes de dividir"
desc = "`Ractor.make_shareable` congela o objeto até o fundo, e os Ractors podem usar o mesmo."

[techniques.ruby-ractors-for-cpu]
name = "Ractors para CPU, não para esperar"
desc = "Ractors rodam Ruby em vários núcleos. Esperas já se sobrepõem com threads ou fibers."

[techniques.ruby-results-through-ports]
name = "Resultados voltam por uma porta"
desc = "O `Ractor` que cria uma `Ractor::Port` recebe dela; os outros só enviam."
+++

# Uma trava própria

- Cada Ractor tem a própria GVL.
- Variáveis de fora ficam fora.

## ideia.md

```md
# Uma trava própria
- `Ractor.new { }` roda um bloco com trava própria, então dois Ractors rodam Ruby ao mesmo tempo em núcleos diferentes.
- O bloco não alcança variáveis locais de fora: `Ractor.new` lança `ArgumentError`. Passe o que ele precisa como argumento.
- `value` espera o Ractor e entrega o resultado do bloco; `join` só espera.
- O Ruby avisa que a API é experimental. Veja a documentação do Ruby, "Ractor".
```

## isolado.rb

```ruby
limite = 10

begin
  Ractor.new { limite * 2 }
rescue ArgumentError => e
  puts e.message
end

dobrado = Ractor.new(limite) { |n| n * 2 }
puts dobrado.value
```

```output
can not isolate a Proc because it accesses outer variables (limite).
20
```

```notes
5 = "Recusado antes de começar."
9 = "O valor entra como argumento."
```

# O que atravessa

- Congelado até o fundo é dividido.
- O resto é copiado ou movido.

## ideia.md

```md
# O que atravessa
- Um objeto compartilhável é congelado até o fundo, e os Ractors usam o mesmo objeto. `Ractor.make_shareable` faz esse congelamento profundo.
- Qualquer outra coisa passada a um Ractor é copiada: mudanças de um lado não aparecem no outro.
- `send(objeto, move: true)` entrega o objeto em vez de copiar. Quem enviou não o usa mais: uma chamada lança `Ractor::MovedError`.
- O Rust confere isso ao compilar, com `Send` e `Sync`; o Ruby confere quando o programa roda. Veja a documentação, "ractor.md".
```

## travessia.rb

```ruby
cesta = [["figo"]]

operario = Ractor.new do
  minha = Ractor.receive
  minha.first << "ameixa"
  minha
end
operario.send(cesta)
puts "lá: #{operario.value}"
puts "cá: #{cesta}"

puts Ractor.shareable?(cesta)
Ractor.make_shareable(cesta)
puts Ractor.shareable?(cesta)
puts cesta.first.first.frozen?
```

```output
lá: [["figo", "ameixa"]]
cá: [["figo"]]
false
true
true
```

```notes
8 = "Um `send` comum copia."
13 = "Congela todos os objetos de dentro."
```

## incidente-movido.log

{{quiz:c2-incident-1}}

# Mensagens e portas

- `send` entra, `receive` lê.
- A porta traz as respostas.

## ideia.md

```md
# Mensagens e portas
- `ractor.send(x)`, ou `<<`, põe uma mensagem na caixa daquele Ractor; lá dentro, `Ractor.receive` pega a próxima.
- `Ractor::Port.new` cria uma porta para respostas. Quem a tiver pode enviar; só o Ractor que a criou pode usar `receive` ou `close`.
- A porta não diz quando quem envia terminou. Conte as respostas ou combine um valor que signifique fim.
- Depois do `close`, enviar lança `Ractor::ClosedError`. Veja a documentação do Ruby, "Ractor::Port".
```

## chegadas.rb

```ruby
porta = Ractor::Port.new

carros = %w[balsa carroça].map do |nome|
  Ractor.new(porta, nome) do |saida, quem|
    saida << "#{quem} chegou"
    :ok
  end
end

puts Array.new(2) { porta.receive }.sort
p carros.map(&:value)
porta.close
```

```output
balsa chegou
carroça chegou
[:ok, :ok]
```

```notes
10 = "Dois remetentes, duas respostas, em qualquer ordem."
```

## incidente-esteira.log

{{quiz:c3-incident-1}}

# Onde quebra

- Muito código Ruby não está pronto.
- Estado compartilhado dá erro.

## ideia.md

```md
# Onde quebra
- Ractors são experimentais: a API pode mudar, e muitas gems não foram escritas para eles.
- Fora do Ractor principal, variáveis globais lançam `Ractor::IsolationError`, e o mesmo vale para constantes ou variáveis de instância de classe com objetos não compartilháveis.
- Um erro dentro do Ractor chega ao `value` como `Ractor::RemoteError`, com o original em `cause`.
- Quando uma biblioteca guarda estado global, processos separados fazem o mesmo serviço com segurança. Veja o NEWS do Ruby 4.0, "Ractor".
```

## visitas.rb

```ruby
$visitas = 0 # rubocop:disable Style/GlobalVars

hospede = Ractor.new { $visitas += 1 } # rubocop:disable Style/GlobalVars

begin
  hospede.value
rescue Ractor::RemoteError => e
  puts e.cause.message
end
```

```output
can not access global variable $visitas from non-main Ractor
```

```notes
8 = "O motivo real está um nível abaixo."
```

## armadilha-precos.rb

{{quiz:c4-trap-1}}

## incidente-importacao.log

{{quiz:c4-incident-1}}

# Extra: qual ferramenta

- Threads esperam, Ractors calculam.
- Processos não dividem nada.

## ideia.md

```md
# Extra: qual ferramenta
- Threads e fibers sobrepõem esperas. Elas não aceleram cálculo em Ruby puro.
- Ractors rodam cálculos em paralelo num só processo, sob as regras de isolamento.
- Um processo criado com `fork` ganha a própria cópia da memória e responde por um pipe ou um banco. Os workers do Puma são processos, cada um com várias threads.
```

## filho.rb

```ruby
leitor, escritor = IO.pipe

pid = fork do
  leitor.close
  escritor.puts((1..10).sum)
end

escritor.close
puts "do filho: #{leitor.gets}"
Process.wait(pid)
```

```output
do filho: 55
```

```notes
3 = "O bloco roda em outro processo."
8 = "O pai só lê."
```
