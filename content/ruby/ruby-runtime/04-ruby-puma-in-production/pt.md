+++
title = "Puma em produção"
npc = "Mestra Amália Timoneira"
hello = [
  "Barco cheio pede mais remos, não mais gritos.",
  "Todo deploy é uma troca de tripulação em alto-mar. Faça sem derrubar ninguém.",
]
after = "Mão firme. O barco segue enquanto a tripulação troca."

[techniques.ruby-pool-matches-threads]
name = "Threads por worker batem com o pool"
desc = "Cada thread que consulta precisa de uma conexão, então o pool cobre todas."

[techniques.ruby-preload-for-copy-on-write]
name = "preload_app! para o copy-on-write"
desc = "Carregue uma vez antes do fork, e abra conexões e threads em cada worker."

[techniques.ruby-drain-on-sigterm]
name = "Drene no SIGTERM"
desc = "Um worker que está parando termina o que atende antes de sair."

[techniques.ruby-restart-bloated-workers]
name = "Reinicie workers inchados"
desc = "Dê a cada worker um limite de memória e troque-o, enquanto procura a causa."
+++

# Workers vezes threads

- Um processo mestre e os workers.
- Threads dentro de cada worker.

## ideia.md

```md
# Workers vezes threads
- O Puma roda como um processo mestre que faz fork de **workers**. Cada worker é um processo Ruby completo, com o próprio pool de threads.
- `threads 3, 3` define o mínimo e o máximo desse pool, por worker. As requisições atendidas ao mesmo tempo chegam a workers vezes o máximo de threads.
- `WEB_CONCURRENCY` define o número de workers quando a configuração não define.
- Dentro de um worker, o GVL deixa uma thread por vez rodar código Ruby. Threads ajudam enquanto as requisições esperam um banco ou outro serviço, não enquanto calculam.
- Para calcular em paralelo, some workers, até onde os núcleos e a memória permitirem.
- Veja a documentação do Puma, README.
```

## puma.rb

```ruby
# config/puma.rb
threads_count = ENV.fetch("RAILS_MAX_THREADS", 3).to_i
threads threads_count, threads_count
workers ENV.fetch("WEB_CONCURRENCY", 2).to_i
port ENV.fetch("PORT", 3000)
```

## processos.rb

```ruby
leitores = Array.new(2) do
  leitor, escritor = IO.pipe
  fork do
    leitor.close
    Array.new(3) { Thread.new { escritor.puts(Process.pid) } }.each(&:join)
  end
  escritor.close
  leitor
end

registros = leitores.flat_map(&:readlines)
Process.waitall
puts "processos: #{registros.uniq.size}"
puts "threads: #{registros.size}"
```

```output
processos: 2
threads: 6
```

```notes
3 = "Um processo filho, como um worker."
5 = "Três threads dentro dele."
```

# Preload e copy-on-write

- Carregue uma vez e faça o fork.
- O que não sobrevive ao fork.

## ideia.md

```md
# Preload e copy-on-write
- Com `preload_app!`, o mestre carrega a aplicação e só então faz o fork. Versões recentes do Puma fazem isso por padrão com mais de um worker.
- O sistema operacional compartilha as páginas de memória entre pai e filho, e só copia uma página quando um deles escreve nela (**copy-on-write**). Código e dados carregados podem continuar compartilhados.
- O fork copia só a thread que o chamou. Uma thread iniciada durante a carga não existe nos workers.
- Um socket ou arquivo aberto antes do fork é compartilhado por todos os filhos, o que mistura leituras e escritas. Abra um por worker, em `before_worker_boot`.
- O Rails descarta, no filho, as conexões do Active Record herdadas; os outros clientes são com você.
- Veja a documentação do Puma, \"Deployment engineering for Puma\".
```

## puma_preload.rb

```ruby
# config/puma.rb
workers 3
preload_app!

before_fork do
  # fecha as conexões que o mestre abriu
  ActiveRecord::Base.connection_handler.clear_all_connections!
end

before_worker_boot do
  # cada worker abre a própria
  $eventos = ClienteDeEventos.connect(ENV.fetch("EVENTOS_URL"))
end
```

## heranca.rb

```ruby
require "tempfile"

tarifas = { "kg" => 3 }
arquivo = Tempfile.new("boot")
arquivo.write("abcdef")
arquivo.rewind

filho = fork do
  puts "filho vê a tarifa #{tarifas.fetch("kg")}"
  puts "filho lê #{arquivo.sysread(3)}"
end
Process.wait(filho)
puts "pai lê #{arquivo.sysread(3)}"
```

```output
filho vê a tarifa 3
filho lê abc
pai lê def
```

```notes
3 = "Carregado antes do fork."
10 = "Lê do descritor compartilhado."
13 = "A posição já tinha andado."
```

## incidente-tarifas.log

{{quiz:c2-incident-1}}

# O pool de conexões

- Um pool em cada processo.
- Uma conexão por thread ocupada.

## ideia.md

```md
# O pool de conexões
- O Active Record mantém um pool de conexões com o banco em cada processo. A thread pega uma emprestada e devolve.
- O tamanho é `max_connections` na configuração do banco (configurações antigas chamam de `pool`), 5 por padrão.
- Dimensione para toda thread do processo que consulta: o máximo de threads do Puma, mais as threads que você criar.
- A thread que encontra o pool vazio espera `checkout_timeout` segundos (5 por padrão) e então levanta `ActiveRecord::ConnectionTimeoutError`.
- O banco vê a soma: máquinas vezes workers vezes o tamanho do pool. Mantenha abaixo do limite do servidor.
- Veja os Rails Guides, \"Configuring Rails Applications\" (database pooling).
```

