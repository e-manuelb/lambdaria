+++
title = "Classes ocultas e inline caches"
npc = "Mestra Otília Molde"
hello = [
  "Todo objeto que você cria é despejado num molde. Você nunca vê o molde, mas o motor vê.",
  "Hoje vamos contar moldes, e entender por que um é melhor que vinte.",
]
after = "Mesmos campos, mesma ordem, um tipo de coisa em cada lista. Mantenha os formatos firmes e o motor cumpre o que promete."

[techniques.initialize-all-fields-in-constructor]
name = "Dê valor a todo campo de saída"
desc = "O construtor ou a fábrica atribui todas as propriedades, usando `null` no que ainda não se sabe, em vez de criar algumas só em certos casos."

[techniques.keep-property-order-stable]
name = "Mantenha uma ordem de propriedades"
desc = "Objetos com os mesmos campos nascem com eles na mesma sequência, por exemplo passando todos por uma única fábrica."

[techniques.avoid-delete-on-hot-objects]
name = "Não apague de objetos muito usados"
desc = "Para esvaziar um campo, atribua `null` ou copie o objeto sem ele. Remover a propriedade pode empurrar o objeto para o armazenamento lento."

[techniques.keep-one-element-kind]
name = "Mantenha um tipo de elemento"
desc = "O array recebe valores de um só tipo e sem buracos: preencha com `push` e deixe marcadores como textos fora de listas de números."
+++

# Formatos de objeto

- O V8 dá um formato a cada objeto.
- Mesmos campos na mesma ordem o compartilham.
- Ordem e campos importam.

## ideia.md

```md
# Formatos de objeto
- O JavaScript deixa qualquer objeto ter qualquer propriedade, a qualquer momento.
- Mesmo assim o V8 quer ler propriedades depressa, então guarda uma descrição oculta de cada objeto: o formato.
- O V8 chama essa descrição de map, ou classe oculta. Não é a coleção `Map`.
- O formato diz quais propriedades existem, em que ordem e onde cada valor fica.
- Objetos com os mesmos nomes, criados na mesma ordem, podem dividir um formato.
- Outra ordem, ou um nome a mais, gera outro formato.
- Dividir é barato: o motor aprende um layout e o reaproveita.
- O `%HaveSameMap(a, b)`, só para testes, pergunta se dois objetos dividem o formato.
- Uma struct do Rust fixa o layout na compilação; aqui ele é descoberto com o programa rodando.
- Veja o blog do V8, "Fast properties in V8".
```

```notes
3 = "A descrição oculta."
10 = "Fixado cedo ou descoberto depois."
```

```panel
kind = "table"
title = "Mesmo formato ou não"
header = ["Criado como", "Divide o formato?"]
rows = [
  ["mesmos nomes, mesma ordem", "pode dividir"],
  ["mesmos nomes, outra ordem", "não"],
  ["um nome a mais", "não"],
]
```

## formatos.js

```javascript
const igual = (a, b) => %HaveSameMap(a, b);

const primeiro = { peso: 3, cidade: 7 };
const segundo = { peso: 9, cidade: 2 };
const trocado = { cidade: 2, peso: 9 };
const extra = { peso: 1, cidade: 1, pago: 1 };

console.log("mesma ordem:", igual(primeiro, segundo));
console.log("ordem trocada:", igual(primeiro, trocado));
console.log("um campo a mais:", igual(primeiro, extra));
console.log(Object.keys(trocado));
```

```output
mesma ordem: true
ordem trocada: false
um campo a mais: false
[ 'cidade', 'peso' ]
```

```notes
1 = "Nativa de teste, ligada só com `--allow-natives-syntax`. Nunca vai para produção."
5 = "Mesmos nomes, outra ordem."
11 = "A ordem fica registrada."
```

## cresce.js

