# Primeiro selo repetido

Acompanha a ilha **CPython, Desempenho e Dados**.

Cada encomenda que passa pelo portão tem um selo, um inteiro. Escreva
`first_repeat(seals)`, que devolve o primeiro selo que aparece pela segunda
vez, lendo a lista do começo. Se nenhum selo se repete, devolva `None`.

Em `[5, 8, 8, 5]` a resposta é `8`: a segunda aparição dele vem antes do
segundo `5`.

A lista pode ter 100.000 selos, e os testes ainda precisam terminar dentro
do tempo limite. Pense em quanto custa cada busca.
