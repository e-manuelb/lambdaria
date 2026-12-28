+++
title = "YARV, YJIT e ZJIT"
npc = "Mestre Caio Fornalha"
hello = [
  "A fonte corre quente debaixo desta rocha. O seu código também, depois que a máquina esquenta.",
  "Antes de adivinhar o que o Ruby faz, peça que ele mostre.",
]
after = "Muito bem. Agora você olha as instruções, mantém os objetos num só formato e liga o fogo."

[techniques.ruby-read-bytecode-first]
name = "Ler o bytecode antes de supor"
desc = "`RubyVM::InstructionSequence` lista o que a VM vai executar de verdade."

[techniques.ruby-stable-object-shapes]
name = "Manter o formato dos objetos"
desc = "Atribuir as mesmas variáveis de instância, na mesma ordem, em todo objeto da classe."

[techniques.ruby-yjit-in-production]
name = "Ligar o YJIT em produção"
desc = "Ligar o JIT no processo que atende o tráfego, e conferir nele mesmo."
+++

# Do código ao bytecode

- O Prism analisa, o YARV executa.
- `disasm` mostra as instruções.

## ideia.md

```md
# Do código ao bytecode
- O **Prism** lê o código-fonte e monta uma árvore sintática. O compilador transforma a árvore em **bytecode**, e o **YARV**, a máquina virtual, o executa.
- `RubyVM::InstructionSequence.compile` recebe uma String com código e devolve um objeto que guarda o bytecode.
- `disasm` devolve a listagem em texto: posição, instrução e operandos. `[Li]` marca o começo de uma linha.
- O YARV trabalha com uma pilha: valores são empilhados, e uma instrução os consome.
- `+` e `*` têm instruções próprias, `opt_plus` e `opt_mult`.
- A listagem é um detalhe interno que pode mudar entre versões: use para investigar, não como contrato.
- Veja a documentação do Ruby, \"RubyVM::InstructionSequence\". Para comparar: o Rust compila antes de rodar (`cargo build --release`), então não há JIT nem aquecimento.
```

## hora.rb

```ruby
codigo = "segundos = 60 * 60"
puts RubyVM::InstructionSequence.compile(codigo).disasm
```

```output
== disasm: #<ISeq:<compiled>@<compiled>:1 (1,0)-(1,18)>
local table (size: 1, argc: 0 [opts: 0, rest: -1, post: 0, block: -1, kw: -1@-1, kwrest: -1])
[ 1] segundos@0
0000 putobject                              60                        (   1)[Li]
0002 putobject                              60
0004 opt_mult                               <calldata!mid:*, argc:1, ARGS_SIMPLE>[CcCr]
0006 dup
0007 setlocal_WC_0                          segundos@0
0009 leave
```

```notes
2 = "Uma hora em segundos continua sendo uma multiplicação aqui."
```

# Inline caches e formatos de objeto

- O ponto de uso lembra o que viu.
- Mesmos nomes, mesma ordem.

## ideia.md

```md
# Inline caches e formatos de objeto
- Um **inline cache** é uma pequena memória ao lado de uma instrução, como `<is:0>`, que guarda o resultado da última busca.
- Um **shape** descreve quais variáveis de instância um objeto tem e em que ordem foram definidas pela primeira vez. Objetos de uma mesma classe podem acabar com shapes diferentes.
- Quando o objeto tem o shape que o cache viu, a variável é lida direto da posição. Senão, a VM procura de novo.
- Por isso, defina-as em `initialize`, numa ordem fixa.
- Com `Warning[:performance] = true`, o Ruby avisa quando uma classe chega a 8 variações de shape.
- `RubyVM.stat(:next_shape_id)` cresce a cada shape novo: um contador para investigar.
```

## leitor.rb

```ruby
class Barco
  def initialize(nome) = @nome = nome
  def grito = @nome.upcase
end
puts RubyVM::InstructionSequence.of(Barco.instance_method(:grito)).disasm
```

```output
== disasm: #<ISeq:grito@leitor.rb:3 (3,2)-(3,26)>
0000 getinstancevariable                    :@nome, <is:0>            (   3)[Ca]
0003 opt_send_without_block                 <calldata!mid:upcase, argc:0, ARGS_SIMPLE>
0005 leave                                  [Re]
```

```notes
5 = "`<is:0>` é o inline cache dessa leitura."
```

## contagem_de_shapes.rb

```ruby
class Caixote
  def initialize(campos)
    campos.each { |campo| instance_variable_set(campo, 0) }
  end
end

def shapes_novos
  antes = RubyVM.stat(:next_shape_id)
  yield
  RubyVM.stat(:next_shape_id) - antes
end

campos = %i[@peso @dono @porto]
puts "mesma ordem: #{shapes_novos { 6.times { Caixote.new(campos) } }}"
ordens = campos.permutation.to_a
puts "ordem variada: #{shapes_novos { ordens.each { |ordem| Caixote.new(ordem) } }}"
```

