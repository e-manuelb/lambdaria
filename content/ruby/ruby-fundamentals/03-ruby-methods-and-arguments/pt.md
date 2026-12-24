+++
title = "Métodos e argumentos"
npc = "Mestra Nara Cordame"
hello = [
  "Puxe um rolo de corda. Um método é um nó que se dá uma vez e se usa muitas.",
  "Vamos ver o que ele devolve, como recebe valores e como diz não logo de cara.",
]
after = "Nó bem dado. Dê nome às opções, exija o que não se adivinha e despache primeiro os casos fora do comum."

[techniques.keyword-arguments-for-options]
name = "Argumentos por palavra-chave para opções"
desc = "Uma opção passada pelo nome, como `copias: 2`, se explica sozinha na chamada, pode vir em qualquer ordem e pode ter padrão."

[techniques.required-keywords-over-positional-flags]
name = "Palavra-chave obrigatória em vez de flag posicional"
desc = "`f(true, false)` não diz nada. Uma palavra-chave sem padrão, como `urgente:`, obriga quem chama a escrever o que cada valor significa."

[techniques.guard-clauses-for-the-happy-path]
name = "Guardas mantêm o caminho principal à esquerda"
desc = "Trate antes os casos fora do comum, cada um com um `return ... if ...`. Sobra o caminho principal, sem aninhamento."
+++

# Definindo um método

- `def` dá nome a um trecho de código.
- A última expressão é o resultado.
- `return` sai antes.

## ideia.md

```md
# Definindo um método
- `def nome(parametros)` ... `end` define um método. Parâmetro é o nome que o valor recebe lá dentro; o valor passado na chamada é o argumento.
- O método devolve o valor da última expressão avaliada. Ali não precisa de `return`.
- `return valor` sai na hora, de qualquer linha.
- Os parênteses são opcionais: `puts "oi"` é `puts("oi")`. Mantenha-os quando passar argumentos e usar o resultado, ou quando a chamada puder ser lida de dois jeitos.
- Um método que só imprime devolve o que o `puts` devolve: `nil`.
- Veja a documentação do Ruby, "Methods" e "Calling Methods".
```

## metodos.rb

```ruby
def total(preco, quantidade)
  preco * quantidade
end

def anunciar(barco)
  puts "chegando: #{barco}"
end

p total(8, 3)
retorno = anunciar("Gaivota")
p retorno
```

```output
24
chegando: Gaivota
nil
```

```notes
2 = "Última expressão: é o resultado."
10 = "`anunciar` imprime e devolve `nil`."
```

## saida_antecipada.rb

```ruby
def pedagio(peso)
  return 0 if peso <= 10

  excesso = peso - 10
  excesso * 2
end

p pedagio(7)
p pedagio 25
```

```output
0
30
```

```notes
2 = "Sai aqui para carga leve."
9 = "Sem parênteses a chamada é a mesma."
```

# Recebendo argumentos

- Posicionais vão pela ordem.
- Palavras-chave vão pelo nome.
- Chamada errada levanta `ArgumentError`.

## ideia.md

```md
# Recebendo argumentos
- Posicional: casa pela posição. `tamanho = 1` dá um padrão, usado quando o argumento fica de fora.
- Palavra-chave: `copias: 1` tem padrão; `cor:` sem nada depois é obrigatória. Na chamada se escreve o nome: `cor: "vermelha"`.
- Palavras-chave vêm em qualquer ordem.
- Um hash entre chaves, passado direto, é um argumento posicional, não são palavras-chave. `**hash` espalha os pares como palavras-chave.
- Um `ArgumentError` diz o que não encaixou: número errado de argumentos, palavra-chave faltando ou desconhecida.
- O Ruby 4.0 também mostra a linha de quem chamou e a linha do método.
- Veja a documentação do Ruby, "Methods".
```

## argumentos.rb

```ruby
def etiqueta(texto, tamanho = 1, cor:, copias: 1)
  "#{texto} tamanho #{tamanho}, #{cor}, x#{copias}"
end

puts etiqueta("sal", cor: "vermelha")
puts etiqueta("sal", 3, copias: 2, cor: "azul")
extras = { cor: "verde", copias: 4 }
puts etiqueta("sal", **extras)
```

```output
sal tamanho 1, vermelha, x1
sal tamanho 3, azul, x2
sal tamanho 1, verde, x4
```

```notes
1 = "Um posicional obrigatório, um com padrão, duas palavras-chave."
6 = "Palavras-chave em outra ordem: sem problema."
8 = "`**` transforma o hash em palavras-chave."
```

## chave_errada.rb

```ruby
def atracar(barco:, berco: 1)
  "#{barco} no berco #{berco}"
end

puts atracar(barco: "Gaivota")
puts atracar(barco: "Gaivota", berc: 4)
```

```output
Gaivota no berco 1
chave_errada.rb:1:in 'Object#atracar': unknown keyword: :berc (ArgumentError)

    caller: chave_errada.rb:6
    | puts atracar(barco: "Gaivota", berc: 4)
           ^^^^^^^
    callee: chave_errada.rb:1
    | def atracar(barco:, berco: 1)
          ^^^^^^^
	from chave_errada.rb:6:in '<main>'
```

