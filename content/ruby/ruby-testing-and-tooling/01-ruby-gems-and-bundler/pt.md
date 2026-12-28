+++
title = "Gems, Bundler e lockfiles"
npc = "Mestra Violeta Selo"
hello = [
  "Todo caixote que sobe a bordo traz número e selo. Gem também.",
  "Aprenda a subir sempre a mesma carga, em qualquer máquina.",
]
after = "Muito bem. Agora você sabe o que subiu a bordo, e como conferir."

[techniques.ruby-commit-lockfile-checksums]
name = "Lockfile no repositório, com checksums"
desc = "O `Gemfile.lock` commitado fixa as versões resolvidas, e os checksums conferem o arquivo de cada gem."

[techniques.ruby-pin-version-file]
name = "Fixar o Ruby com `.ruby-version`"
desc = "Um arquivo no repositório diz qual Ruby usar na máquina de cada um, no CI e no servidor."

[techniques.ruby-pessimistic-constraint]
name = "Restringir com `~>`"
desc = "O operador aceita atualizações dentro de uma faixa e barra a versão seguinte."

[techniques.ruby-bundle-exec]
name = "Rodar com `bundle exec`"
desc = "O comando roda com as versões do lockfile, e não com as que a máquina tiver."
+++

# O que é uma gem

- Código, versão e dependências.
- `require` procura em `$LOAD_PATH`.

## ideia.md

```md
# O que é uma gem
- Uma gem é um pacote: código Ruby, um número de versão e a lista das gems de que ele precisa.
- `require` procura o arquivo nas pastas de `$LOAD_PATH`, uma a uma, e carrega a primeira cópia que achar. Ativar uma gem põe a pasta `lib` dela nessa lista.
- O `require` não lê de novo um arquivo que já carregou.
- Gems **padrão** (default), como `json`, vêm com o Ruby e podem ser carregadas sem constar no `Gemfile`.
- Gems **embutidas** (bundled), como `minitest`, `bigdecimal` e `logger`, também vêm instaladas, mas sob o Bundler só carregam se fizerem parte do bundle. `bigdecimal` virou embutida no Ruby 3.4, e `logger` no 4.0.
- Veja os guias do RubyGems, \"What is a gem?\", e as notícias do Ruby 4.0, \"Stdlib updates\".
```

## carga.rb

```ruby
require "rack"

puts Rack.release
p require("rack")
p $LOADED_FEATURES.grep(%r{/rack\.rb\z}).size
```

```output
3.2.9
false
1
```

```notes
4 = "A gem já está carregada: nada é lido de novo."
```

## padrao_e_embutida.rb

```ruby
%w[json bigdecimal].each do |nome|
  require nome
  puts "#{nome}: carregada"
rescue LoadError
  puts "#{nome}: fora do bundle"
end
```

```output
json: carregada
bigdecimal: fora do bundle
```

```notes
2 = "Este programa roda sob um Gemfile que só tem `rack`."
```

# Gemfile e Gemfile.lock

- O pedido e o resultado.
- `~>` limita a faixa.

## ideia.md

```md
# Gemfile e Gemfile.lock
- O `Gemfile` é o pedido: quais gems, em que faixa de versão. O `Gemfile.lock` é o resultado: a versão exata de cada uma, inclusive das dependências das dependências.
- `~> 1.4.2` aceita de 1.4.2 até antes de 1.5. `~> 1.4` aceita de 1.4 até antes de 2.0: o último número escrito pode subir.
- Grupos separam o que só o desenvolvimento e os testes usam. A produção pode instalar sem eles.
- `bundle install` instala o que o lockfile diz e só resolve o que o `Gemfile` mudou. `bundle update` resolve de novo e pode subir versões.
- Numa biblioteca, prefira `~>` a uma versão exata: quem usa a sua gem ainda recebe correções.
- Veja a documentação do Bundler, \"Gemfile\" e \"bundle install\". Para comparar: o `Cargo.lock` na raiz do Lambdaria faz o mesmo papel, e `cargo run -p lambdaria-content --locked`, em `.github/workflows/ci.yml`, recusa um lockfile desatualizado.
```

## Gemfile

```ruby
source "https://rubygems.org"

gem "rack", "~> 3.2"
gem "pg", "~> 1.7"

group :development, :test do
  gem "rspec", "~> 3.13"
end
```

## Gemfile.lock

```text
GEM
  remote: https://rubygems.org/
  specs:
    pg (1.7.1)
    rack (3.2.9)

DEPENDENCIES
  pg (~> 1.7)
  rack (~> 3.2)

# recorte: o rspec e as gems de que ele depende ficaram de fora
```

## restricao.rb

```ruby
regra = Gem::Requirement.new("~> 1.4.2")

["1.4.2", "1.4.9", "1.5.0"].each do |texto|
  versao = Gem::Version.new(texto)
  puts "#{texto} #{regra.satisfied_by?(versao)}"
end
```

```output
1.4.2 true
1.4.9 true
1.5.0 false
```

```notes
1 = "De 1.4.2 até antes de 1.5."
```

