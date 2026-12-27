+++
title = "Threads e a GVL"
npc = "Mestra Iara Vapor"
hello = [
  "Muitas fontes fervem ao mesmo tempo nesta ilha.",
  "Uma só mão mexe o caldeirão, e mesmo assim a sopa desanda.",
]
after = "Bem mexido: espere cada thread, proteja os dados e dê um tamanho à fila."

[techniques.ruby-join-every-thread]
name = "Dê `join` em toda thread criada"
desc = "Espere cada thread com `join` ou `value`. Assim o erro dela também chega a você."

[techniques.ruby-gvl-is-not-thread-safety]
name = "A GVL não torna seu código seguro"
desc = "Uma thread pode perder a GVL entre ler um valor e gravá-lo de volta."

[techniques.ruby-mutex-guards-the-data]
name = "O mutex protege o dado, não o código"
desc = "Toda leitura e escrita do mesmo dado passa pelo mesmo `Mutex`."

[techniques.ruby-queue-not-shared-array]
name = "`Queue` no lugar de um array dividido"
desc = "Passe trabalho entre threads por uma `Queue`, que espera e acorda por você."

[techniques.ruby-sizedqueue-bounds-work]
name = "Limite o trabalho com `SizedQueue`"
desc = "Uma fila com tamanho máximo faz o produtor rápido esperar."
+++

# Criar e esperar

- `Thread.new` roda um bloco em paralelo.
- `join` espera; `value` espera e devolve.

## ideia.md

```md
# Criar e esperar
- `Thread.new { }` começa o bloco em outra thread e volta na hora. Os argumentos de `new` viram os parâmetros do bloco.
- `join` espera a thread terminar. `value` também espera e entrega o último resultado do bloco.
- Um erro que encerra a thread é lançado de novo em quem chama `join` ou `value`. Ele também é avisado na saída de erro, a menos que `report_on_exception` seja `false`.
- Quando o programa principal termina, as outras threads são encerradas, prontas ou não. Veja a documentação do Ruby, "Thread".
```

## chas.rb

```ruby
ervas = %w[menta salvia]

chaleiras = ervas.map do |erva|
  Thread.new(erva) do |nome|
    sleep 0.05
    "chá de #{nome}"
  end
end

puts chaleiras.map(&:value)
```

```output
chá de menta
chá de salvia
```

```notes
4 = "Uma thread por erva."
10 = "Espera na ordem do array."
```

## saida.rb

```ruby
Thread.new do
  sleep 5
  puts "sopa pronta"
end

puts "fechando a pousada"
```

```output
fechando a pousada
```

```notes
2 = "Ninguém espera esta thread."
```

# A GVL

- Só uma thread roda código Ruby por vez.
- Quem espera passa a vez.

## ideia.md

```md
# A GVL
- O CRuby tem uma Global VM Lock, a GVL: dentro de um Ractor, só a thread que a segura roda código Ruby.
- A thread a solta enquanto espera algo de fora: `sleep`, um socket, um arquivo, a resposta do banco.
- Por isso várias esperas acontecem juntas, enquanto os cálculos em Ruby se revezam, um de cada vez.
- `status` mostra o que a thread está fazendo, como `"run"` ou `"sleep"`.
- No Rust do Lambdaria, dado mutável compartilhado sem trava nem tipo atômico nem compila: compare com `Arc<Mutex<_>>`.
```

## esperando.rb

```ruby
threads = Array.new(4) do
  Thread.new { sleep }
end

sleep 0.01 until threads.all? { |t| t.status == "sleep" }
puts "esperando ao mesmo tempo: #{threads.size}"
threads.each(&:wakeup).each(&:join)
```

```output
esperando ao mesmo tempo: 4
```

```notes
2 = "`sleep` sem tempo espera até ser acordada."
5 = "As quatro esperam juntas."
```

# Corridas

- `+=` são vários passos.
- Um `Mutex` os junta num só.

## ideia.md

```md
# Corridas
- `@total += x` lê `@total`, calcula `x`, soma e grava. Outra thread pode rodar entre esses passos, e uma das mudanças se perde.
- A GVL protege o interpretador, não os seus dados. Ela não diz em que ponto a sua thread é interrompida.
- `Mutex#synchronize { }` deixa uma thread por vez entrar no bloco e solta a trava mesmo se ele lançar um erro.
- Use o mesmo mutex em todo lugar que mexe no mesmo dado. Veja a documentação do Ruby, "Thread::Mutex".
```

## pedagio.rb

```ruby
class Cabine
  attr_reader :solto, :seguro

  def initialize
    @solto = 0
    @seguro = 0
    @trava = Mutex.new
  end

  def tarifa
    sleep 0.05
    10
  end

  def passar
    @solto += tarifa
    @trava.synchronize { @seguro += tarifa }
  end
end

cabine = Cabine.new
Array.new(3) { Thread.new { cabine.passar } }.each(&:join)
puts "sem trava: #{cabine.solto}"
puts "com trava: #{cabine.seguro}"
```

```output
sem trava: 10
com trava: 30
```

```notes
11 = "Toda thread já leu o total antigo."
17 = "Ler, calcular e gravar lá dentro."
```

## incidente-acessos.log

{{quiz:c3-incident-1}}

# Filas entre threads

- `Queue` espera e acorda.
- `SizedQueue` guarda só até um limite.

## ideia.md

```md
# Filas entre threads
- `Queue` pode ser dividida sem medo. `<<` põe, `pop` tira e, se estiver vazia, espera o próximo item.
- `close` avisa que não vem mais nada. O que está dentro ainda sai; depois disso, `pop` devolve `nil` na hora. Pôr algo nela lança `ClosedQueueError`.
- `SizedQueue.new(n)` guarda no máximo `n` itens: `<<` espera enquanto ela está cheia. Isso segura um produtor apressado.
- Veja a documentação do Ruby, "Thread::Queue" e "Thread::SizedQueue".
```

## padaria.rb

```ruby
prateleira = SizedQueue.new(2)

vendedor = Thread.new do
  vendidos = []
  while (pao = prateleira.pop)
    vendidos << pao
  end
  vendidos
end

1.upto(5) { |n| prateleira << "pão #{n}" }
prateleira.close
puts vendedor.value.join(", ")
```

```output
pão 1, pão 2, pão 3, pão 4, pão 5
```

```notes
1 = "No máximo dois pães esperando."
12 = "O `nil` que vem depois encerra o laço."
```

## incidente-memoria.log

{{quiz:c4-incident-1}}

# Extra: construir uma vez

- `||=` não é um passo só.
- Uma variável de condição espera novidade.

## ideia.md

```md
# Extra: construir uma vez
- `@x ||= build` olha `@x` e, se estiver vazio, constrói e grava. Duas threads podem achá-lo vazio.
- Um valor montado antes de qualquer thread começar não tem o que disputar; um preguiçoso é dado compartilhado como outro qualquer.
- `ConditionVariable` deixa uma thread dormir, soltando um mutex, até outra chamar `signal` ou `broadcast`. `Queue` resolve a maioria desses casos com menos código.
```

## portao.rb

```ruby
trava = Mutex.new
abriu = ConditionVariable.new
aberto = false

hospede = Thread.new do
  trava.synchronize do
    abriu.wait(trava) until aberto
    "hóspede entra"
  end
end

trava.synchronize do
  aberto = true
  abriu.broadcast
end
puts hospede.value
```

```output
hóspede entra
```

```notes
7 = "Confira de novo ao acordar."
```

## armadilha-rotas.rb

{{quiz:c5-trap-1}}

## incidente-miniaturas.log

{{quiz:c5-incident-1}}
