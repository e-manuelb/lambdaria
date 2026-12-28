+++
title = "RuboCop, avisos e tipos"
npc = "Mestre Olavo Prumo"
hello = [
  "O prumo mostra o que o olho deixa passar.",
  "Deixe a ferramenta apontar, e decida você o que aquilo significa.",
]
after = "Reto como um prumo. Mantenha a máquina lendo seu código a cada mudança."

[techniques.ruby-lint-cops-in-ci]
name = "Cops de Lint no CI"
desc = "O CI roda o RuboCop, e um provável bug que ele enxerga barra a mudança."

[techniques.ruby-warnings-in-ci]
name = "Avisos do Ruby no CI"
desc = "O `ruby -w` mostra o que o analisador suspeita, e o CI precisa tratar esse texto como falha."

[techniques.ruby-shared-rubocop-config]
name = "Configuração única do RuboCop"
desc = "Um `.rubocop.yml` no repositório decide o estilo uma vez, para todas as máquinas."
+++

# RuboCop e seus departamentos

- Lint, Style, Layout e Metrics.
- Ler um relatório de infrações.

## ideia.md

```md
# RuboCop e seus departamentos
- O RuboCop lê código Ruby sem rodá-lo e relata **infrações**. Acrescente-o ao `Gemfile` e rode `bundle exec rubocop`.
- Cada verificação é um **cop**, agrupado em departamentos. `Lint` aponta prováveis bugs, `Style` convenções, `Layout` espaçamento e `Metrics` tamanho.
- Uma linha do relatório traz arquivo, linha, coluna, uma letra de gravidade (`C` convenção, `W` aviso, `E` erro), o cop e a mensagem.
- Uma infração de `Style` é uma preferência combinada pela equipe. Uma de `Lint` pede olhar o que o código faz.
- `--only` limita a execução aos departamentos ou cops que você nomear, e `--except` os deixa de fora.
- Veja a documentação do RuboCop, "Basic usage" e o departamento `Lint`. Para comparar: `cargo clippy --all-targets -- -D warnings` em `.github/workflows/ci.yml`.
```

## porto.rb

```ruby
def taxa_do_berco(comprimento)
  tarifa = 4
  sobra = 10
  return comprimento*tarifa
end
```

```output
Inspecting 1 file
W

Offenses:

porto.rb:3:3: W: [Correctable] Lint/UselessAssignment: Useless assignment to variable - sobra.
  sobra = 10
  ^^^^^
porto.rb:4:3: C: [Correctable] Style/RedundantReturn: Redundant return detected.
  return comprimento*tarifa
  ^^^^^^
porto.rb:4:21: C: [Correctable] Layout/SpaceAroundOperators: Surrounding space missing for operator *.
  return comprimento*tarifa
                    ^

1 file inspected, 3 offenses detected, 3 offenses autocorrectable
```

```notes
3 = "Atribuída e nunca lida."
4 = "O `return` e o espaçamento são convenções."
```

# Configuração e correção automática

- `.rubocop.yml`.
- Desligar um cop, e `-a`.

## ideia.md

```md
# Configuração e correção automática
- O `.rubocop.yml`, guardado junto do código, traz as escolhas. `TargetRubyVersion` diz para qual Ruby é o código, e `NewCops: enable` liga os cops que as atualizações trazem.
- Um cop pode ser desligado nesse arquivo com `Enabled: false`. Dá para nomear um departamento inteiro. Escreva um comentário dizendo o porquê.
- Um comentário `# rubocop:disable Departamento/Cop` no fim de uma linha o cala naquela linha. Nomeie um cop só e dê o motivo depois de `--`. Numa linha só dele, o comentário vale para o que vem depois, até `# rubocop:enable`.
- Cada desligamento na linha esconde aquele cop de vez naquele código, então prefira consertar o código.
- `rubocop -a` aplica as correções marcadas como seguras, e `-A` também as inseguras. Leia o diff nos dois casos.
- Veja a documentação do RuboCop, "Configuration".
```

## .rubocop.yml

```yaml
AllCops:
  TargetRubyVersion: 4.0
  NewCops: enable

# Um arquivo por script: o comentário de classe só repetiria o nome.
Style/Documentation:
  Enabled: false
Style/FrozenStringLiteralComment:
  Enabled: false
```

## tarifa.rb

```ruby
# Toda tarifa é chamada com o comprimento e a zona.
def taxa_fixa(comprimento, zona) # rubocop:disable Lint/UnusedMethodArgument -- assinatura comum
  comprimento * 3
end
```

```output
Inspecting 1 file
.

1 file inspected, no offenses detected
```

```notes
2 = "Um cop, uma linha e o motivo."
```

## autocorrigir.sh

```bash
# Transcrição: o porto.rb do capítulo 1, corrigido no próprio arquivo.
bundle exec rubocop -a porto.rb
cat porto.rb
```

```output
Inspecting 1 file
W

Offenses:

porto.rb:3:3: W: [Corrected] Lint/UselessAssignment: Useless assignment to variable - sobra.
  sobra = 10
  ^^^^^