## incidente-versao.log

{{quiz:c2-incident-1}}

# Instalação reproduzível

- Checksums e plataformas.
- `.ruby-version` e `bundle exec`.

## ideia.md

```md
# Instalação reproduzível
- Commite o `Gemfile.lock` de uma aplicação. Sem ele, cada máquina resolve as versões no dia em que instala.
- Os lockfiles criados pelo Bundler 4 trazem a seção `CHECKSUMS`, com o SHA-256 de cada gem. Se o arquivo baixado não bater, a instalação para.
- `PLATFORMS` lista os sistemas para os quais o lockfile foi resolvido: gems com código compilado mudam de um para outro. `bundle lock --add-platform` acrescenta um.
- `.ruby-version` diz o Ruby do projeto, e os gerenciadores de versão o leem. No `Gemfile`, `ruby file: \".ruby-version\"` faz o Bundler recusar outro Ruby.
- Um comando solto, como `rubocop`, ativa a versão mais nova instalada na máquina. `bundle exec rubocop` usa a do lockfile.
- Veja a documentação do Bundler, \"bundle lock\", e os guias do RubyGems, \"Patterns\".
```

## Gemfile.lock

```text
PLATFORMS
  arm64-darwin
  x86_64-linux

CHECKSUMS
  rack (3.2.9) sha256=8235c1d08f0c461bedcff4413bbeba888173e5b09e1332ae951c98f0ee460dcc
```

## .ruby-version

```text
4.0.10
```

## versao_carregada.rb

```ruby
require "rack"

travada = Gem.loaded_specs.fetch("rack")
puts "#{travada.name} #{travada.version}"
p Gem.loaded_specs.key?("rspec-core")
p Bundler.default_gemfile.basename.to_s
```

```output
rack 3.2.9
false
"Gemfile"
```

```notes
3 = "A especificação que o Bundler ativou."
5 = "O `rspec` não está neste bundle."
```

## armadilha-checagens.rb

{{quiz:c3-trap-1}}

## incidente-servidor.log

{{quiz:c3-incident-1}}

# Cadeia de suprimentos

- Uma gem é código de outra pessoa.
- Revise antes de adicionar.

## ideia.md

```md
# Cadeia de suprimentos
- Uma gem roda com as mesmas permissões da sua aplicação: lê variáveis de ambiente, abre conexões, grava arquivos. Uma extensão nativa roda código já na instalação.
- **Typosquatting**: publicar um nome quase igual ao de uma gem conhecida e esperar um erro de digitação.
- Antes de adicionar: confira o nome letra por letra, quem mantém, o repositório, as dependências e se há extensões.
- `bundler-audit` compara as versões do `Gemfile.lock` com uma base de avisos de segurança publicados.
- Leia o diff do lockfile na revisão: uma dependência nova aparece ali.
```

## revisao.rb

```ruby
require "rack"

ficha = Gem.loaded_specs.fetch("rack")
puts "licencas: #{ficha.licenses.join(", ")}"
puts "extensoes nativas: #{ficha.extensions.size}"
puts "dependencias: #{ficha.runtime_dependencies.size}"
```

```output
licencas: MIT
extensoes nativas: 0
dependencias: 0
```

## auditoria.sh

```bash
gem install bundler-audit
bundle audit check --update
```

## incidente-segredos.log

{{quiz:c4-incident-1}}

# Extra: por dentro de uma gem

- `.gemspec`, `lib/` e versão.
- Versão semântica.

## ideia.md

```md
# Extra: por dentro de uma gem
- O `.gemspec` descreve a gem: nome, versão, arquivos e dependências.
- `lib/` é a pasta que entra em `$LOAD_PATH`. A versão costuma ficar numa constante, em `version.rb`.
- `add_dependency` vale para quem instala a gem. `add_development_dependency` só interessa a quem trabalha nela.
- Versão semântica, `MAJOR.MINOR.PATCH`: MAJOR quebra quem usa, MINOR acrescenta sem quebrar, PATCH corrige. É um acordo de quem publica, não uma garantia.
- Um sufixo com letras, como `.pre1`, marca uma pré-versão, que vem antes da final.
```

## arvore.txt

```text
mare/
├── mare.gemspec
├── lib/
│   ├── mare.rb
│   └── mare/
│       └── version.rb
└── test/
    └── mare_test.rb
```

## mare.gemspec

```ruby
require_relative "lib/mare/version"

Gem::Specification.new do |s|
  s.name = "mare"
  s.version = Mare::VERSION
  s.summary = "Tabua de mares"
  s.authors = ["Equipe do cais"]
  s.files = Dir["lib/**/*.rb"]
  s.add_dependency "rack", "~> 3.2"
end
```

## ordem_de_versoes.rb

```ruby
textos = ["1.10.0", "2.0.0", "1.9.3", "2.0.0.pre1"]
puts textos.map { |texto| Gem::Version.new(texto) }.sort
```

```output
1.9.3
1.10.0
2.0.0.pre1
2.0.0
```

```notes
2 = "Compara número a número, não letra a letra."
```
