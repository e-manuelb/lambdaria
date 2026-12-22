# Odre de água

Acompanha a ilha **Objetos, Memória e Tipos**.

Escreva a classe `WaterSkin`. Todas as quantidades são inteiros, zero ou
mais.

- `WaterSkin(capacity)` cria um odre vazio. Ele tem os atributos `capacity`
  (capacidade) e `level` (quanta água há dentro, `0` no começo).
- `fill(amount)` coloca água, sem nunca passar da capacidade, e devolve
  quanto de fato entrou.
- `drink(amount)` retira água, sem nunca ficar abaixo de zero, e devolve
  quanto de fato saiu.
- Dois odres são iguais (`==`) quando têm a mesma capacidade e o mesmo
  nível. Um odre nunca é igual a algo que não seja um `WaterSkin`.