## pool.rb

```ruby
require "active_record"

def conectar(tamanho)
  ActiveRecord::Base.establish_connection(
    url: ENV.fetch("DATABASE_URL"), max_connections: tamanho, checkout_timeout: 0.2
  )
end

def segurar_conexao(ocupada, liberar)
  Thread.new do
    ActiveRecord::Base.with_connection do |banco|
      banco.select_value("SELECT 1")
      ocupada << true
      liberar.pop
    end
  end
end

def segunda_consulta
  Thread.new do
    ActiveRecord::Base.with_connection { |banco| banco.select_value("SELECT 2") }
  rescue ActiveRecord::ConnectionTimeoutError
    "tempo esgotado"
  end.value
end

def rodar(tamanho)
  conectar(tamanho)
  ocupada = Queue.new
  liberar = Queue.new
  primeira = segurar_conexao(ocupada, liberar)
  ocupada.pop
  puts "pool de #{tamanho}: #{segunda_consulta}"
  liberar << true
  primeira.join
end

rodar(1)
rodar(2)
```

```output
pool de 1: tempo esgotado
pool de 2: 2
```

```notes
13 = "A primeira thread segura a conexão."
21 = "Nada livre em 0,2 s."
39 = "Pequeno demais, depois suficiente."
```

## armadilha_pool.rb

{{quiz:c3-trap-1}}

## incidente-espera.log

{{quiz:c3-incident-1}}

# Reinícios sem perder requisições

- Termine e só então saia.
- Troque o worker que inchou.

## ideia.md

```md
# Reinícios sem perder requisições
- Ao receber `SIGTERM`, o Puma para de aceitar trabalho, deixa os workers terminarem as requisições e sai. `worker_shutdown_timeout` (30 s por padrão) limita a espera.
- `SIGKILL` não pode ser capturado: a requisição em andamento se perde. As plataformas têm um tempo limite de parada próprio e o enviam quando a sua parada ainda não acabou no fim dele.
- Um worker cuja memória só cresce pode ser trocado sozinho: uma checagem lê a memória daquele worker e, passado um limite, envia `SIGTERM` a ele; o mestre sobe outro.
- O limite de memória do contêiner ou do serviço soma o mestre e os workers e mata com `SIGKILL`, sem drenar: deixe-o como última barreira.
- Reiniciar esconde o vazamento; não o conserta.
- `worker_timeout` troca um worker que para de dar sinal.
- Compare: o servidor do Lambdaria é um processo com tasks do Tokio; `shutdown_signal` em `crates/server/src/main.rs` espera Ctrl-C ou SIGTERM, e `with_graceful_shutdown` drena.
- Veja a documentação do Puma, \"Signals\".
```

## drenar.rb

```ruby
def atender(pronto, resposta)
  parando = false
  trap("TERM") { parando = true }
  pronto.puts "atendendo"
  sleep 0.2
  resposta.puts "resposta enviada"
  resposta.puts "depois sai" if parando
end

def subir_worker
  pronto, pronto_in = IO.pipe
  respostas, resposta = IO.pipe
  pid = fork do
    respostas.close
    atender(pronto_in, resposta)
  end
  [pronto_in, resposta].each(&:close)
  pronto.gets
  [pid, respostas]
end

def parar_com(sinal)
  pid, respostas = subir_worker
  Process.kill(sinal, pid)
  Process.wait(pid)
  linhas = respostas.readlines(chomp: true)
  puts "#{sinal}: #{linhas.empty? ? "sem resposta" : linhas.join(", ")}"
end

parar_com("TERM")
parar_com("KILL")
```

```output
TERM: resposta enviada, depois sai
KILL: sem resposta
```

```notes
3 = "O handler só anota."
5 = "O trabalho continua."
31 = "O KILL não roda handler."
```

## puma_restart.rb

```ruby
# config/puma.rb
# quanto um worker parando pode levar
worker_shutdown_timeout 30
# um worker calado por mais tempo é trocado
worker_timeout 60
```

## incidente-deploy.log

{{quiz:c4-incident-1}}

# Extra: YJIT e capacidade

- Memória por worker.
- Threads, workers ou máquinas.

## ideia.md

```md
# Extra: YJIT e capacidade
- O YJIT faz o código Ruby rodar mais rápido e usa mais memória em cada worker. Meça os dois no seu serviço.
- Memória por worker vezes workers, mais o mestre e o resto da máquina, precisa caber na RAM.
- Mais threads custam pouca memória, mas dividem um GVL e, com pouca espera, aumentam a latência.
- Mais workers usam os núcleos e custam memória. Mais máquinas custam dinheiro e somam conexões no banco.
- O Rails reúne orientações de produção no guia \"Tuning Performance for Deployment\".
```

## producao.sh

```bash
# YJIT ligado, três workers de três threads
RUBY_YJIT_ENABLE=1 WEB_CONCURRENCY=3 RAILS_MAX_THREADS=3 bundle exec puma

# memória de cada processo, em KB
ps -A -o pid,rss,command | grep '[p]uma'
```

## incidente-memoria.log

{{quiz:c5-incident-1}}
