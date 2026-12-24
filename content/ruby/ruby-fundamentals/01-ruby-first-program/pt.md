+++
title = "De `ruby ola.rb` a um script que roda"
npc = "Mestra Ione Farol"
hello = [
  "Chegue mais. Em Ruby, um arquivo de texto e o comando `ruby` já bastam.",
  "Vamos imprimir, ler um erro até o fim e avisar direito quando algo der errado.",
]
after = "Muito bem. Leia o topo do erro, fale com pessoas usando `puts`, investigue com `p` e, quando falhar, diga isso ao shell."

[techniques.read-ruby-backtrace-from-top]
name = "Leia o erro a partir do topo"
desc = "A primeira linha traz arquivo, linha, mensagem e a classe do erro. As linhas `from`, abaixo dela, mostram quem chamou até ali."

[techniques.p-to-debug-puts-to-report]
name = "`p` para investigar, `puts` para informar"
desc = "`puts` escreve o texto para uma pessoa. `p` mostra o valor como ele é: aspas, `\\n`, `nil` e colchetes aparecem, e ele devolve o próprio valor."

[techniques.warn-and-exit-nonzero]
name = "Falhe no stderr, com código diferente de zero"
desc = "Escreva o problema com `warn` e termine com `exit 1`, ou faça os dois com `abort`. Assim o `>` leva só os dados e quem chamou o script vê a falha."
+++

# Um primeiro script

- Um script Ruby é um arquivo de texto terminado em `.rb`.
- `ruby ola.rb` o executa de cima para baixo.
- `#{...}` coloca um valor dentro de um texto.

## ideia.md

```md
# Um primeiro script
- Não há classe nem função principal: o Ruby executa o arquivo linha a linha. Estas lições usam o Ruby 4.0.
- `puts` escreve um valor no terminal e quebra a linha.
- `visitante = "Ada"` dá um nome a um valor; não se declara o tipo.
- Entre aspas duplas, `#{...}` é trocado pelo resultado do código de dentro. Isso se chama interpolação.
- Entre aspas simples, o texto sai como está escrito.
- `irb` abre um terminal interativo: digite `4 * 6`, aperte Enter e veja `=> 24`. Bom para experimentar.
- Veja a documentação do Ruby, "Kernel".
- No Lambdaria, o servidor tem o mesmo tipo de ponto de partida em `crates/server/src/main.rs`, em Rust.
```

```notes
2 = "Sem cerimônia: a primeira linha do arquivo já é uma instrução."
```

## ola.rb

```ruby
visitante = "Ada"
puts "porto aberto"
puts "boas-vindas, #{visitante}"
puts "lugares: #{4 * 6}"
puts 'lugares: #{4 * 6}'
```

```output
porto aberto
boas-vindas, Ada
lugares: 24
lugares: #{4 * 6}
```

```notes
3 = "A variável entra no texto."
4 = "A conta é feita antes de entrar."
5 = "Aspas simples: nada é trocado."
```

## caixas.rb

```ruby
caixas = 3
peso = 12
puts "total: #{caixas * peso} kg"
caixas = 5
puts "total: #{caixas * peso} kg"
```

```output
total: 36 kg
total: 60 kg
```

```notes
4 = "O nome passa a valer 5 daqui em diante."
5 = "O que já foi impresso não muda."
```

# `puts`, `p` e `pp`

- `puts` escreve para quem usa o programa.
- `p` mostra o valor como o Ruby o vê.
- `pp` organiza valores grandes em várias linhas.

## ideia.md

```md
# puts, p e pp
- `puts` escreve o texto do valor. Para `nil` (a ausência de valor), escreve uma linha vazia.
- Com uma lista como `["corda", "vela"]` (um array), `puts` escreve um item por linha.
- `p` escreve a forma de inspeção: aspas em textos, `nil`, colchetes e escapes como `\n` (quebra de linha) e `\t` (tab).
- Por isso `p` é a ferramenta de depuração: espaços e quebras de linha escondidos aparecem.
- `p` também devolve o valor, então dá para colocá-lo no meio de uma expressão.
- `pp` (pretty print) faz o mesmo que `p` e quebra estruturas longas em várias linhas.
- Veja a documentação do Ruby, "Kernel".
```

## mostrar.rb

```ruby
nome = "Ada"
puts nome
p nome
puts nil
p nil
puts ["corda", "vela"]
p ["corda", "vela"]
```

```output
Ada
"Ada"

nil
corda
vela
["corda", "vela"]
```

```notes
3 = "As aspas dizem: isto é um texto."
4 = "Só uma linha vazia."
6 = "Um item por linha."
7 = "A lista inteira, numa linha."
```

## conferir.rb

```ruby
codigo = p "A7"
puts "letras: #{codigo.length}"
carga = { barco: "Gaivota", caixas: [120, 340, 560, 780, 910], nota: "empilhadas na porta norte, sob a lona azul" }
pp carga
```

```output
"A7"
letras: 2
{barco: "Gaivota",
 caixas: [120, 340, 560, 780, 910],
 nota: "empilhadas na porta norte, sob a lona azul"}
