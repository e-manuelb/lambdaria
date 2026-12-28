+++
title = "Specs com RSpec"
npc = "Mestra Dália Roteiro"
hello = [
  "Uma boa spec se lê como as ordens de bordo.",
  "Diga o que descreve, em qual caso, e o que espera.",
]
after = "Agora seus dublês só respondem ao que a tripulação de verdade sabe fazer."

[techniques.ruby-verifying-double]
name = "Dublê que confere"
desc = "O `instance_double` de uma classe carregada recusa simular um método que a classe não tem."

[techniques.ruby-injected-clock]
name = "Relógio injetado"
desc = "O código pergunta a hora a um relógio que recebeu, e a spec move esse relógio."

[techniques.ruby-let-over-instance-variables]
name = "let no lugar de variáveis de instância"
desc = "O auxiliar `let` cria o valor no uso, e um nome errado levanta erro em vez de ler `nil`."

[techniques.ruby-aggregate-failures]
name = "Juntar verificações relacionadas"
desc = "O `aggregate_failures` roda todas as verificações do bloco e relata as que falharam."
+++

# describe, context e it

- Agrupar exemplos por caso.
- Ler o relatório.

## ideia.md

```md
# describe, context e it
- O RSpec é uma gem à parte: acrescente `rspec` ao `Gemfile`.
- O `puts` continua valendo num arquivo de spec, útil para ver quando uma linha roda.
- `describe` nomeia o que é testado, `context` o caso, e `it` um comportamento.
- `expect(obtido).to eq(esperado)` compara com `==`. `not_to` nega.
- `--format documentation` imprime os nomes como um roteiro. Sem ele, cada exemplo que passa é um ponto e cada falha um `F`.
- Veja a documentação do RSpec, `rspec-core` e `rspec-expectations`.
```

## balsa_spec.rb

```ruby
def passagem(idade) = idade < 6 ? 0 : 12

RSpec.describe "passagem da balsa" do
  context "para uma criança pequena" do
    it "é de graça" do
      expect(passagem(4)).to eq(0)
    end
  end

  context "para um adulto" do
    it "custa doze" do
      expect(passagem(30)).to eq(12)
    end
  end
end
```

```output
passagem da balsa
  para uma criança pequena
    é de graça
  para um adulto
    custa doze

Finished in 0 seconds (files took 0 seconds to load)
2 examples, 0 failures
```

```notes
4 = "O caso."
6 = "O obtido à esquerda, o esperado dentro do `eq`."
```

## amarra_spec.rb

```ruby
def comprimento(fundura) = fundura * 2

RSpec.describe "amarração" do
  it "pede três vezes a fundura" do
    expect(comprimento(3)).to eq(9)
  end
end
```

```output
F

Failures:

  1) amarração pede três vezes a fundura
     Failure/Error: expect(comprimento(3)).to eq(9)

       expected: 9
            got: 6

       (compared using ==)
     # ./amarra_spec.rb:5:in 'block (2 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./amarra_spec.rb:4 # amarração pede três vezes a fundura
```

## incidente-suite.log

{{quiz:c1-incident-1}}

# let, before e matchers

- Quando cada peça roda.
- Matchers que dizem o que você quer.

## ideia.md

```md
# let, before e matchers
- `let(:nome) { ... }` define um auxiliar cujo bloco roda quando um exemplo o chama pela primeira vez. `let!` também o chama antes de cada exemplo.
- `before` roda o bloco antes de cada exemplo, na ordem em que os ganchos foram declarados.
- Prefira `let` a variáveis de instância: um `@nome` escrito errado é só `nil`, já um auxiliar escrito errado levanta erro.
- Matchers: `include`, `match` (expressão regular), `have_attributes`, `raise_error(Classe)` e `change { ... }.by(n)`.
```

## preguica_spec.rb

```ruby
RSpec.describe "quando as coisas nascem" do
  let(:carta) { puts "carta criada" }
  let!(:bussola) { puts "bússola criada" }
  before { puts "before rodou" }

  it "nunca chama carta" do
    puts "dentro do exemplo"
  end
end
```

