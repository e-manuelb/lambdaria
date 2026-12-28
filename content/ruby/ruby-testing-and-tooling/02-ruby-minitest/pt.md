+++
title = "Testes de unidade com Minitest"
npc = "Mestre Firmino Balança"
hello = [
  "Carga que não passa na balança não embarca.",
  "Pese cada método antes de zarpar, e em qualquer ordem.",
]
after = "Bom peso. Agora, quando um teste cair, você saberá fazê-lo cair de novo."

[techniques.ruby-random-test-order]
name = "Testes em ordem aleatória"
desc = "O Minitest embaralha os testes a cada execução, e a dependência entre eles aparece."

[techniques.ruby-rerun-with-seed]
name = "Repetir a falha com a seed"
desc = "A linha `--seed` do relatório, passada de volta em `SEED=`, repete a mesma ordem."

[techniques.ruby-plain-object-fake]
name = "Falso feito de objeto comum"
desc = "Uma classe pequena, que responde aos métodos usados, entra no lugar do colaborador real."
+++

# O primeiro teste

- Classe, método `test_` e afirmação.
- Ler uma falha.

## ideia.md

```md
# O primeiro teste
- O Minitest vem com o Ruby como gem embutida. `require \"minitest/autorun\"` roda os testes quando o arquivo termina.
- Os testes moram numa classe que herda de `Minitest::Test`. Só os métodos cujo nome começa com `test_` são testes.
- `assert_equal esperado, obtido` compara com `==`. A ordem importa na mensagem de falha.
- No relatório, `.` é um teste que passou, `F` uma falha e `E` uma exceção inesperada.
- Veja a documentação do Minitest, `Minitest::Test` e `Minitest::Assertions`. Para comparar: as funções `#[test]` em `crates/shared/src/account.rs`.
```

## pedagio_test.rb

```ruby
require "minitest/autorun"

def pedagio(toneladas) = toneladas > 10 ? 50 : 20

class PedagioTest < Minitest::Test
  def test_barco_leve
    assert_equal 20, pedagio(4)
  end

  def test_barco_pesado
    assert_equal 50, pedagio(30)
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
7 = "Primeiro o esperado, depois o obtido."
```

## desconto_test.rb

```ruby
require "minitest/autorun"

def com_desconto(preco) = preco - 10

class DescontoTest < Minitest::Test
  def test_dez_por_cento
    assert_equal 180, com_desconto(200), "10% de 200"
  end
end
```

```output
Run options: --seed 0

# Running:

F

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

  1) Failure:
DescontoTest#test_dez_por_cento [desconto_test.rb:7]:
10% de 200.
Expected: 180
  Actual: 190

1 runs, 1 assertions, 1 failures, 0 errors, 0 skips
```

```notes
7 = "O último argumento é a mensagem, mostrada na falha."
```

# Preparar e afirmar

- `setup` e `teardown`.
- Erros, floats e negações.

## ideia.md

```md
# Preparar e afirmar
- `setup` roda antes de cada teste, e `teardown` depois de cada um. Cada teste usa um objeto novo da classe, então as variáveis `@` não passam de um para outro.
- `assert_raises(Classe) { ... }` passa se o bloco levantar essa classe ou uma subclasse, e devolve a exceção para você examinar.
- Contas com Float muitas vezes não são exatas: compare com `assert_in_delta esperado, obtido, folga`.
- Muitas afirmações têm a negação: `refute`, `refute_equal`, `refute_nil`, `refute_empty`.
```

## diario_test.rb

```ruby
require "minitest/autorun"
require "tmpdir"

class DiarioTest < Minitest::Test
  def setup
    @pasta = Dir.mktmpdir
    @caminho = File.join(@pasta, "diario.txt")
    File.write(@caminho, "atracou\n")
  end

  def teardown = FileUtils.remove_entry(@pasta)

  def test_uma_linha
    assert_equal 1, File.readlines(@caminho).size
    refute_empty File.read(@caminho)
  end

  def test_arquivo_que_nao_existe
    assert_raises(Errno::ENOENT) { File.read("#{@caminho}.velho") }
  end

  def test_media
    assert_in_delta 1.1, (1.0 + 1.1 + 1.2) / 3, 0.001
    refute_nil @caminho
  end
end
```

```output
Run options: --seed 0

# Running:

...

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

