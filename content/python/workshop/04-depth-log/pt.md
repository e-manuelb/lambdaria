# Diário de sondagem

Acompanha a ilha **Erros e Gerenciadores de Contexto**.

Um diário de sondagem é uma lista de strings, uma por linha. Escreva
`read_depths(lines)`, que devolve as profundidades como uma lista de
inteiros, na ordem.

- Uma linha é válida quando `int(line)` a aceita.
- Uma linha em branco (vazia ou só com espaços) é ignorada.
- Para qualquer outra linha, lance `BadLine`, já definida no código inicial.
  Seu `number` é a posição da linha na lista, contando a partir de `1` e
  incluindo as linhas em branco.
- Lance-a com `from` a partir do `ValueError` que o `int` lançou, para
  manter a causa original.
