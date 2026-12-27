+++
title = "Fibers e Async"
npc = "Mestre Ciro Fonte"
hello = [
  "Sente junto à fonte. Aqui um banhista sai para outro entrar.",
  "Ninguém é empurrado para fora d'água: cada um sai quando só resta esperar.",
]
after = "Muito bem. Agora você espera muitas coisas de uma vez, com limite e prazo."

[techniques.ruby-fibers-for-waits-threads-for-blocking]
name = "Fibers para esperas, threads para o que trava"
desc = "Use fibers quando as chamadas cooperam com o scheduler; dê uma thread à biblioteca que não coopera."

[techniques.ruby-timeout-every-async-task]
name = "Dê prazo a toda tarefa `Async`"
desc = "`with_timeout` encerra uma espera que poderia durar para sempre."

[techniques.ruby-bound-the-fan-out]
name = "Limite o leque de tarefas"
desc = "Um `Async::Semaphore` limita quantas tarefas chegam juntas a um serviço."
+++

# Parar e seguir

- Uma fiber pausa onde você manda.
- `resume` a traz de volta.

## ideia.md

```md
# Parar e seguir
- Uma `Fiber` é um bloco que pausa no meio e continua depois, na mesma thread.
- `resume` roda até um `Fiber.yield` ou até o fim. O valor passado ao `yield`, ou o último do bloco, é o que `resume` devolve.
- A conversa vai nos dois sentidos: o que você passa ao próximo `resume` é o que o `yield` parado devolve.
- Chamar `resume` numa fiber encerrada lança `FiberError`. Veja a documentação do Ruby, "Fiber".
```

## pao.rb

```ruby
padeiro = Fiber.new do
  Fiber.yield "sovar"
  Fiber.yield "descansar"
  "assar"
end

3.times { puts padeiro.resume }
puts "viva: #{padeiro.alive?}"

begin
  padeiro.resume
rescue FiberError => e
  puts e.message
end
```

```output
sovar
descansar
assar
viva: false
attempt to resume a terminated fiber
```

```notes
1 = "Nada roda ainda."
8 = "O bloco terminou: a fiber acabou."
```

# O scheduler de fibers

- Uma espera entrega a thread.
- A gem `async` traz o scheduler.

## ideia.md

```md
# O scheduler de fibers
- Um fiber scheduler, instalado numa thread com `Fiber.set_scheduler`, faz a fiber que espera dar lugar a outra.
- A gem `async` traz um. `Sync { }` e `Async { }` rodam tarefas sob ele, e `task.async { }` inicia uma tarefa filha, que roda na hora até a primeira espera.
- `sleep` e as leituras de socket ou pipe do próprio Ruby cooperam. Uma chamada a uma extensão em C que espera por conta própria não coopera e trava a thread inteira.
- `task.wait` espera a tarefa e entrega o valor. Veja a documentação do Ruby, "Fiber::Scheduler", e a do async.
```

## cozinha.rb

```ruby
require "async"

puts "fora: #{Fiber.scheduler.inspect}"

Sync do |task|
  puts "dentro: #{Fiber.scheduler.class}"

  panelas = %w[arroz feijão].map do |comida|
    task.async do
      sleep 0.1
      "#{comida} no ponto"
    end
  end

  puts panelas.map(&:wait)
end
```

```output
fora: nil
dentro: Async::Reactor
arroz no ponto
feijão no ponto
```

```notes
10 = "Cada tarefa espera aqui sem segurar a thread."
15 = "Resultados na ordem de criação."
```

## incidente-tempo.log

{{quiz:c2-incident-1}}

# Muitas de uma vez, com limite

- Uma barreira espera o grupo.
- Um semáforo põe o teto.

## ideia.md

```md
# Muitas de uma vez, com limite
- `Async::Barrier` agrupa tarefas: `barreira.async { }` inicia uma e `barreira.wait` espera todas, lançando as falhas.
- `Async::Semaphore.new(n)` deixa só `n` tarefas por vez passar do `acquire`, ou do `async` dele.
- Sem limite, mil itens viram mil pedidos de uma vez, e o outro lado pode recusar.
- No Lambdaria, o servidor roda cada conexão como uma tarefa do Tokio: veja `crates/server/src/ws.rs`.
```