```

```notes
1 = "`p` imprime e devolve o texto para `codigo`."
3 = "Um hash: pares de chave e valor."
4 = "Longo demais para uma linha: `pp` quebra."
```

## incidente-cupom.log

{{quiz:c2-incident-1}}

# Ler um erro

- Uma exceção sem tratamento para o programa.
- A primeira linha diz onde e o que falhou.
- As linhas `from` mostram o caminho até ali.

## ideia.md

```md
# Ler um erro
- Uma exceção é um erro que interrompe o que estava sendo feito. Sem tratamento, o script termina ali.
- O formato é `arquivo:linha:in 'método': mensagem (Classe)`.
- Abaixo, o Ruby costuma mostrar a linha do código e sublinhar o ponto exato com `^` (recurso `error_highlight`).
- As linhas `from` são o backtrace: cada uma é quem chamou a anterior. A primeira linha do relatório é o lugar mais fundo.
- `def nome(valor)` ... `end` define um método, um bloco de código com nome.
- `NoMethodError` aparece quando um valor não tem o método pedido.
- Veja a documentação do Ruby, "Exceptions".
```

## atracar.rb

```ruby
def atracar(berco)
  berco.upcase
end

puts "conferindo bercos"
puts atracar("norte")
puts atracar(7)
```

```output
conferindo bercos
NORTE
atracar.rb:2:in 'Object#atracar': undefined method 'upcase' for an instance of Integer (NoMethodError)

  berco.upcase
       ^^^^^^^
	from atracar.rb:7:in '<main>'
```

```notes
2 = "Aqui falha: um número não tem `upcase`."
7 = "Daqui veio a chamada que falhou."
```

## dividir.rb

```ruby
def parte(peixes, tripulantes)
  peixes / tripulantes
end

puts parte(12, 4)
puts parte(12, 0)
```

```output
3
dividir.rb:2:in 'Integer#/': divided by 0 (ZeroDivisionError)
	from dividir.rb:2:in 'Object#parte'
	from dividir.rb:6:in '<main>'
```

```notes
2 = "Dividir um inteiro por zero levanta `ZeroDivisionError`."
```

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# Falhar direito

- Erros vão para o stderr, dados para o stdout.
- O código de saída diz se deu certo.
- `abort` avisa e sai com código 1.

## ideia.md

```md
# Falhar direito
- Um programa tem duas saídas: a padrão (stdout), para os dados, e a de erro (stderr), para avisos.
- `warn "..."` e `$stderr.puts "..."` escrevem no stderr. Com `>`, o shell só redireciona o stdout.
- Ao chegar ao fim, o script sai com código 0: sucesso. `exit 1` sai na hora com código 1: falha.
- `abort "..."` escreve a mensagem no stderr e sai com código 1.
- `if condicao` ... `end` roda o meio só quando a condição é verdadeira.
- No shell, `echo $?` mostra o código do último comando. Cron e CI decidem por ele, não pelo texto.
```

## conferir_arquivos.rb

```ruby
achados = 2
esperados = 3
if achados < esperados
  warn "erro: arquivos faltando: #{esperados - achados}"
  exit 1
end
puts "tudo presente"
```

```output
erro: arquivos faltando: 1
exit status 1
```

```notes
4 = "A mensagem vai para o stderr."
5 = "Nada depois disto roda."
```

## parar.rb

```ruby
puts "lendo a lista de carga"
abort "erro: a lista de carga veio vazia"
puts "pronto"
```

```output
lendo a lista de carga
erro: a lista de carga veio vazia
exit status 1
```

```notes
2 = "Avisa no stderr e sai com código 1."
```

## comandos.sh

```bash
ruby conferir_arquivos.rb > relatorio.txt
echo $?
```

```notes
1 = "Só o stdout vai para o arquivo; o aviso fica no terminal."
2 = "Mostra o código de saída: aqui, 1."
```

## armadilha-envio.rb

{{quiz:c4-trap-1}}

## incidente-cron.log

{{quiz:c4-incident-1}}

## incidente-deploy.log

{{quiz:c4-incident-2}}

# Extra: textos congelados e avisos

- Um comentário mágico congela os textos literais.
- `ruby -w` liga os avisos do interpretador.

## ideia.md

```md
# Textos congelados e avisos
- `# frozen_string_literal: true` é um comentário mágico: na primeira linha, congela os textos fixos escritos entre aspas no arquivo. Um com `#{...}` é montado com o programa rodando e não fica congelado.
- Um texto congelado não pode ser alterado. Tentar isso levanta `FrozenError`.
- `<<` acrescenta ao próprio texto: é uma alteração. Já `+` cria um texto novo e deixa o original como está.
- `frozen?` pergunta se um valor está congelado.
- `ruby -w arquivo.rb` liga os avisos: coisas suspeitas que não param o programa, como uma variável nunca usada.
- Avisos vão para o stderr e o código de saída continua 0.
- A segunda ilha volta a falar de referências e congelamento.
```

## saudacao.rb

```ruby
# frozen_string_literal: true

saudacao = "ahoy"
puts saudacao.frozen?
saudacao << " capitao"
```

```output
true
saudacao.rb:5:in '<main>': can't modify frozen String: "ahoy" (FrozenError)
```

```notes
1 = "Precisa vir antes do código."
5 = "Alterar um texto congelado falha."
```

## aviso.rb

```ruby
def total
  sobra = 10
  42
end

puts total
```

```output
42
aviso.rb:2: warning: assigned but unused variable - sobra
```

```notes
2 = "Atribuída e nunca lida: `-w` avisa."
6 = "O programa roda até o fim mesmo assim."
```
