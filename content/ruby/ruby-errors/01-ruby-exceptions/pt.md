+++
title = "Lançar e tratar"
npc = "Mestra Nair Caldeira"
hello = [
  "A água daqui ferve sem avisar.",
  "Aprenda a segurar só o que sabe tratar.",
]
after = "Bem segurado. Pegue a classe mais justa, deixe o resto subir e trate onde der para fazer algo."

[techniques.rescue-narrowest-class]
name = "Trate a classe mais justa"
desc = "Cite no `rescue` só o erro que você espera. Um erro de outra classe continua subindo."

[techniques.never-rescue-exception]
name = "Nunca trate `Exception`"
desc = "`Exception` inclui a saída do programa e o Ctrl-C. Pare em `StandardError` ou abaixo."

[techniques.rescue-where-you-can-act]
name = "Trate onde dá para agir"
desc = "Um `rescue` só vale onde o código sabe o que fazer. Nos outros pontos, deixe o erro subir."
+++

# `raise` e `rescue`

- `raise` interrompe com um erro.
- `rescue` trata uma classe.
- `else` e `ensure` têm hora certa.

## ideia.md

```md
# `raise` e `rescue`
- `raise ArgumentError, "texto"` cria um erro e abandona o que estava rodando.
- `rescue ArgumentError => e` trata esse erro e o guarda em `e`. `e.class` e `e.message` contam o que houve.
- `else` roda só quando nada foi lançado. `ensure` roda sempre, por último.
- O bloco `begin ... end` tem um valor: o do corpo, do `rescue` ou do `else`. O do `ensure` é ignorado.
- Veja a documentação do Ruby, "Exceptions", "Exception", "StandardError" e "Control Expressions". No Rust do Lambdaria a mesma ideia é um valor: `crates/server/src/config.rs`.
```

## barril.rb

```ruby
def encher(litros)
  raise ArgumentError, "barril vazio" if litros.zero?

  "servidos #{litros}"
end

def servir(litros)
  begin
    puts encher(litros)
  rescue ArgumentError => e
    puts "#{e.class}: #{e.message}"
  else
    puts "sem erro"
  ensure
    puts "torneira fechada"
  end
  puts "---"
end

servir(3)
servir(0)
```

```output
servidos 3
sem erro
torneira fechada
---
ArgumentError: barril vazio
torneira fechada
---
```

```notes
12 = "Só quando nada deu errado."
14 = "Nos dois casos."
```

# A família dos erros

- Os erros formam uma árvore.
- `rescue` sem classe para em `StandardError`.
- `Exception` é largo demais.

## ideia.md

```md
# A família dos erros
- A raiz é `Exception`. Os erros comuns descendem de `StandardError`, filha dela.
- Um `rescue` trata a classe citada e todas as filhas. Sem classe, trata `StandardError`.
- `Interrupt` (o Ctrl-C) e `SystemExit` (o `exit`) ficam fora de `StandardError`.
- `rescue Exception` pega esses dois também, e o programa deixa de parar quando pedem. Não use.
- Prefira a classe mais justa: a que descreve a falha que você sabe tratar.
```

## familia.rb

```ruby
p KeyError.ancestors.grep(Class).take(4)
p Interrupt.ancestors.take(3)
p SystemExit < StandardError
p ZeroDivisionError < StandardError
```

```output
[KeyError, IndexError, StandardError, Exception]
[Interrupt, SignalException, Exception]
nil
true
```

```notes
3 = "`nil`: nenhuma descende da outra."
```

## sem_classe.rb

```ruby
def ler_fundo(texto)
  Integer(texto)
rescue # rubocop:disable Style/RescueStandardError
  "ilegivel"
end

p ler_fundo("12")
p ler_fundo("12 m")
```

```output
12
"ilegivel"
```

```notes
3 = "O mesmo que `rescue StandardError`."
```

## armadilha-fila.rb

{{quiz:c2-trap-1}}

## incidente-operario.log

{{quiz:c2-incident-1}}

# `rescue` no método e `retry`

- Um método pode tratar sem `begin`.
- A primeira cláusula que serve vence.
- `retry` recomeça o bloco.

## ideia.md

```md
# `rescue` no método e `retry`
- Dentro de `def`, `rescue` pode vir direto, sem `begin`.
- `rescue A, B => e` trata duas classes. As cláusulas são lidas de cima para baixo e só a primeira que serve roda.
- `retry`, dentro do `rescue`, roda o bloco `begin` outra vez desde o começo. Conte as tentativas fora dele.
- `valor = conta rescue 0` é a forma de uma linha: trata qualquer `StandardError` e dá o valor à direita.
```

## mare.rb

```ruby
def ler_regua(leituras)
  tentativas = 0
  begin
    tentativas += 1
    Float(leituras.shift)
  rescue ArgumentError, TypeError => e
    puts "tentativa #{tentativas}: #{e.class}"
    retry if tentativas < 3
    nil
  end
end

p ler_regua(["--", nil, "2.5"])
p ler_regua(["?", "?", "?"])
```

```output
tentativa 1: ArgumentError
tentativa 2: TypeError
2.5
tentativa 1: ArgumentError
tentativa 2: ArgumentError
tentativa 3: ArgumentError
nil
```

```notes
2 = "Fora do bloco que recomeça."
8 = "Com limite."
```

## incidente-cupom.log

{{quiz:c3-incident-1}}

# Lendo um `NoMethodError` de `nil`

- A mensagem diz o método pedido.
- O `nil` nasceu antes da linha do erro.

## ideia.md

```md
# Lendo um `NoMethodError` de `nil`
- `undefined method 'x' for nil` quer dizer: pediram `x` a um valor que era `nil`.
- O relatório mostra arquivo e linha, e um sublinhado marca a chamada que falhou.
- O problema quase sempre é anterior: uma busca sem resultado, como `find` ou `hash[chave]`, devolveu `nil`.
- Siga o nome de volta até quem o criou. `fetch` falha já na busca.
```

## carta.rb

```ruby
portos = [{ nome: "Faro", fundo: 7 }]
escolhido = portos.find { it[:nome] == "Lagos" }
puts escolhido.fetch(:fundo)
```

```output
carta.rb:3:in '<main>': undefined method 'fetch' for nil (NoMethodError)

puts escolhido.fetch(:fundo)
              ^^^^^^
```

```notes
2 = "Aqui nasce o `nil`."
3 = "Aqui ele aparece."
```

## incidente-saudacao.log

{{quiz:c4-incident-1}}

# Extra: o mesmo erro de novo

- `raise` sozinho relança.
- O erro carrega o caminho.

## ideia.md

```md
# Extra: o mesmo erro de novo
- `raise` sem argumentos, dentro de `rescue`, relança o mesmo erro, com o mesmo caminho.
- `full_message` dá o texto do relatório; `backtrace_locations` lista os pontos por onde o erro passou.
- Trate onde dá para agir: tentar de novo, responder ao usuário, desfazer algo. Só olhar e engolir esconde a falha.
```

## boia.rb

```ruby
def atracar(navio)
  raise ArgumentError, "sem nome" if navio.empty?
end

def entrar(navio)
  atracar(navio)
rescue ArgumentError => e
  p e.backtrace_locations.map(&:lineno)
  raise
end

begin
  entrar("")
rescue ArgumentError => e
  puts e.full_message(highlight: false).lines.first
end
```

```output
[2, 6, 13]
boia.rb:2:in 'Object#atracar': sem nome (ArgumentError)
```

```notes
9 = "Segue para quem chamou."
```
