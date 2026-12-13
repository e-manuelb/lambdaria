+++
title = "Do python3 a um programa rodando"
npc = "Mestre Rafael Rastro"
hello = [
  "Entre na oficina azul e amarela. Aqui um programa é um arquivo e um comando.",
  "Vamos rodar, errar de propósito e aprender a ler o que o Python diz quando falha.",
]
after = "Bom. Quando o Python reclamar, comece pela última linha. Ela diz o que aconteceu."

[techniques.read-traceback-bottom-up]
name = "Ler o traceback de baixo para cima"
desc = "A última linha traz o tipo do erro e a mensagem. Depois suba pelos quadros até o último `File` do seu código, que aponta a linha onde o erro apareceu."

[techniques.errors-to-stderr]
name = "Erros vão para o stderr"
desc = "Escreva mensagens de erro com `print(..., file=sys.stderr)`. Assim `>` e `|` levam só os dados, e quem monitora o stderr enxerga a falha."

[techniques.repr-in-fstrings]
name = "`!r` nos f-strings ao depurar"
desc = "Use `{valor!r}` para ver o `repr`: as aspas mostram espaços sobrando e distinguem o texto `None` do valor `None`."
+++

# Um primeiro programa

- `python3 ola.py` roda um arquivo, de cima para baixo.
- O `print` escreve na tela, com `sep` e `end` ajustáveis.
- Um `def` só define a função: o corpo roda quando ela é chamada.

## ideia.md

```md
# Um primeiro programa
- `python3 ola.py` lê o arquivo e executa um comando depois do outro, de cima para baixo.
- O `print` escreve os argumentos separados por um espaço e termina com uma quebra de linha.
- `sep=` troca o separador e `end=` troca o final.
- Não existe um `main` obrigatório: o próprio arquivo é o programa.
- Um bloco se marca pela indentação (quatro espaços), não por chaves.
- Um `def` só define a função. O corpo roda quando ela é chamada.
- Veja a documentação do Python, "An Informal Introduction to Python".
```

```notes
3 = "Cada argumento é convertido em texto com `str`, e os textos são unidos pelo separador."
5 = "Um `main` é só uma convenção. O capítulo sobre módulos mostra a que serve o `__name__`."
7 = "Definir e chamar são dois passos. Sem a chamada, o corpo nunca roda."
```

## ola.py

```python
print("inicio")
total = 2 + 3
print(total)
print("a", "b", sep="-")
print("sem quebra", end="|")
print("fim")
```

```output
inicio
5
a-b
sem quebra|fim
```

```notes
1 = "A primeira linha roda primeiro. Não há nenhum ponto de entrada a declarar."
4 = "Dois argumentos, unidos pelo `sep`."
5 = "O `end` troca a quebra de linha por uma barra, então o próximo `print` continua na mesma linha."
```

## ordem.py

```python
def saudar():
    print("dentro de saudar")

print("antes")
saudar()
print("depois")
```

```output
antes
dentro de saudar
depois
```

```notes
1 = "O `def` cria a função e não imprime nada."
5 = "A chamada executa o corpo, e só então a linha 6 roda."
```

# Nomes e valores

- `=` liga um nome a um valor.
- O tipo vive no valor, não no nome.
- O PEP 8 pede `snake_case` para nomes comuns.

## ideia.md

```md
# Nomes e valores
- `=` liga um nome a um valor. Não há declaração de tipo.
- O tipo pertence ao valor. O mesmo nome pode ser ligado depois a um valor de outro tipo.
- `type(x)` mostra o tipo do valor que `x` tem agora.
- Os tipos básicos: `int`, `float`, `str` e `bool`.
- O PEP 8 pede `snake_case` para variáveis e funções, e `MAIUSCULAS` para constantes.
- Uma constante é só uma convenção: o Python não impede de reatribuí-la.
- Veja a documentação do Python, "An Informal Introduction to Python", e o PEP 8.
```

```notes
3 = "Ligar de novo não altera o valor antigo, só move o nome."
4 = "O `type` descreve o valor, não o nome."
6 = "Nomes como `nomeJogador` funcionam, mas fogem do estilo da comunidade."
```

