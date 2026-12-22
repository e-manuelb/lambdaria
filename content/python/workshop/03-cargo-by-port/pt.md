# Carga por porto

Acompanha a ilha **Coleções, Iteradores e Genéricos**.

O cais guarda uma lista de caixotes como pares `(port, crate)`, duas
strings, na ordem de chegada. Escreva `cargo_by_port(arrivals)`, que
devolve um dicionário: cada chave é um porto, e o valor é a lista dos
caixotes daquele porto, na ordem em que chegaram.

- Um nome de caixote que aparece duas vezes é listado duas vezes.
- Só os portos presentes na lista viram chaves; uma lista vazia dá `{}`.
- Não altere a lista recebida.