```javascript
function vazio() {
  return {};
}

const a = vazio();
const b = vazio();
console.log("ambos vazios:", %HaveSameMap(a, b));
a.id = 1;
console.log("depois de a.id:", %HaveSameMap(a, b));
b.id = 2;
console.log("depois de b.id:", %HaveSameMap(a, b));
a.tamanho = 4;
b.marca = 5;
console.log("nomes diferentes:", %HaveSameMap(a, b));
```

```output
ambos vazios: true
depois de a.id: false
depois de b.id: true
nomes diferentes: false
```

```notes
8 = "a muda para um formato novo."
10 = "b faz o mesmo caminho."
```

## incidente_desotimizacao.log

{{quiz:c1-incident-1}}

# Delete e modo dicionário

- `delete` remove uma propriedade.
- Pode deixar o objeto no armazenamento lento.
- Atribuir `null` preserva o formato.

## ideia.md

```md
# Delete e modo dicionário
- Acrescentar uma propriedade leva o objeto de um formato ao próximo, por um caminho que o V8 lembra.
- `delete` anda contra esse caminho, e o V8 costuma desistir dele.
- O objeto passa ao modo dicionário: as propriedades vão para uma tabela hash só dele.
- A leitura continua funcionando, mas precisa procurar, e o motor deixa de dividir um layout para ele.
- Colocar a propriedade de volta não desfaz, por si só, a mudança.
- Para esvaziar um campo, atribua `null`: o nome fica e o objeto continua rápido.
- Quando o nome precisa sumir, crie um objeto novo sem ele, com um padrão rest.
- O `%HasFastProperties(o)`, só para testes, diz se o objeto ainda usa o layout rápido.
- Isso pesa em objetos lidos sem parar por código quente, não num objeto de ajustes lido uma vez.
- Veja a MDN, "delete".
```

```notes
4 = "Armazenamento lento."
8 = "Uma cópia, não uma remoção."
```

```panel
kind = "table"
title = "Como esvaziar um campo"
header = ["Você escreve", "O nome fica?"]
rows = [
  ["`o.x = null`", "sim"],
  ["`delete o.x`", "não"],
  ["`const { x, ...resto } = o`", "sim em `o`, não em `resto`"],
]
```

## apaga.js

```javascript
const pacote = { id: 1, peso: 4, nota: 0 };
console.log("rapido:", %HasFastProperties(pacote));

delete pacote.peso;
console.log("rapido depois do delete:", %HasFastProperties(pacote));
console.log(Object.keys(pacote));

pacote.peso = 4;
console.log("rapido depois de repor:", %HasFastProperties(pacote));
console.log(Object.keys(pacote));
```

```output
rapido: true
rapido depois do delete: false
[ 'id', 'nota' ]
rapido depois de repor: false
[ 'id', 'nota', 'peso' ]
```

```notes
4 = "O objeto sai do layout rápido."
10 = "O nome volta no fim da lista."
```

## mantem.js

```javascript
const caixa = { id: 1, nota: "fragil" };
caixa.nota = null;
console.log("rapido:", %HasFastProperties(caixa));
console.log("nota" in caixa, Object.keys(caixa).length);

const origem = { id: 2, nota: "vidro" };
const { nota, ...limpo } = origem;
console.log("copia rapida:", %HasFastProperties(limpo));
console.log("nota" in limpo, nota);
console.log("origem guarda:", "nota" in origem);
```

```output
rapido: true
true 2
copia rapida: true
false vidro
origem guarda: true
```

```notes
2 = "Vazio, mas continua lá."
7 = "Tudo menos a nota."
```

## armadilha_delete.js

{{quiz:c2-trap-1}}

## incidente_cache.log

{{quiz:c2-incident-1}}

# Inline caches

- Cada acesso a propriedade lembra formatos.
- Um formato só é o caso mais barato.
- Formatos demais fazem desistir.

## ideia.md