```output
bússola criada
before rodou
dentro do exemplo
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "Preguiçoso: ninguém o chama aqui."
3 = "Criado antes do exemplo."
```

## porao_spec.rb

```ruby
Caixa = Data.define(:rotulo, :quilos)

RSpec.describe "o porão" do
  let(:porao) { [Caixa.new(rotulo: "cha-07", quilos: 30)] }

  it "olha dentro de coleções e textos" do
    expect(%w[rede corda]).to include("corda")
    expect(porao.first.rotulo).to match(/\Acha-\d+\z/)
  end

  it "confere vários atributos" do
    expect(porao.first).to have_attributes(rotulo: "cha-07", quilos: 30)
  end

  it "observa erros e mudanças" do
    expect { Integer("dez") }.to raise_error(ArgumentError)
    expect { porao.pop }.to(change { porao.size }.by(-1))
  end
end
```

```output
o porão
  olha dentro de coleções e textos
  confere vários atributos
  observa erros e mudanças

Finished in 0 seconds (files took 0 seconds to load)
3 examples, 0 failures
```

## incidente-carrinho.log

{{quiz:c2-incident-1}}

# Dublês que conferem

- `double` e `instance_double`.
- `allow` e `expect ... to receive`.

## ideia.md

```md
# Dublês que conferem
- Um dublê entra no lugar de um colaborador. `double("buzina")` aceita o que você simular nele.
- `instance_double(Buzina)` é um dublê que confere: simular um método que as instâncias de `Buzina` não têm reprova o exemplo, e um número errado de argumentos também.
- `allow(x).to receive(:m)` permite a chamada. `expect(x).to receive(:m)`, posto antes da ação, também reprova o exemplo se a chamada não vier.
- `and_return(valor)` escolhe a resposta.
- Veja a documentação do RSpec, `rspec-mocks`, "Verifying doubles".
```

## buzina_spec.rb

```ruby
class Buzina
  def soprar(vezes) = "fom " * vezes
end

class Partida
  def initialize(buzina) = @buzina = buzina

  def anunciar = @buzina.tocar(2)
end

RSpec.describe Partida do
  it "toca a buzina duas vezes" do
    buzina = double("buzina")
    expect(buzina).to receive(:tocar).with(2)
    Partida.new(buzina).anunciar
  end
end
```

```output
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "`tocar` passou a se chamar `soprar`."
13 = "O dublê comum não conhece `Buzina`."
```

## buzina_conferida_spec.rb

```ruby
class Buzina
  def soprar(vezes) = "fom " * vezes
end

class Partida
  def initialize(buzina) = @buzina = buzina

  def anunciar = @buzina.tocar(2)
end

RSpec.describe Partida do
  it "toca a buzina duas vezes" do
    buzina = instance_double(Buzina)
    expect(buzina).to receive(:tocar).with(2)
    Partida.new(buzina).anunciar
  end
end
```

```output
F

Failures:

  1) Partida toca a buzina duas vezes
     Failure/Error: expect(buzina).to receive(:tocar).with(2)
       the Buzina class does not implement the instance method: tocar
     # ./buzina_conferida_spec.rb:14:in 'block (2 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./buzina_conferida_spec.rb:12 # Partida toca a buzina duas vezes
```

```notes
13 = "Agora o dublê é conferido contra `Buzina`."
```

## armadilha_correio_spec.rb

{{quiz:c3-trap-1}}

# Tempo e specs instáveis

- Um relógio que você controla.
- Várias verificações e ordem aleatória.

## ideia.md

```md
# Tempo e specs instáveis
- Uma spec instável passa e falha com o mesmo código. Tempo real e estado que sobra são causas comuns.
- `sleep` e `Time.now` amarram o resultado à carga da máquina. Receba o relógio de fora e entregue à spec um falso.
- `aggregate_failures { ... }` segue depois de uma verificação que falhou e relata cada uma delas.
- Sem configuração que diga outra coisa, o RSpec roda os exemplos na ordem escrita. `--order random` embaralha e imprime uma seed, e `--seed N` a repete.
```