```panel
kind = "table"
title = "Nomes no PEP 8"
header = ["Para", "Estilo", "Exemplo"]
rows = [
  ["variável, função", "`snake_case`", "`vidas_extras`"],
  ["constante", "`MAIUSCULAS`", "`MAX_VIDAS`"],
  ["classe", "`CamelCase`", "`Mochila`"],
]
```

## valores.py

```python
vidas = 3
vidas = vidas - 1
nome = "Ada"
preco = 9.5
pronto = True
print(nome, vidas, preco, pronto)
print(type(vidas), type(nome), type(preco), type(pronto))
vidas = "tres"
print(type(vidas))
```

```output
Ada 2 9.5 True
<class 'int'> <class 'str'> <class 'float'> <class 'bool'>
<class 'str'>
```

```notes
2 = "Isto liga `vidas` ao resultado da conta, que é um novo `int`."
7 = "Quatro valores, quatro tipos."
8 = "O mesmo nome agora aponta para um `str`. Nada reclama."
```

## incidente-tipos.log

{{quiz:c2-incident-1}}

# Lendo um traceback

- A última linha traz o erro e a mensagem.
- Os quadros vêm do mais antigo ao mais recente.
- Um `SyntaxError` aparece antes de qualquer linha rodar.

## ideia.md

```md
# Lendo um traceback
- Um erro sem tratamento imprime `Traceback (most recent call last):`, os quadros e, por último, o erro.
- Cada quadro mostra arquivo, linha, função e o código.
- Os quadros vêm em ordem: a chamada mais recente fica por último, logo acima do erro.
- Os acentos circunflexos (PEP 657) e os `~` marcam a parte da linha que falhou.
- Leia de baixo para cima: o tipo e a mensagem, depois o último quadro do seu código.
- `NameError` é o erro de um nome que nunca foi ligado. Ele só aparece quando a linha roda.
- Um `SyntaxError` vem da leitura do arquivo, antes de qualquer linha rodar.
- Veja no Lambdaria: sem código Python. Compare o `main` do servidor em `crates/server/src/main.rs`, onde o compilador do Rust acusa um nome errado antes de rodar. Veja a documentação do Python, "Errors and Exceptions", e o PEP 657.
```

```notes
2 = "O texto entre parênteses diz a ordem: a chamada mais recente fica por último."
5 = "Os acentos apontam a expressão exata. Com várias chamadas na mesma linha, isso faz diferença."
7 = "A mensagem pode sugerir um nome parecido."
```

## quebra.py

```python
def total_do_carrinho(precos):
    total = 0
    for preco in precos:
        total = total + preco
    return totl

print("comeco")
print(total_do_carrinho([10, 20]))
```

```output
comeco
Traceback (most recent call last):
  File "quebra.py", line 8, in <module>
    print(total_do_carrinho([10, 20]))
          ~~~~~~~~~~~~~~~~~^^^^^^^^^^
  File "quebra.py", line 5, in total_do_carrinho
    return totl
           ^^^^
NameError: name 'totl' is not defined. Did you mean: 'total'?
```

```notes
5 = "A linha que falhou: `totl` nunca foi ligado."
```

## sintaxe.py

```python
vidas = 3
if vidas > 0
    print("vivo")
```

```output
  File "sintaxe.py", line 2
    if vidas > 0
                ^
SyntaxError: expected ':'
```

```notes
2 = "Falta o `:` no fim do `if`."
```

## armadilha-nome.py

{{quiz:c3-trap-1}}

## incidente-nome.log

{{quiz:c3-incident-1}}

# f-strings e o stderr

- `f"{nome}"` põe valores no texto.
- `{x!r}`, `{x:.2f}` e `{x=}` ajudam a depurar e a formatar.
- Os erros vão para o stderr.

## ideia.md

```md
# f-strings e o stderr
- Um texto com prefixo `f` calcula o que está entre chaves: `f"Oi, {nome}"`.
- `{expr!r}` mostra o `repr` do valor, com aspas em textos. É a melhor forma de depurar.
- `{preco:.2f}` formata com duas casas decimais.
- `{x=}` mostra o texto da expressão, o `=` e o valor.
- Sem o prefixo `f`, as chaves ficam no texto como estão.
- `print(..., file=sys.stderr)` escreve no stderr, o canal dos erros. O `print` sozinho usa o stdout.
- `>` e `|` levam só o stdout. O stderr ainda chega ao terminal.
- Veja a documentação do Python, "Input and Output", e "Lexical analysis".
```