```md
# Inline caches
- Cada lugar do código que lê `item.preco` é um ponto de acesso próprio.
- Ali o V8 lembra quais formatos chegaram e onde `preco` estava em cada um. Essa memória é um inline cache.
- Um formato visto: monomórfico. A leitura é uma checagem de formato e um pulo até o lugar do valor.
- Alguns formatos: polimórfico. O motor testa um por um.
- Muitos formatos: megamórfico. O ponto deixa de lembrar e usa uma busca geral, mais lenta.
- O código otimizado se apoia nessas memórias, então um formato novo pode forçar uma desotimização.
- O conserto é em quem produz: criar objetos por uma só fábrica, com uma só ordem.
- Na fronteira, copie os dados de fora para o seu formato antes que o laço quente os leia.
- Não dá para imprimir o cache, mas dá para contar quantos formatos chegam a um ponto.
```

```notes
3 = "Por acesso, não por objeto."
9 = "Onde o conserto entra."
```

```panel
kind = "table"
title = "O que um ponto de acesso já viu"
header = ["Estado", "Formatos vistos"]
rows = [
  ["monomórfico", "um"],
  ["polimórfico", "alguns"],
  ["megamórfico", "muitos"],
]
```

## conta.js

```javascript
function contaFormatos(itens) {
  const vistos = [];
  for (const item of itens) {
    if (!vistos.some((outro) => %HaveSameMap(outro, item))) vistos.push(item);
  }
  return vistos.length;
}

const bilhete = (preco, assento) => ({ preco, assento });
const limpos = [bilhete(5, 1), bilhete(8, 2), bilhete(9, 3)];
const soltos = [{ preco: 5, assento: 1 }, { assento: 2, preco: 8 }, { preco: 9 }];

console.log("fabrica:", contaFormatos(limpos));
console.log("na mao:", contaFormatos(soltos));
```

```output
fabrica: 1
na mao: 3
```

```notes
4 = "Guarda uma amostra por formato."
9 = "Um só lugar decide a ordem."
11 = "Três formatos para uma ideia só."
```

## fronteira.js

```javascript
const lePreco = (bilhete) => bilhete.preco;

const chegando = [
  { preco: 5, assento: 1 },
  { assento: 2, preco: 8 },
];
const meus = chegando.map((b) => ({ preco: b.preco, assento: b.assento }));

console.log("cru:", %HaveSameMap(chegando[0], chegando[1]));
console.log("meu:", %HaveSameMap(meus[0], meus[1]));
console.log("total:", meus.reduce((soma, b) => soma + lePreco(b), 0));
```

```output
cru: false
meu: true
total: 13
```

```notes
1 = "Um ponto de acesso."
7 = "A sua ordem, venha como vier."
```

## incidente_formatos.log

{{quiz:c3-incident-1}}

# Tipos de elemento em arrays

- O array tem um tipo próprio.
- O tipo só fica mais geral.
- Buraco também conta.

## ideia.md

```md
# Tipos de elemento em arrays
- O V8 também acompanha o que um array guarda, para armazenar de forma compacta.
- Só inteiros pequenos: o tipo mais específico. Entrou um decimal, vira um array de doubles.
- Entrou um texto, ou um objeto, vira um array de qualquer coisa.
- Essas mudanças têm mão única. Tirar o valor estranho não traz o tipo antigo de volta.
- Um array sem falhas é compacto, packed. Com um índice faltando, é furado, holey.
- `new Array(3)` já nasce holey, e preencher todas as posições por índice o mantém assim.
- Ler um array holey exige uma checagem extra, porque a posição vazia leva a busca para outro lugar.
- Comece com `[]` e `push`, e deixe marcas como `"n/d"` fora de listas de números.
- Nativas como `%HasHoleyElements` e `%HasDoubleElements` dizem o tipo.
- Veja o blog do V8, "Elements kinds in V8".
```

```notes
5 = "Sem volta."
7 = "Já nasce furado."
```

```panel
kind = "flow"
title = "Os tipos só andam num sentido"
steps = ["inteiros pequenos", "doubles", "qualquer coisa"]
```