porto.rb:3:3: W: [Corrected] Lint/Void: Literal 10 used in void context.
  10
  ^^
porto.rb:4:3: C: [Corrected] Style/RedundantReturn: Redundant return detected.
  return comprimento*tarifa
  ^^^^^^
porto.rb:4:21: C: [Corrected] Layout/SpaceAroundOperators: Surrounding space missing for operator *.
  return comprimento*tarifa
                    ^

1 file inspected, 4 offenses detected, 4 offenses corrected
def taxa_do_berco(comprimento)
  tarifa = 4
  comprimento * tarifa
end
```

## armadilha_taxas.rb

{{quiz:c2-trap-1}}

# Avisos e o analisador

- `ruby -w`.
- O que o Prism vê.

## ideia.md

```md
# Avisos e o analisador
- `ruby -w arquivo.rb` liga os avisos. Alguns saem da leitura do código: uma local nunca usada, um argumento ambíguo, `=` onde provavelmente se queria `==`.
- O aviso vai para a saída de erro e não muda o status de saída. Para barrar um job de CI, o próprio job precisa procurá-lo.
- O Ruby lê o código com o analisador Prism. `Prism.parse(texto)` devolve a árvore sintática, com os erros e avisos.
- Nem toda suspeita tem aviso: um parâmetro de bloco que esconde uma local de fora passa no `ruby -w`. O RuboCop tem o `Lint/ShadowingOuterLocalVariable` para isso, um cop que vem desligado.
- Veja a documentação do Ruby, "Prism".
```

## avisos.rb

```ruby
def numero_da_doca(codigo)
  sobra = codigo + 1 # rubocop:disable Lint/UselessAssignment -- mostrado ao ruby -w
  codigo * 10
end

porte = 3
puts [1, 2].map { |porte| porte * 2 }.sum
puts porte
puts numero_da_doca(4)
```

```output
6
3
40
avisos.rb:2: warning: assigned but unused variable - sobra
```

```notes
2 = "Relatada pelo `ruby -w`."
7 = "Esconde o `porte` de fora: o Ruby não avisa."
```

## conferir.rb

```ruby
require "prism"

fonte = "def total\n  imposto = 2\n  10\nend\n"
resultado = Prism.parse(fonte)

puts resultado.success?
puts resultado.warnings.map(&:message)
```

```output
true
assigned but unused variable - imposto
```

```notes
4 = "Analisa o texto sem executá-lo."
```

## incidente-desconto.log

{{quiz:c3-incident-1}}

# Tipos como ideia

- Assinaturas RBS.
- O que um verificador acrescenta.

## ideia.md

```md
# Tipos como ideia
- RBS é uma linguagem para descrever os tipos de código Ruby, em arquivos `.rbs` separados do código.
- `def nome: (Integer) -> String` se lê: recebe um `Integer`, devolve uma `String`. `String?` é uma `String` ou `nil`, e `Array[String]` uma lista delas.
- O Ruby roda o programa sem ler esses arquivos. Um verificador de tipos à parte, como o Steep, compara o código com as assinaturas.
- As assinaturas ajudam mais nas bordas de um serviço: o que um método aceita, devolve e pode deixar como `nil`.
- Veja a documentação do RBS sobre a sintaxe.
```

## mare.rbs

```rbs
class Mare
  def initialize: (Array[Float] alturas) -> void
  def maior: () -> Float?
  def rotulo: (Integer hora) -> String
end
```

## em_execucao.rb

```ruby
# mare.rbs poderia declarar: def caixas_para: (Integer) -> Integer
def caixas_para(quilos) = quilos / 50

p caixas_para(120)
p caixas_para(120.0)
```

```output
2
2.4
```

```notes
5 = "Entra um `Float` e sai um `Float`: nada conferiu."
```

## incidente-capitao.log

{{quiz:c4-incident-1}}

# Extra: o pipeline

- Lint, testes e auditoria a cada mudança.
- Uma configuração para todos.

## ideia.md

```md
# Extra: o pipeline
- Um job de CI repete as mesmas verificações a cada mudança: lint, testes e uma auditoria das gems.
- O `ruby/setup-ruby` lê o `.ruby-version`, e `bundler-cache: true` instala a partir do lockfile.
- No shell padrão do GitHub, um passo `run` para no primeiro comando que falha, e isso reprova o job.
- `needs` lista os jobs que precisam passar antes de um job começar.
- O `bundler-audit` compara o lockfile com os avisos de segurança publicados. Acrescente-o ao `Gemfile` antes.
```

## ci.yml

```yaml
name: ci
on: [push, pull_request]
jobs:
  checks:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: ruby/setup-ruby@v1
        with:
          bundler-cache: true
      - run: bundle exec rubocop
      - run: |
          bundle exec rspec 2> rspec.err
          ! grep "warning:" rspec.err
        env:
          RUBYOPT: -w
      - run: bundle exec bundler-audit check --update
```

```notes
11 = "Sai com falha quando há infrações."
14 = "Reprova o passo se um aviso foi impresso."
```

## incidente-aspas.log

{{quiz:c5-incident-1}}