```output
mesma ordem: 3
ordem variada: 12
```

```notes
14 = "Seis objetos, um só caminho de três shapes."
16 = "Cada ordem abre o próprio caminho."
```

## armadilha-pacote.rb

{{quiz:c2-trap-1}}

## incidente-linhas.log

{{quiz:c2-incident-1}}

# YJIT

- Código de máquina gerado em execução.
- Desligado até alguém ligar.

## ideia.md

```md
# YJIT
- O **YJIT** é um compilador JIT do próprio CRuby: o código que roda muito é traduzido para código de máquina enquanto o programa roda.
- Três jeitos de ligar: a opção `--yjit`, a variável `RUBY_YJIT_ENABLE=1`, ou `RubyVM::YJIT.enable` no código.
- Ele acelera o tempo gasto executando código Ruby. Não encurta a espera por rede ou banco, nem o trabalho feito dentro de um método escrito em C.
- Precisa de aquecimento e usa memória extra para o código gerado.
- `RubyVM::YJIT.enabled?` diz se ele está ligado.
- Veja a documentação do Ruby, \"RubyVM::YJIT\" e \"YJIT\".
```

## interruptor.rb

```ruby
p RubyVM::YJIT.enabled?
RubyVM::YJIT.enable
p RubyVM::YJIT.enabled?
```

```output
false
true
```

```notes
2 = "Liga o YJIT de dentro do programa."
```

## opcao.rb

```ruby
puts RUBY_DESCRIPTION.include?("+YJIT")
p RubyVM::YJIT.enabled?
```

```output
true
true
```

```notes
1 = "A descrição da versão leva a marca."
```

## incidente-release.log

{{quiz:c3-incident-1}}

# ZJIT

- Um segundo JIT, ainda experimental.
- Uma ideia a acompanhar, não um padrão.

## ideia.md

```md
# ZJIT
- O Ruby 4.0 traz o **ZJIT**, um JIT novo escrito em Rust. Ele compila métodos inteiros, um desenho mais clássico que o do YJIT.
- É experimental. No 4.0, o time do Ruby pede que se experimente, mas que se espere para usar em produção: é mais rápido que o interpretador, ainda não tanto quanto o YJIT.
- Só existe se o Ruby foi construído com um compilador Rust à mão. `ruby --zjit` liga.
- Um processo roda um JIT de cada vez.
- Antes de mudar qualquer coisa, meça com a sua própria carga: um microbenchmark diz pouco sobre uma aplicação.
- Veja a documentação do Ruby, \"ZJIT\", e as notícias do Ruby 4.0, \"JIT\".
```

## comandos.txt

```text
ruby --yjit app.rb    # o JIT para produção
ruby --zjit app.rb    # o experimental, para testar à parte
```

# Extra: o custo das chamadas dinâmicas

- `method_missing` é a última parada.
- Um método de verdade entra no cache.

## ideia.md

```md
# Extra: o custo das chamadas dinâmicas
- Para chamar um método, a VM procura na classe do objeto e nos ancestrais, e o ponto de chamada guarda o que achou.
- `method_missing` só roda depois que essa busca falha. Não há método com aquele nome para achar: faz-se uma segunda chamada, com o nome como argumento.
- Com `send`, o ponto de chamada no bytecode chama `send`; o nome de verdade chega como um valor.
- Um método criado com `define_method` ou escrito com `def` é um método de verdade: aparece em `method_defined?` e os caches trabalham com ele.
- A ilha 2 mostrou o que a metaprogramação dá. Isto é parte do preço.
```

## busca.rb

```ruby
class Fantasma
  def method_missing(nome, *args) = nome == :mare ? "alta" : super
  def respond_to_missing?(nome, privado = false) = nome == :mare || super
end

class Solido
  define_method(:mare) { "alta" }
end

[Fantasma, Solido].each do |tipo|
  puts "#{tipo}: #{tipo.new.mare}, #{tipo.method_defined?(:mare)}"
end
puts RubyVM::InstructionSequence.compile("boia.send(:mare)").disasm
```

```output
Fantasma: alta, false
Solido: alta, true
== disasm: #<ISeq:<compiled>@<compiled>:1 (1,0)-(1,16)>
0000 putself                                                          (   1)[Li]
0001 opt_send_without_block                 <calldata!mid:boia, argc:0, FCALL|VCALL|ARGS_SIMPLE>
0003 putobject                              :mare
0005 opt_send_without_block                 <calldata!mid:send, argc:1, ARGS_SIMPLE>
0007 leave
```

```notes
11 = "Os dois respondem, só um tem o método."
13 = "O nome vai como valor: `:mare`."
```

## incidente-preco.log

{{quiz:c5-incident-1}}
