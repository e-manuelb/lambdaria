+++
title = "Erros próprios e retentativas"
npc = "Mestre Otávio Brasa"
hello = [
  "Ferro que falha volta ao fogo.",
  "Mas nem toda peça rachada tem conserto.",
]
after = "Boa forja: uma classe base, a causa guardada, poucas tentativas e prazo dado pela própria biblioteca."

[techniques.base-error-per-library]
name = "Uma classe base por biblioteca"
desc = "Todo erro da biblioteca descende de uma classe dela. Quem chama trata todos com um nome só."

[techniques.keep-cause-on-reraise]
name = "Guarde a causa"
desc = "Ao trocar um erro por outro, lance o novo com o original em `cause`."

[techniques.retry-with-limit-and-backoff]
name = "Tente de novo com limite e recuo"
desc = "Repita só falha passageira, poucas vezes, com espera que cresce."

[techniques.no-timeout-around-io]
name = "Sem `Timeout.timeout` em volta de E/S"
desc = "A interrupção corta a troca no meio. Use o prazo da própria biblioteca."
+++

# A árvore de uma biblioteca

- Cada biblioteca tem sua classe base.
- As filhas dizem o que falhou.

## ideia.md

```md
# A árvore de uma biblioteca
- Uma classe de erro própria é uma linha: `class Erro < StandardError; end`, dentro do módulo da biblioteca.
- As falhas específicas herdam dessa base. Quem chama escolhe: uma filha, ou a base para pegar todas.
- Sem classe própria, `raise "texto"` lança `RuntimeError`, e quem chama só tem uma classe larga demais.
- No Rust do Lambdaria, o papel parecido é de um `enum` de erro: veja `crates/content/src/error.rs`. No Ruby, veja a documentação de "Exception", "Kernel" (`catch`, `throw`) e "Timeout".
```

## cobranca.rb

```ruby
module Cobranca
  class Erro < StandardError; end
  class CartaoRecusado < Erro; end
  class SemRede < Erro; end

  def self.cobrar(valor)
    raise CartaoRecusado, "sem limite" if valor > 100

    "pago #{valor}"
  end
end

[50, 500].each do |valor|
  puts Cobranca.cobrar(valor)
rescue Cobranca::Erro => e
  puts "#{e.class}: #{e.message}"
end
```

```output
pago 50
Cobranca::CartaoRecusado: sem limite
```

```notes
16 = "A base pega qualquer filha."
```

## incidente-cliente.log

{{quiz:c1-incident-1}}

# A causa do erro

- O erro novo pode carregar o antigo.
- `cause` leva ao começo da falha.

## ideia.md

```md
# A causa do erro
- Um `raise` dentro de `rescue` guarda sozinho o erro em tratamento em `cause`.
- Fora do `rescue`, passe `cause: e` para não perder a origem.
- `detailed_message` junta a mensagem e a classe, como no relatório.
- Trocar de erro serve para falar a língua da biblioteca, sem apagar o que houve embaixo.
```

## causa.rb

```ruby
class ErroDeConfig < StandardError; end

def porta(dados)
  Integer(dados.fetch("porta"))
rescue KeyError, ArgumentError
  raise ErroDeConfig, "porta inválida"
end

begin
  porta({})
rescue ErroDeConfig => e
  puts e.detailed_message(highlight: false)
  puts e.cause.detailed_message(highlight: false)
end
```

```output
porta inválida (ErroDeConfig)
key not found: "porta" (KeyError)
```

```notes
6 = "O `KeyError` vai junto em `cause`."
```

# Tentar de novo

- Só a falha passageira merece outra chance.
- Limite e espera crescente.

## ideia.md

```md
# Tentar de novo
- Rede fora e servidor ocupado passam. Um dado inválido não passa: repetir dá o mesmo erro.
- Ponha um limite e conte fora do `begin`, senão a conta recomeça a cada `retry`.
- O recuo exponencial dobra a espera: 1, 2, 4. Assim o serviço respira.
- Depois do último fracasso, relance com `raise`.
```

## sino.rb

```ruby
class Ocupado < StandardError; end

def tocar(recusas)
  tentativa = 0
  begin
    tentativa += 1
    raise Ocupado if tentativa <= recusas

    puts "tocou na tentativa #{tentativa}"
  rescue Ocupado
    raise if tentativa == 3

    puts "espera #{2**(tentativa - 1)}s"
    retry
  end
end

tocar(2)
begin
  tocar(9)
rescue Ocupado => e
  puts "desisti: #{e.class}"
end
```

```output
espera 1s
espera 2s
tocou na tentativa 3
espera 1s
espera 2s
desisti: Ocupado
```

```notes
4 = "Fora do `begin`."
11 = "O limite."
13 = "Aqui só se calcula a espera."
```

## armadilha-farol.rb

{{quiz:c3-trap-1}}

## incidente-pagamento.log

{{quiz:c3-incident-1}}

# Erro ou resultado

- Falha esperada pode ser um valor.
- `catch` e `throw` saem de vários laços.

## ideia.md

```md
# Erro ou resultado
- Quando falhar faz parte do caminho normal, devolva um resultado: um `Data` com `ok`, valor e erro.
- Exceção serve para o que quem está aqui não resolve.
- `throw :nome, valor` salta para o `catch(:nome)` que o cerca, e o `catch` vale esse valor. Não é erro.
- Sem `throw`, o `catch` vale o fim do seu bloco.
```

## resultado.rb

```ruby
Resultado = Data.define(:ok, :valor, :erro)

def idade(texto)
  numero = Integer(texto, exception: false)
  return Resultado.new(ok: false, valor: nil, erro: "não é número") unless numero

  Resultado.new(ok: true, valor: numero, erro: nil)
end

p idade("40")
p idade("x")
```

```output
#<data Resultado ok=true, valor=40, erro=nil>
#<data Resultado ok=false, valor=nil, erro="não é número">
```

```notes
4 = "`nil` no lugar de lançar."
```

## mapa.rb

```ruby
grade = [%w[a b], %w[c X], %w[d e]]

achado = catch(:x) do
  grade.each_with_index do |linha, i|
    linha.each_with_index do |celula, j|
      throw :x, [i, j] if celula == "X"
    end
  end
  nil
end
p achado
```

```output
[1, 1]
```

```notes
6 = "Sai dos dois laços de uma vez."
```

# Extra: prazos que cortam no meio

- `Timeout.timeout` interrompe em qualquer ponto.
- A conexão pode ficar pela metade.

## ideia.md

```md
# Extra: prazos que cortam no meio
- `Timeout.timeout(s) { }` lança um erro dentro do bloco quando o prazo acaba, esteja ele onde estiver.
- Se o pedido já saiu e a resposta não foi lida, ela fica na fila. O próximo pedido lê a resposta errada.
- Prefira o prazo da biblioteca, como `open_timeout` e `read_timeout` do `Net::HTTP`: ela sabe descartar a conexão.
```

## linha.rb

```ruby
require "timeout"

class Linha
  def initialize = @fila = []

  def pedir(nome, demora)
    @fila << "resposta de #{nome}"
    sleep demora
    @fila.shift
  end
end

linha = Linha.new
begin
  Timeout.timeout(0.05) { linha.pedir("Ana", 0.5) }
rescue Timeout::Error
  puts "Ana desistiu"
end
puts linha.pedir("Bia", 0)
```

```output
Ana desistiu
resposta de Ana
```

```notes
9 = "A leitura nunca acontece para Ana."
19 = "Bia recebe o que era de outra."
```

## incidente-exportacao.log

{{quiz:c5-incident-1}}
