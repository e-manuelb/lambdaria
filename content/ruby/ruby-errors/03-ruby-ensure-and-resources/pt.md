+++
title = "`ensure` e recursos"
npc = "Mestra Dalva Poço"
hello = [
  "Quem abre a comporta também fecha.",
  "Mesmo quando tudo dá errado.",
]
after = "Comporta fechada: bloco para o recurso, `ensure` para desfazer e um registro que diz qual item falhou."

[techniques.ensure-for-cleanup]
name = "Desfaça no `ensure`"
desc = "O que precisa ser desfeito vai no `ensure`, que roda com sucesso e com erro."

[techniques.block-form-for-resources]
name = "Abra com bloco"
desc = "A forma com bloco fecha o recurso sozinha, em qualquer saída."

[techniques.log-context-then-reraise]
name = "Registre com contexto e relance"
desc = "Uma linha por falha, com os ids, e o erro segue para quem pode agir."
+++

# A forma com bloco

- O bloco fecha o arquivo por você.
- `yield` com `ensure` faz o seu.

## ideia.md

```md
# A forma com bloco
- `File.open(nome, modo) { |f| }` fecha o arquivo quando o bloco termina, mesmo com erro.
- Sem bloco, o `close` é seu, e um erro no meio pula essa linha. O arquivo fica aberto até o coletor passar.
- O seu método imita isso: abre, faz `yield` e fecha no `ensure`.
- No Rust do Lambdaria o fechamento vem do fim do escopo, com `Drop`. No Ruby, veja "File" e "IO".
```

## diario.rb

```ruby
arquivo = nil
File.open("diario.txt", "w") do |f|
  arquivo = f
  f.puts "maré alta"
end
p arquivo.closed?
p File.read("diario.txt")
```

```output
true
"maré alta\n"
```

```notes
4 = "O bloco termina aqui perto."
```

## comporta.rb

```ruby
def com_comporta(nome)
  puts "abre #{nome}"
  yield
ensure
  puts "fecha #{nome}"
end

begin
  com_comporta("norte") { raise IOError, "entupiu" }
rescue IOError => e
  puts "erro: #{e.message}"
end
```

```output
abre norte
fecha norte
erro: entupiu
```

```notes
5 = "Roda antes de o erro chegar fora."
```

## armadilha-conta.rb

{{quiz:c1-trap-1}}

## incidente-lote.log

{{quiz:c1-incident-1}}

# A ordem do `ensure`

- O de dentro roda primeiro.
- Não saia de dentro do `ensure`.

## ideia.md

```md
# A ordem do `ensure`
- Com vários `ensure` aninhados, o erro sobe e cada um roda na saída do seu bloco: de dentro para fora.
- Um `retry` não dispara o `ensure`: o `ensure` só roda quando o bloco sai de vez.
- Um `return` dentro do `ensure` troca a saída: o método devolve um valor e a exceção some.
- Por isso o `ensure` só desfaz e fecha. Nada de `return`, `break` ou `next` ali.
```

## poco.rb

```ruby
def medir
  raise "seco"
ensure
  return 0 # rubocop:disable Lint/EnsureReturn
end

p medir
```

```output
0
```

```notes
4 = "O erro foi descartado aqui."
```

# Quando o programa termina

- `exit` ainda roda o `ensure`.
- `exit!` não roda nada.

## ideia.md

```md
# Quando o programa termina
- `exit` lança `SystemExit`: os `ensure` rodam e depois os blocos de `at_exit`, do último registrado ao primeiro. `abort "texto"` faz o mesmo, com o texto em stderr e status 1.
- `exit!` encerra na hora, sem `ensure` nem `at_exit`.
- Ctrl-C vira `Interrupt`. O `TERM` de um `kill` se trata com `Signal.trap`.
- Dentro do `trap`, só anote o pedido. O laço principal para quando puder. Veja "Signal" e "Kernel".
```

## saida.rb

```ruby
at_exit { puts "adeus" }

begin
  puts "trabalhando"
  exit
ensure
  puts "guardando"
end
```

```output
trabalhando
guardando
adeus
```

```notes
5 = "Roda o `ensure` e, depois, o `at_exit`."
```

## sinal.rb

```ruby
parar = false
Signal.trap("TERM") { parar = true }

Process.kill("TERM", Process.pid)
sleep 0.1
puts "pedido de parada: #{parar}"
```

```output
pedido de parada: true
```

```notes
2 = "Só levanta a bandeira."
4 = "O programa manda o sinal a si mesmo."
```

## incidente-trava.log

{{quiz:c3-incident-1}}

# Registrar e relançar

- Uma linha por falha, com os ids.
- Depois do registro, relance.

## ideia.md

```md
# Registrar e relançar
- `log = Logger.new($stdout)` escreve registros, como em `log.error(texto)`. Um `formatter`, como `proc { |nivel, _, _, texto| "#{nivel} #{texto}\n" }`, decide o desenho de cada linha.
- No Ruby 4.0, `logger` é uma gem: declare-a no `Gemfile`. O exemplo abaixo usa `puts`, para rodar sem gem. Veja "Logger".
- A linha precisa dizer qual item falhou e por quê: id, classe e mensagem. Só "erro" não serve.
- Cada registro tem um nível: `info`, `warn` ou `error`. Com `log.level = Logger::WARN`, o que for menos grave é descartado.
- Depois de registrar, use `raise`: quem chama ainda decide o que fazer.
- Registre num só ponto do caminho, senão a mesma falha aparece várias vezes.
```

## registro.rb

```ruby
def registrar_erro(texto) = puts("ERROR #{texto}")

def enviar(id)
  raise IOError, "porto fechado"
rescue IOError => e
  registrar_erro("carga=#{id} #{e.class}: #{e.message}")
  raise
end

begin
  enviar(42)
rescue IOError
  puts "fica para depois"
end
```

```output
ERROR carga=42 IOError: porto fechado
fica para depois
```

```notes
1 = "No lugar de `log.error`."
7 = "O erro continua subindo."
```

## incidente-noite.log

{{quiz:c4-incident-1}}

# Extra: finalizadores

- Finalizador roda quando der.
- Não feche recursos com ele.

## ideia.md

```md
# Extra: finalizadores
- `ObjectSpace.define_finalizer(obj, bloco)` pede um aviso depois que o coletor levar o objeto. Não há hora marcada: às vezes só no fim do programa.
- Para um recurso isso é tarde demais: conexões e arquivos ficam presos sem hora para voltar. Use bloco ou `ensure`.
- `ObjectSpace::WeakMap` guarda pares sem impedir a coleta. A ilha de memória volta a esses dois.
```

## aviso.rb

```ruby
def despedida = proc { puts "finalizado" }

def marcar(objeto)
  ObjectSpace.define_finalizer(objeto, despedida)
end

balde = Object.new
marcar(balde)
mapa = ObjectSpace::WeakMap.new
mapa[:balde] = balde
p mapa.key?(:balde)
puts "fim do programa"
```

```output
true
fim do programa
finalizado
```

```notes
1 = "O `proc` não pode segurar o objeto."
```
