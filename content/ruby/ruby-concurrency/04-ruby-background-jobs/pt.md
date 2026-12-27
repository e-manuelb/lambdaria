+++
title = "Jobs em segundo plano"
npc = "Mestre Bento Geiser"
hello = [
  "Um gêiser responde na hora dele, não quando você bate.",
  "Deixe o pedido comigo e siga. Ele pode ser feito duas vezes, então escreva com cuidado.",
]
after = "Muito bem. Seu serviço agora pode ser repetido, tentado de novo e dividido entre workers sem estrago."

[techniques.ruby-idempotent-jobs]
name = "Faça jobs idempotentes"
desc = "Rodar o job duas vezes tem o mesmo efeito de rodar uma."

[techniques.ruby-retry-jobs-with-limit]
name = "Repita jobs com limite e pausa"
desc = "`retry_on` com número de tentativas e espera, para o job quebrado acabar de lado."

[techniques.ruby-skip-locked-job-table]
name = "Pegue jobs da tabela com `SKIP LOCKED`"
desc = "`FOR UPDATE SKIP LOCKED` faz cada worker pegar uma linha diferente sem esperar."
+++

# Depois, não agora

- O trabalho lento sai do pedido.
- Ele pode rodar mais de uma vez.

## ideia.md

```md
# Depois, não agora
- Um job em segundo plano é um trabalho que a aplicação anota e faz depois, em outro processo, sem deixar a pessoa esperando.
- Muitas filas prometem entrega ao menos uma vez: guardam o job até um worker confirmar que terminou e, se ele morrer antes, o entregam de novo.
- Assim nenhum se perde, e alguns chegam duas vezes. Nem toda fila promete isso: leia o que a sua faz.
```

## reentrega.rb

```ruby
fila = ["varrer o salão"]
tentativas = 0

until fila.empty?
  tarefa = fila.first
  tentativas += 1
  puts "fazendo: #{tarefa}"
  next puts "o worker morreu antes de confirmar" if tentativas == 1

  fila.shift
end
```

```output
fazendo: varrer o salão
o worker morreu antes de confirmar
fazendo: varrer o salão
```

```notes
5 = "Lê, mas deixa na fila."
10 = "Sai só depois da confirmação."
```

# Active Job

- `perform_later` só enfileira.
- Repetir pede limite.

## ideia.md

```md
# Active Job
- Uma classe do Active Job define `perform`. `perform_later` a põe na fila do adaptador configurado; os argumentos precisam ser serializáveis.
- O adaptador de teste guarda os jobs numa lista, para o programa olhar e rodar.
- `retry_on AlgumErro, attempts: 3` o enfileira de novo depois de uma espera, que pode crescer. Acabadas as tentativas, o erro sai.
- `discard_on` descarta o job cujo erro nenhuma repetição conserta. Veja o Rails Guides, "Active Job Basics".
```

## boas_vindas.rb

```ruby
require "active_job"

ActiveJob::Base.logger = Logger.new(nil)
ActiveJob::Base.queue_adapter = :test

class CaixaPostalJob < ActiveJob::Base
  retry_on IOError, attempts: 3

  def perform(nome)
    puts "tentativa #{executions}: #{nome}"
    raise IOError, "o servidor de e-mail caiu"
  end
end

CaixaPostalJob.perform_later("Ana")
jobs = ActiveJob::Base.queue_adapter.enqueued_jobs
puts "na fila: #{jobs.size}"

begin
  ActiveJob::Base.execute(jobs.shift) while jobs.any?
rescue IOError => e
  puts "desistiu: #{e.message}"
end
```

```output
na fila: 1
tentativa 1: Ana
tentativa 2: Ana
tentativa 3: Ana
desistiu: o servidor de e-mail caiu
```

```notes
15 = "Nada roda aqui."
20 = "Cada repetição põe uma entrada nova na lista."
```

## armadilha-recibo.rb

{{quiz:c2-trap-1}}

## incidente-fila.log

{{quiz:c2-incident-1}}

# Seguro repetir

- Uma chave diz que foi feito.
- O banco garante.

## ideia.md