3 runs, 6 assertions, 0 failures, 0 errors, 0 skips
```

```notes
11 = "Roda mesmo quando o teste falha."
19 = "O bloco tem de levantar este erro."
```

## incidente-media.log

{{quiz:c2-incident-1}}

# Ordem e seed

- A ordem é sorteada.
- A seed repete o sorteio.

## ideia.md

```md
# Ordem e seed
- O Minitest sorteia a ordem dos testes a cada execução. A primeira linha do relatório, `Run options: --seed N`, guarda o sorteio.
- `SEED=N ruby arquivo_test.rb` repete a mesma ordem, enquanto os testes forem os mesmos.
- O que fica fora do objeto do teste, como constantes, variáveis globais, arquivos e `ENV` (a `DATABASE_URL`, por exemplo), sobrevive de um teste para o outro.
- O conserto é cada teste criar o que usa e desfazer o que mudou fora dele.
```

## radio_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :canal

  def initialize = @canal = 16
end

RADIO = Radio.new

class RadioTest < Minitest::Test
  def test_sintoniza
    RADIO.canal = 72
    assert_equal 72, RADIO.canal
  end

  def test_canal_padrao
    assert_equal 16, RADIO.canal
  end
end
```

```output
Run options: --seed 1

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
9 = "Um só rádio para todos os testes."
```

## radio_de_novo_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :canal

  def initialize = @canal = 16
end

RADIO = Radio.new

class RadioTest < Minitest::Test
  def test_sintoniza
    RADIO.canal = 72
    assert_equal 72, RADIO.canal
  end

  def test_canal_padrao
    assert_equal 16, RADIO.canal
  end
end
```

```output
Run options: --seed 2

# Running:

.F

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

  1) Failure:
RadioTest#test_canal_padrao [radio_de_novo_test.rb:18]:
Expected: 16
  Actual: 72

2 runs, 2 assertions, 1 failures, 0 errors, 0 skips
```

## radio_novo_test.rb

```ruby
require "minitest/autorun"

class Radio
  attr_accessor :canal

  def initialize = @canal = 16
end

class RadioTest < Minitest::Test
  def setup = @radio = Radio.new

  def test_sintoniza
    @radio.canal = 72
    assert_equal 72, @radio.canal
  end

  def test_canal_padrao
    assert_equal 16, @radio.canal
  end
end
```

```output
Run options: --seed 2

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
10 = "Cada teste recebe um rádio novo."
```

## armadilha_porto_test.rb

{{quiz:c3-trap-1}}

## incidente-sexta.log

{{quiz:c3-incident-1}}

# Falsos sem biblioteca

- Duck typing.
- Teste o seu código, não o falso.

## ideia.md

```md
# Falsos sem biblioteca
- Para testar um objeto que depende de outro, receba o colaborador por fora, no `initialize` ou num argumento.
- No teste, entregue um **falso**: um objeto comum que responde aos mesmos métodos. Ruby não pede interface nem herança.
- Um falso pode devolver um valor fixo ou anotar as chamadas que recebeu, para o teste conferir depois.
- Afirme o que o seu código fez com a resposta do falso.
- `Minitest::Mock`, que confere chamadas esperadas, saiu do Minitest 6 para a gem `minitest-mock`.
```

## berco_test.rb

```ruby
require "minitest/autorun"

class Berco
  def initialize(mare) = @mare = mare

  def seguro?(calado) = @mare.altura > calado
end

class MareFixa
  def initialize(altura) = @altura = altura

  attr_reader :altura
end

class BercoTest < Minitest::Test
  def test_mare_baixa
    refute Berco.new(MareFixa.new(1.5)).seguro?(2.0)
  end

  def test_mare_alta
    assert Berco.new(MareFixa.new(3.5)).seguro?(2.0)
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 2 assertions, 0 failures, 0 errors, 0 skips
```

```notes
9 = "Um objeto comum que responde a `altura`."
```

## incidente-cambio.log

{{quiz:c4-incident-1}}

# Extra: spec e um teste só

- `describe` e `it`.
- Rodar um pelo nome.

## ideia.md

```md
# Extra: spec e um teste só
- O Minitest também tem a sintaxe de spec: `describe`, `it`, `before` e `after`. Por baixo, cada `describe` vira uma classe e cada `it`, um método de teste.
- Nela, a afirmação começa em `_(valor)`: `must_equal`, `must_be_empty`, `must_include`, e as formas `wont_`.
- `-n nome` roda só o teste com esse nome, e `-n /trecho/` todos os que casarem com a expressão regular.
- Use isso para investigar uma falha. No CI, rode a suíte inteira.
```

## guindaste_test.rb

```ruby
require "minitest/autorun"

describe "guindaste" do
  before { @carga = [] }

  it "começa vazio" do
    _(@carga).must_be_empty
  end

  it "conta o que ergueu" do
    @carga.push("barril", "rede")
    _(@carga.size).must_equal 2
  end
end
```

```output
Run options: --seed 0

# Running:

..

Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.

2 runs, 3 assertions, 0 failures, 0 errors, 0 skips
```

## um_teste.sh

```bash
ruby pedagio_test.rb -n test_barco_leve
ruby pedagio_test.rb -n /pesado/
```

## incidente-contagem.log

{{quiz:c5-incident-1}}