## tipos.js

```javascript
function tipo(lista) {
  if (%HasSmiElements(lista)) return "inteiros pequenos";
  if (%HasDoubleElements(lista)) return "doubles";
  if (%HasObjectElements(lista)) return "qualquer coisa";
  return "outro";
}

const cargas = [4, 8, 15];
console.log(tipo(cargas));
cargas.push(2.5);
console.log(tipo(cargas));
cargas.push("pesado");
console.log(tipo(cargas));
cargas.pop();
cargas.pop();
console.log(tipo(cargas), cargas);
```

```output
inteiros pequenos
doubles
qualquer coisa
qualquer coisa [ 4, 8, 15 ]
```

```notes
2 = "Smi é um inteiro pequeno."
16 = "Só inteiros de novo, tipo igual ao anterior."
```

## buracos.js

```javascript
const forma = (lista) => (%HasHoleyElements(lista) ? "holey" : "packed");

const montado = [];
for (let i = 0; i < 3; i++) montado.push(i);
console.log("com push:", forma(montado));

const pronto = new Array(3);
pronto[0] = 1;
pronto[1] = 2;
pronto[2] = 3;
console.log("pre-dimensionado:", forma(pronto));

montado[6] = 9;
console.log("depois do salto:", forma(montado), montado.length);
```

```output
com push: packed
pre-dimensionado: holey
depois do salto: holey 7
```

```notes
4 = "Cresce sem falhas."
10 = "Cheio agora, ainda marcado como holey."
13 = "Faltam os índices 3 a 5."
```

## armadilha_buracos.js

{{quiz:c4-trap-1}}

## incidente_leituras.log

{{quiz:c4-incident-1}}

# Extra: campos no construtor

- Uma classe não é um formato.
- Campo condicional divide formatos.
- Atribua tudo, sempre.

## ideia.md

```md
# Extra: campos no construtor
- Uma classe não promete um formato só: ele segue as atribuições que de fato rodam.
- Um `if` que cria uma propriedade gera duas famílias de objetos na mesma classe.
- Um método que cria uma propriedade depois divide de novo.
- A regra simples: o construtor atribui todos os campos, em uma ordem, com `null` para "ainda não".
- Declarar campos na classe faz isso por você, porque roda em todo objeto novo.
- Não torça código frio por isso. Meça primeiro, depois arrume os objetos do caminho quente.
```

```notes
2 = "O que roda decide."
5 = "A regra simples."
```

```panel
kind = "flow"
title = "Um construtor que mantém um formato"
steps = ["listar todos os campos", "atribuir cada um", "usar `null` no desconhecido", "mudar valores depois, não nomes"]
```

## opcional.js

```javascript
class Engradado {
  constructor(id, rotulo) {
    this.id = id;
    if (rotulo !== undefined) this.rotulo = rotulo;
  }
}

class Arca {
  constructor(id, rotulo = null) {
    this.id = id;
    this.rotulo = rotulo;
  }
}

console.log("Engradado:", %HaveSameMap(new Engradado(1, "a"), new Engradado(2)));
console.log("Arca:", %HaveSameMap(new Arca(1, "a"), new Arca(2)));
```

```output
Engradado: false
Arca: true
```

```notes
4 = "Às vezes existe, às vezes não."
9 = "O padrão cobre a falta."
```

## campos.js

```javascript
class Barco {
  nome = "";
  tripulacao = 0;
  carga = null;
}

const rebocador = new Barco();
const balsa = new Barco();
balsa.carga = "sal";

console.log("mesmo formato:", %HaveSameMap(rebocador, balsa));
console.log(Object.keys(rebocador));
```

```output
mesmo formato: true
[ 'nome', 'tripulacao', 'carga' ]
```

```notes
2 = "Declarado uma vez, definido em todo barco."
9 = "Valor novo, não propriedade nova."
```
