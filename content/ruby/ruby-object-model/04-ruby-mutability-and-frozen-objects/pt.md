+++
title = "Mutabilidade e objetos congelados"
npc = "Mestra Iara Gelo"
hello = [
  "Nesta prateleira algumas coisas derretem e outras são gelo.",
  "Antes de escrever numa delas, pergunte quem mais a está segurando.",
]
after = "Bem guardado. Copie o que não é seu, congele o que não pode mudar e meça o texto pelos caracteres."

[techniques.dup-before-changing-an-argument]
name = "Copiar antes de mudar um argumento"
desc = "Um método que precisa mudar o que recebeu monta um objeto novo, ou copia com `dup` antes."

[techniques.freeze-constants]
name = "Congele as constantes"
desc = "Uma constante guarda uma referência, não um valor fixo. Use `freeze` no objeto e no que ele guarda."

[techniques.count-characters-not-bytes]
name = "Conte caracteres, não bytes"
desc = "Texto que gente lê se mede com `length` e se corta com `[]`. Bytes são para disco e rede."
+++

# Nomes e objetos

- Uma variável é um nome para um objeto.
- `<<` muda o objeto.
- `+` monta um novo.

## ideia.md

```md
# Nomes e objetos
- Atribuir `b = a` não copia nada: dois nomes passam a apontar para um só objeto.
- Um método recebe esse mesmo objeto. O que ele muda, quem chamou enxerga.
- `<<`, `push` e métodos terminados em `!`, como `reverse!`, mudam o próprio objeto.
- `+`, `map` e `a += x` montam um objeto novo. `a += x` depois faz o nome `a` apontar para ele.
- Veja a documentação do Ruby, "Assignment".
```

## nomes.rb

```ruby
equipe = ["Ada"]
mesma = equipe
outra = equipe + ["Bo"]
mesma << "Cy"

p equipe
p outra
p mesma.equal?(equipe)
p outra.equal?(equipe)
```

```output
["Ada", "Cy"]
["Ada", "Bo"]
true
false
```

```notes
3 = "Um array novo."
4 = "Muda o compartilhado."
```

## armadilha-reuniao.rb

{{quiz:c1-trap-1}}

# Cópias: dup e clone

- `dup` copia o objeto de fora.
- O que está dentro continua compartilhado.
- `clone` mantém mais do original.

## ideia.md

```md
# Cópias: dup e clone
- `dup` faz uma cópia rasa: um array ou hash novo que guarda os mesmos objetos de dentro.
- Mudar a cópia de fora é seguro. Mudar um objeto de dentro por ela muda o original também.
- Uma cópia funda duplica cada nível que você pretende mudar, por exemplo com `map` ou `transform_values`.
- `clone` também mantém o estado congelado e os métodos singleton do objeto. `dup` descarta os dois.
- Veja a documentação do Ruby, "Object".
```

## prateleiras.rb

```ruby
prateleiras = { norte: ["sal"], sul: ["piche"] }
rasa = prateleiras.dup
funda = prateleiras.transform_values(&:dup)

rasa[:norte] << "óleo"
funda[:sul] << "cera"

p prateleiras
p funda
```

```output
{norte: ["sal", "óleo"], sul: ["piche"]}
{norte: ["sal"], sul: ["piche", "cera"]}
```

```notes
5 = "Atinge o original."
6 = "Fica na cópia."
```

## incidente-fatura.log

{{quiz:c2-incident-1}}

# freeze e literais

- `freeze` proíbe mudanças.
- Ele alcança um nível só.
- Literais de texto vão passar a ser congelados.

## ideia.md

```md
# freeze e literais
- Depois de `freeze`, mudar o objeto gera `FrozenError`. `frozen?` pergunta por isso.
- `freeze` é raso: um array congelado pode guardar textos que ainda mudam.
- Uma constante só fixa o nome. Congele o objeto para o qual ela aponta, e os itens de dentro.
- No Ruby 4.0 um literal como `"abc"` ainda pode ser mudado, mas avisa quando os avisos de obsolescência estão ligados. Com `# frozen_string_literal: true` ele é congelado.
- `+"abc"` dá um texto que você pode mudar.
- Veja a documentação do Ruby, "Object".
```

## portos.rb

```ruby
PORTOS = %w[Faro Lagos].map(&:freeze).freeze

p PORTOS.frozen?
p PORTOS.first.frozen?

begin
  PORTOS << "Olhao"
rescue FrozenError => e
  puts e.class
end
```

```output
true
true
FrozenError
```

```notes
1 = "Primeiro os itens, depois a lista."
```

## gelado.rb

```ruby
palavra = "mare"
p palavra.frozen?
palavra << "s"
p palavra
```

```output
false
"mares"
gelado.rb:3: warning: literal string will be frozen in the future (run with --debug-frozen-string-literal for more information)
```

```notes
3 = "Com `-W:deprecated`, funciona e avisa."
```

## incidente-opcoes.log

{{quiz:c3-incident-1}}

# Caracteres e bytes

- Todo texto tem uma codificação.
- `length` conta caracteres.
- `bytesize` conta bytes.

## ideia.md

```md
# Caracteres e bytes
- Um texto é uma sequência de bytes mais uma codificação que diz como lê-los. UTF-8 é a usual.
- Em UTF-8 uma letra com acento ocupa mais de um byte. `length` e `[]` trabalham com caracteres; `bytesize` e `byteslice`, com bytes.
- `encode` converte os bytes para outra codificação. `force_encoding` mantém os bytes e troca só o rótulo.
- `valid_encoding?` é `false` quando os bytes não fazem sentido sob o rótulo, e `scrub` troca os ruins.
- Veja a documentação do Ruby, "Encoding".
```

## letras.rb

```ruby
palavra = "maré"
p palavra.length
p palavra.bytesize
p palavra[3]

latina = palavra.encode("ISO-8859-1")
p latina.bytesize
p latina.encoding
```

```output
4
5
"é"
4
#<Encoding:ISO-8859-1>
```

```notes
3 = "`é` ocupa dois bytes."
6 = "Os bytes são convertidos."
```

## incidente-crachas.log

{{quiz:c4-incident-1}}

# Extra: valores que nunca mudam

- Números, símbolos e `nil` são imutáveis.
- `Ractor.make_shareable` congela até o fundo.

## ideia.md

```md
# Extra: valores que nunca mudam
- Inteiros, símbolos, `true`, `false` e `nil` não podem ser mudados, então compartilhá-los não faz mal.
- `x += 1` não altera o número: faz `x` apontar para outro.
- Um símbolo é um só objeto, por mais vezes que você o escreva, e por isso serve para chaves e nomes.
- `Ractor.make_shareable(valor)` congela o valor e tudo o que ele guarda, em qualquer profundidade.
- Veja a documentação do Ruby, "Ractor".
```

## fundo.rb

```ruby
p :porto.equal?(:porto)
p 42.frozen?

carta = { trechos: [["Faro", 12]] }
Ractor.make_shareable(carta)
p carta[:trechos].frozen?
p carta[:trechos].first.first.frozen?
```

```output
true
true
true
true
```

```notes
5 = "Congela todos os níveis."
```