## recepcao.rb

```ruby
require "async"
require "async/barrier"
require "async/semaphore"
require "socket"

def atender(server, task)
  loop do
    client = server.accept
    task.async do
      client.puts "boas-vindas #{client.gets.chomp}"
      client.close
    end
  end
end

def chegar(porta, nome)
  socket = TCPSocket.new("127.0.0.1", porta)
  socket.puts nome
  socket.gets.chomp.tap { socket.close }
end

server = TCPServer.new("127.0.0.1", 0)

Sync do |task|
  porta = task.async { atender(server, task) }
  barreira = Async::Barrier.new
  limite = Async::Semaphore.new(2, parent: barreira)
  hospedes = %w[Ana Bia Caio].map do |nome|
    limite.async { chegar(server.addr[1], nome) }
  end
  barreira.wait
  puts hospedes.map(&:wait)
  porta.stop
end
```

```output
boas-vindas Ana
boas-vindas Bia
boas-vindas Caio
```

```notes
22 = "Uma porta escolhida pelo sistema, só nesta máquina."
27 = "Dois hóspedes no balcão."
```

## incidente-cotacoes.log

{{quiz:c3-incident-1}}

# Prazos

- `with_timeout` marca um prazo.
- O `ensure` ainda roda.

## ideia.md

```md
# Prazos
- `task.with_timeout(segundos) { }` lança `Async::TimeoutError` dentro do bloco quando o tempo acaba.
- A interrupção cai onde a tarefa está esperando. O `ensure` roda na saída, então libere os recursos ali.
- `task.stop` cancela uma tarefa de fora, também na próxima espera dela.
- Não engula esse erro com um `rescue` amplo dentro do bloco: o trabalho seguiria sem prazo.
```

## balsa.rb

```ruby
require "async"

Sync do |task|
  task.with_timeout(0.1) do
    puts "esperando a balsa"
    sleep 5
  ensure
    puts "corda solta"
  end
rescue Async::TimeoutError => e
  puts "desisti: #{e.message}"
end

Sync do |task|
  vigia = task.async { loop { sleep 0.05 } }
  vigia.stop
  puts "vigia parado: #{vigia.stopped?}"
end
```

```output
esperando a balsa
corda solta
desisti: execution expired
vigia parado: true
```

```notes
6 = "O prazo chega enquanto ela espera."
15 = "Este laço nunca termina sozinho."
```

## incidente-travada.log

{{quiz:c4-incident-1}}

# Extra: o que trava

- Há chamadas que ignoram o scheduler.
- Uma thread pode carregá-las.

## ideia.md

```md
# Extra: o que trava
- `Fiber.blocking { }` desliga a cooperação dentro do bloco. Ele mostra o que uma chamada teimosa em C faz com as outras tarefas.
- Fibers são baratas e servem para muitas esperas. Uma biblioteca que trava pede uma thread própria, cujo `value` a tarefa espera sem parar o resto.
- Gems como `async-websocket` montam conexões longas sobre esse modelo.
```

## teimosa.rb

```ruby
require "async"

def visitar(conta, pausa)
  conta[:agora] += 1
  conta[:maximo] = conta.values.max
  pausa.call
  conta[:agora] -= 1
end

def pico(pausa)
  conta = { agora: 0, maximo: 0 }
  Sync do |task|
    Array.new(3) { task.async { visitar(conta, pausa) } }.each(&:wait)
  end
  conta[:maximo]
end

puts "cooperando: #{pico(-> { sleep 0.05 })}"
puts "travando: #{pico(-> { Fiber.blocking { sleep 0.05 } })}"
```

```output
cooperando: 3
travando: 1
```

```notes
19 = "Uma espera por vez."
```

## armadilha-sensores.rb

{{quiz:c5-trap-1}}