## farol_spec.rb

```ruby
class Lampiao
  def initialize(relogio: Time)
    @relogio = relogio
    @aceso_em = relogio.now
  end

  def apagado? = @relogio.now - @aceso_em >= 3600
end

RelogioFalso = Struct.new(:now)

RSpec.describe Lampiao do
  it "queima por uma hora" do
    relogio = RelogioFalso.new(0)
    lampiao = Lampiao.new(relogio: relogio)
    relogio.now = 3599
    expect(lampiao).not_to be_apagado
    relogio.now = 3600
    expect(lampiao).to be_apagado
  end
end
```

```output
.

Finished in 0 seconds (files took 0 seconds to load)
1 example, 0 failures
```

```notes
2 = "A produção usa `Time`."
16 = "Sem esperar: a spec marca a hora."
19 = "`be_apagado` chama `apagado?`."
```

## ficha_spec.rb

```ruby
RSpec.describe "ficha da embarcação" do
  it "está preenchida" do
    ficha = { nome: "Albatroz", mastros: 1, bandeira: "" }
    aggregate_failures do
      expect(ficha[:nome]).to eq("Albatroz")
      expect(ficha[:mastros]).to eq(2)
      expect(ficha[:bandeira]).not_to be_empty
    end
  end
end
```

```output
F

Failures:

  1) ficha da embarcação está preenchida
     Got 2 failures from failure aggregation block.
     # ./ficha_spec.rb:4:in 'block (2 levels) in <top (required)>'

     1.1) Failure/Error: expect(ficha[:mastros]).to eq(2)

            expected: 2
                 got: 1

            (compared using ==)
          # ./ficha_spec.rb:6:in 'block (3 levels) in <top (required)>'

     1.2) Failure/Error: expect(ficha[:bandeira]).not_to be_empty
            expected `"".empty?` to be falsey, got true
          # ./ficha_spec.rb:7:in 'block (3 levels) in <top (required)>'

Finished in 0 seconds (files took 0 seconds to load)
1 example, 1 failure

Failed examples:

rspec ./ficha_spec.rb:2 # ficha da embarcação está preenchida
```

## incidente-validade.log

{{quiz:c4-incident-1}}

# Extra: requisições e exemplos compartilhados

- `Rack::Test`.
- Um conjunto de exemplos para vários casos.

## ideia.md

```md
# Extra: requisições e exemplos compartilhados
- A `rack-test` chama um app Rack no mesmo processo, sem servidor. Inclua `Rack::Test::Methods` e defina `app`.
- `get "/caminho"` faz a requisição, e `last_response` guarda a resposta.
- `shared_examples "nome"` guarda exemplos, e `it_behaves_like "nome"` os roda onde está escrito, com os auxiliares definidos ali.
```

## portao_spec.rb

```ruby
require "rack/test"

PORTAO = lambda do |env|
  conhecido = env["PATH_INFO"] == "/mare"
  corpo = conhecido ? "alta" : "desconhecido"
  [conhecido ? 200 : 404, { "content-type" => "text/plain" }, [corpo]]
end

RSpec.shared_examples "uma resposta em texto" do
  it "diz que é texto puro" do
    expect(last_response.content_type).to eq("text/plain")
  end
end

RSpec.describe "portão" do
  include Rack::Test::Methods

  def app = PORTAO

  context "com um caminho conhecido" do
    before { get "/mare" }

    it_behaves_like "uma resposta em texto"

    it "responde 200" do
      expect(last_response.status).to eq(200)
    end
  end

  context "com outro caminho" do
    before { get "/vento" }

    it_behaves_like "uma resposta em texto"
  end
end
```

```output
portão
  com um caminho conhecido
    responde 200
    behaves like uma resposta em texto
      diz que é texto puro
  com outro caminho
    behaves like uma resposta em texto
      diz que é texto puro

Finished in 0 seconds (files took 0 seconds to load)
3 examples, 0 failures
```

```notes
18 = "O app testado."
23 = "Mesmos exemplos, outra requisição."
```

## incidente-portaria.log

{{quiz:c5-incident-1}}