```notes
6 = "`berc` não existe: a chamada falha."
```

## incidente-exportacao.log

{{quiz:c2-incident-1}}

# Quantos vierem

- `*` junta argumentos posicionais.
- `**` junta palavras-chave.
- `...` repassa tudo.

## ideia.md

```md
# Quantos vierem
- `*nomes` nos parâmetros junta os argumentos posicionais restantes num array.
- `**opcoes` junta as palavras-chave restantes num hash.
- Na chamada, `*lista` faz o contrário: espalha um array em argumentos separados.
- `*nil` não acrescenta argumento. Desde o Ruby 4.0, ele também não chama `nil.to_a` para isso.
- `def envelope(...)` com `alvo(...)` repassa todos os argumentos, de qualquer tipo, sem mudar.
- Um método devolve um valor só, mas ele pode ser um array, e `a, b = ...` o desmonta.
- Veja a documentação do Ruby, "Calling Methods" e "Methods".
```

## muitos.rb

```ruby
def carregar(primeiro, *outros, **opcoes)
  p primeiro
  p outros
  p opcoes
end

carga = ["corda"]
carregar("corda", "vela", "remo", seco: true)
carregar(*carga)
carregar("ancora", *nil)
```

```output
"corda"
["vela", "remo"]
{seco: true}
"corda"
[]
{}
"ancora"
[]
{}
```

```notes
1 = "Um obrigatório, o resto é juntado."
9 = "O array é espalhado: `primeiro` recebe `\"corda\"`."
10 = "O `nil` não acrescenta nada."
```

## repassar.rb

```ruby
def pesar(*pesos, unidade: "kg")
  [pesos.sum, unidade]
end

def registrado(...)
  puts "pesando"
  pesar(...)
end

soma, unidade = registrado(4, 6, unidade: "t")
puts "#{soma} #{unidade}"
```

```output
pesando
10 t
```

```notes
7 = "Tudo o que chegou segue para `pesar`."
10 = "Os dois itens do array ganham dois nomes."
```

## incidente-conexao.log

{{quiz:c3-incident-1}}

# Nomes e guardas

- `?` marca uma pergunta.
- `!` marca o par mais arriscado.
- Guardas despacham antes os casos fora do comum.

## ideia.md

```md
# Nomes e guardas
- Um nome terminado em `?` faz uma pergunta de sim ou não, como `empty?`.
- Um nome terminado em `!` costuma ter um par sem ele; o do `!` é o que pede atenção. Em muitos métodos do núcleo ele altera o próprio objeto: `upcase` devolve um texto novo, `upcase!` muda o original.
- O `!` é convenção, o Ruby não impõe nada. `<<` e `push` mudam o objeto sem `!`.
- Vários métodos com `!` devolvem `nil` quando não havia o que mudar; não encadeie neles.
- Um nome terminado em `=` é um setter: `barco.nome = "Gaivota"` chama o método `nome=`. Classes vêm na segunda ilha.
- Uma guarda é um `return` com condição no topo: resolve um caso especial e deixa o resto do método reto.
- Veja a documentação do Ruby, "Methods".
```

## convencoes.rb

```ruby
nome = "gaivota"
p nome.upcase
p nome
p nome.upcase!
p nome
p nome.upcase!
p nome.empty?
```

```output
"GAIVOTA"
"gaivota"
"GAIVOTA"
"GAIVOTA"
nil
false
```

```notes
2 = "Um texto novo; `nome` segue igual."
4 = "Muda o próprio `nome`."
6 = "Nada mais a mudar: `nil`."
```

## guardas.rb

```ruby
def embarcar(passageiro, vagas)
  return "sem nome" if passageiro.empty?
  return "barco cheio" if vagas.zero?

  "#{passageiro} embarca"
end

puts embarcar("", 3)
puts embarcar("Ada", 0)
puts embarcar("Ada", 3)
```

```output
sem nome
barco cheio
Ada embarca
```

```notes
2 = "Primeiro caso fora do comum, fora."
5 = "O caminho principal, sem recuo de condição."
```

## armadilha-cracha.rb

{{quiz:c4-trap-1}}

## incidente-bilheteria.log

{{quiz:c4-incident-1}}

# Extra: métodos como valores

- `method` pega um método como objeto.
- Um método cabe numa linha.

## ideia.md

```md
# Métodos como valores
- `method(:nome)` devolve um objeto `Method`. `call` o executa, e `arity` diz quantos argumentos ele recebe.
- `&` antes dele o entrega a um iterador como `map`, que o roda para cada item de uma lista.
- Um método sem fim cabe numa linha, sem `end`: `def nome(x) = expressao`.
- `define_method` cria métodos com o programa rodando; a segunda ilha usa.
- Veja a documentação do Ruby, "Method".
```

## curtos.rb

```ruby
def dobro(numero) = numero * 2

operacao = method(:dobro)
p operacao.call(21)
p operacao.arity
p [1, 2, 3].map(&operacao)
```

```output
42
1
[2, 4, 6]
```

```notes
1 = "Método sem fim: a expressão é o corpo."
6 = "Cada item passa por `dobro`."
```