```notes
4 = "O `.2f` pede duas casas, mesmo que o valor seja 9.5."
5 = "Útil para um `print` rápido: o nome aparece sem você digitá-lo duas vezes."
8 = "Um redirecionamento para um arquivo não captura o stderr."
```

```panel
kind = "table"
title = "Dentro das chaves"
header = ["Escrito", "Mostra"]
rows = [
  ["`{x}`", "o valor, como `str`"],
  ["`{x!r}`", "o `repr` do valor"],
  ["`{x:.2f}`", "o valor com duas casas"],
  ["`{x=}`", "`x=` e o valor"],
]
```

## textos.py

```python
import sys

nome = "Ada"
itens = ["mapa", "chave"]
preco = 9.5
print(f"Ola, {nome}!")
print(f"{nome} leva {len(itens)} itens")
print(f"preco: {preco:.2f}")
print(f"{nome!r} e {itens!r}")
print(f"{preco=}")
print("aviso: pouca luz", file=sys.stderr)
```

```output
Ola, Ada!
Ada leva 2 itens
preco: 9.50
'Ada' e ['mapa', 'chave']
preco=9.5
```

```notes
7 = "A chamada a `len` roda dentro das chaves."
10 = "O `{preco=}` imprime o nome, o `=` e o valor."
11 = "Isto vai para o stderr, então não aparece na saída acima."
```

## colchetes.py

```python
codigo = "A1 "
print(f"[{codigo}]")
print(f"[{codigo!r}]")
```

```output
[A1 ]
['A1 ']
```

```notes
2 = "O espaço no fim fica escondido entre os colchetes."
3 = "As aspas do `repr` mostram o espaço sobrando."
```

## armadilha-prefixo.py

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: o que o python3 faz

- O `python3` compila o arquivo para bytecode e o executa.
- Os `.pyc` ficam em `__pycache__`.
- O REPL e os template strings (PEP 750).

## ideia.md

```md
# O que o python3 faz
- O `python3` compila o arquivo para bytecode e depois o executa numa máquina virtual.
- O bytecode de um módulo importado é guardado em `__pycache__`, em arquivos `.pyc`.
- O `python3 -m dis` imprime o bytecode de um arquivo.
- O REPL (`python3` sem arquivo) lê, roda e mostra o valor de cada expressão.
- No REPL, `_` guarda o último valor mostrado.
- Um template string (PEP 750), escrito `t"..."`, é um `Template`: guarda os textos e os valores separados.
- Quem recebe o `Template` decide como juntar as partes, por exemplo escapando HTML.
- Veja a documentação do Python, "dis", e o PEP 750.
```

```notes
4 = "Cada linha do `dis` é uma instrução de bytecode, com a linha do código à esquerda."
7 = "O `t` no lugar do `f` não monta o texto: guarda as partes."
8 = "Isso evita montar uma consulta ou um HTML colando valores à mão."
```

```panel
kind = "flow"
title = "Do arquivo ao processo"
steps = ["`ola.py`", "compilação", "bytecode", "a máquina virtual executa"]
```

## bytecode.py

```python
print("ola")
```

```output
  0           RESUME                   0

  1           LOAD_NAME                0 (print)
              PUSH_NULL
              LOAD_CONST               0 ('ola')
              CALL                     1
              POP_TOP
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE
```

```notes
1 = "Uma linha de código vira poucas instruções."
```

## modelo.py

```python
nome = "Ada"
modelo = t"Ola, {nome}!"
print(type(modelo).__name__)
print(modelo.strings)
print(modelo.values)
```

```output
Template
('Ola, ', '!')
('Ada',)
```

```notes
2 = "O prefixo `t` cria um `Template`, não um `str`."
4 = "Os textos fixos, em volta do valor."
5 = "Os valores, na ordem em que aparecem."
```