```md
# Seguro repetir
- Um job idempotente tem o mesmo efeito rodando uma vez ou duas.
- Escolha uma chave que dê nome ao trabalho, como o número do pedido, numa coluna `PRIMARY KEY` ou `UNIQUE`.
- `INSERT ... ON CONFLICT DO NOTHING` não grava linha quando a chave já existe, e `cmd_tuples` diz quantas entraram.
- Grave a chave e o efeito juntos, na mesma transação, sempre que o efeito estiver no mesmo banco.
- Compare com o mestre de idempotência do núcleo do Lambdaria, a técnica `idempotency-key`, se você já o tiver.
```

## cobranca.rb

```ruby
require "pg"

db = PG.connect(ENV.fetch("DATABASE_URL"))
db.exec("CREATE TABLE cobrancas (pedido text PRIMARY KEY, centavos int)")

def cobrar(db, pedido, centavos)
  result = db.exec_params(
    "INSERT INTO cobrancas VALUES ($1, $2) ON CONFLICT DO NOTHING", [pedido, centavos]
  )
  result.cmd_tuples == 1 ? "cobrado" : "já cobrado"
end

2.times { puts cobrar(db, "A-17", 500) }
p db.exec("SELECT * FROM cobrancas").values
```

```output
cobrado
já cobrado
[["A-17", "500"]]
```

```notes
4 = "Uma linha por pedido, aconteça o que acontecer."
10 = "Zero quer dizer que já estava lá."
```

## incidente-cobranca.log

{{quiz:c3-incident-1}}

# Uma fila numa tabela

- Trave a linha que pegar.
- Pule as já pegas.

## ideia.md

```md
# Uma fila numa tabela
- Uma tabela pode ser a fila. O worker abre uma transação, escolhe uma linha pendente com `FOR UPDATE`, faz o trabalho, marca e confirma.
- `FOR UPDATE` trava a linha até a transação acabar. `SKIP LOCKED` faz as outras pularem a linha, sem esperar.
- Se a conexão de um worker cair, a transação é desfeita e a linha fica livre de novo.
- Veja a documentação do PostgreSQL, "SELECT", seção "The Locking Clause".
```

## pegar.rb

```ruby
require "pg"

primeiro = PG.connect(ENV.fetch("DATABASE_URL"))
segundo = PG.connect(ENV.fetch("DATABASE_URL"))
primeiro.exec("CREATE TABLE tarefas (id int PRIMARY KEY, feita boolean DEFAULT false)")
primeiro.exec("INSERT INTO tarefas (id) VALUES (1), (2), (3)")

CLAIM = "SELECT id FROM tarefas WHERE NOT feita ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED".freeze

operarios = [primeiro, segundo]
operarios.each do |db|
  db.exec("BEGIN")
  puts "pegou o job #{db.exec(CLAIM).getvalue(0, 0)}"
end
primeiro.exec("COMMIT")
segundo.exec("COMMIT")
```

```output
pegou o job 1
pegou o job 2
```

```notes
8 = "Uma linha, e só se ninguém a segura."
12 = "Duas transações abertas ao mesmo tempo."
```

## incidente-dobro.log

{{quiz:c4-incident-1}}

# Extra: workers

- Um pool roda vários juntos.
- Pare terminando antes.

## ideia.md

```md
# Extra: workers
- `Concurrent::FixedThreadPool` mantém algumas threads e entrega a elas os blocos que você passa a `post`.
- `Concurrent::Promises.future { }` roda um bloco e guarda o que saiu: `value` para o resultado, `reason` para o erro, como um `ArgumentError`.
- Um desligamento gentil para de pegar trabalho novo, dá um tempo aos jobs em andamento e devolve à fila os inacabados.
- Sidekiq (Redis, licença LGPL) e Solid Queue (um banco de dados, padrão do Rails 8) são duas filas feitas sobre essas ideias.
- Veja a documentação do concurrent-ruby, "Thread Pools".
```

## desligar.rb

```ruby
require "concurrent"

pool = Concurrent::FixedThreadPool.new(2)
feitos = Concurrent::Array.new
%w[toalhas sabão roupões].each do |coisa|
  pool.post { sleep 0.05 and feitos << coisa }
end

pool.shutdown
puts "aceita mais: #{pool.running?}"
pool.wait_for_termination(5)
puts "terminados: #{feitos.sort.join(", ")}"
```

```output
aceita mais: false
terminados: roupões, sabão, toalhas
```

```notes
9 = "Daqui em diante, nada novo."
11 = "Dá até 5 segundos às tarefas em andamento."
```
