+++
title = "Funções e closures"
npc = "Mestre Tiago Fechadura"
hello = [
  "Entre e feche a porta. Uma função é uma salinha com o próprio ar.",
  "Hoje a gente aprende as três formas de escrever uma, quando um nome existe, o que uma função lembra e quem é o `this`.",
]
after = "Muito bem. Dê a cada volta do laço o seu próprio nome, guarde o `this` com uma seta ou com `bind`, e declare antes de usar."

[techniques.fresh-binding-per-iteration]
name = "Um nome novo a cada volta"
desc = "Declare a variável do laço com `let`, para que cada closure criada no laço guarde o seu valor. Com `var` todas dividem um só nome e enxergam o último valor."

[techniques.keep-this-with-arrow-or-bind]
name = "Guardar o `this` com seta ou `bind`"
desc = "Um método tirado do seu objeto perde o `this`. Embrulhe a chamada numa função de seta, ou use `obj.metodo.bind(obj)`, antes de repassá-lo."

[techniques.declare-before-use]
name = "Declarar antes de usar"
desc = "Um nome de `const`, `let` ou `class` não pode ser lido antes de a sua linha rodar. Ponha as declarações primeiro e evite que o código de partida chame o que ainda não foi montado."
+++

# Três formas de escrever uma função

- Uma declaração, uma expressão de função e uma função de seta criam uma função.
- Um valor padrão preenche o argumento que faltou, e `...resto` junta os que sobraram.
- O spread `...lista` transforma uma lista em argumentos separados.

## ideia.md

```md
# Três formas de escrever uma função
- Uma declaração começa com `function nome(...)`. Uma expressão de função é uma função guardada num nome. Uma função de seta é `(x) => x * 2`.
- Uma seta curta devolve a sua única expressão. Com chaves, é preciso escrever `return`.
- Uma chamada com argumentos de menos deixa os parâmetros que faltam como `undefined`.
- `function f(x = 5)` usa 5 quando `x` falta ou é `undefined`. O padrão é calculado de novo a cada chamada.
- `...resto` nos parâmetros junta os argumentos extras num array de verdade.
- `...lista` numa chamada espalha um array em argumentos separados.
- O `tools/dev/chat-bot.mjs` do Lambdaria é um arquivo JavaScript com um auxiliar de seta de uma linha, o `pause`.
- Veja a MDN, "Functions" e "Arrow function expressions".
```

```notes
2 = "Três formatos, e a seta é o mais curto."
3 = "Sem chaves, o valor da expressão é o resultado."
4 = "Um argumento que falta não é erro, só `undefined`."
5 = "Um padrão não é um fallback com `||`: ele só preenche o que faltou."
```

## forma.js

```javascript
function area(larg, alt) {
  return larg * alt;
}
const perimetro = function (larg, alt) {
  return 2 * (larg + alt);
};
const dobro = (n) => n * 2;
console.log(area(3, 4), perimetro(3, 4), dobro(5));
console.log(area.name, perimetro.name, dobro.name);
console.log(area(3));
```

```output
12 14 10
area perimetro dobro
NaN
```

```notes
1 = "Uma declaração: o nome existe no escopo inteiro."
4 = "Uma expressão de função, guardada numa `const`."
7 = "Uma seta sem chaves devolve `n * 2` sozinha."
10 = "`alt` não foi dado, então `3 * undefined` é `NaN`, e nenhum erro é lançado."
```

## parametros.js

```javascript
function saudar(nome, saudacao = "Ola") {
  return `${saudacao}, ${nome}`;
}
function somar(primeiro, ...resto) {
  let soma = primeiro;
  for (const n of resto) {
    soma += n;
  }
  return soma;
}
const numeros = [4, 5, 6];
console.log(saudar("Ada"));
console.log(saudar("Bo", "Oi"));
console.log(somar(1, 2, 3));
console.log(somar(...numeros));
console.log(Math.max(...numeros, 9));
```

```output
Ola, Ada
Oi, Bo
6
15
9
```

```notes
1 = "`saudacao` tem um padrão, então o segundo argumento pode ficar de fora."
4 = "`resto` é um array com todos os argumentos depois de `primeiro`."
12 = "A chamada deixa `saudacao` de fora e recebe o padrão."
15 = "`...numeros` espalha o array em três argumentos."
```

## incidente_padroes.log

{{quiz:c1-incident-1}}

# Içamento e a zona morta

- Uma declaração de função pode ser chamada acima da sua linha.
- Um nome `var` existe cedo, mas vale `undefined` até a sua linha rodar.
- Um nome `let` ou `const` não pode ser lido antes da sua linha: esse intervalo é a zona morta temporal.

## ideia.md

```md
# Içamento e a zona morta
- Antes de rodar um escopo, o JavaScript prepara os nomes dele. Isso se chama içamento (hoisting).
- Uma declaração de função fica pronta inteira, então você pode chamá-la acima da sua linha.
- Um nome `var` existe desde o começo com o valor `undefined`, até a sua linha atribuir algo.
- Um nome `let` ou `const` também existe, mas lê-lo antes da sua linha lança `ReferenceError`. Esse intervalo é a zona morta temporal.
- O que importa é quando o código roda, não onde ele está: uma função pode ler uma `const` declarada mais abaixo, se for chamada depois dessa linha.
- Prefira `const` e `let`, e declare os nomes no topo do escopo.
- Veja a MDN, "Hoisting" e "let".
```

```notes
2 = "Içamento é sobre os nomes serem conhecidos cedo, não sobre o código se mover."
4 = "`var` dá `undefined`, o que esconde o erro."
5 = "`let` e `const` falham com barulho, o que é melhor."
6 = "O momento da chamada decide, não a ordem das linhas."
```

## icamento.js

```javascript
console.log(dobrar(4));
function dobrar(n) {
  return n * 2;
}
console.log(typeof depois);
var depois = 1;
console.log(typeof depois);
```

```output
8
undefined
number
```

```notes
1 = "Permitido: a declaração abaixo fica pronta antes de esta linha rodar."
5 = "`depois` existe, mas ainda é `undefined`."
7 = "Depois da atribuição, é um número."
```

## zona_morta.js

```javascript
function mostrar() {
  console.log(limite);
}
const limite = 3;
mostrar();
console.log(custo);
const custo = 5;
```

```output
3
zona_morta.js:6
console.log(custo);
            ^

ReferenceError: Cannot access 'custo' before initialization
    at zona_morta.js:6:13
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
2 = "Tudo bem: `mostrar` roda na linha 5, depois de `limite` receber o valor."
6 = "Esta leitura vem antes da linha 7, então falha com `ReferenceError`."
7 = "Esta declaração é o que torna `custo` ilegível na linha acima."
```

## incidente_partida.log

{{quiz:c2-incident-1}}

# Closures

- Uma função lembra os nomes ao redor do lugar onde foi escrita.
- Cada chamada de uma fábrica cria um conjunto novo de nomes privados.
- Um `let` no cabeçalho do `for` dá a cada volta o seu nome. Um `var` não.

## ideia.md

```md
# Closures
- Uma função mantém acesso aos nomes do escopo onde foi escrita, mesmo depois que esse escopo terminou. Isso é uma closure.
- Uma função que cria e devolve outra função é uma fábrica. Cada chamada dela cria um conjunto novo de nomes.
- Esses nomes são privados: só a função devolvida consegue alterá-los.
- Uma closure guarda o nome, não uma cópia do valor, então enxerga mudanças posteriores.
- `for (let i ...)` cria um `i` novo a cada volta. `for (var i ...)` cria um só `i` para a função inteira.
- Por isso, closures criadas num laço com `var` enxergam todas o último valor. Use `let`.
- Veja a MDN, "Closures".
```

```notes
2 = "`contagem` não é global. Ela vive enquanto alguma função conseguir alcançá-la."
3 = "Uma nova chamada da fábrica significa uma nova `contagem`."
5 = "O nome é compartilhado, então uma mudança posterior fica visível."
6 = "Um só `i` com `var`: todas as closures o leem depois do laço."
```

## contador.js

```javascript
function criarContador(inicio) {
  let contagem = inicio;
  return () => {
    contagem += 1;
    return contagem;
  };
}
const a = criarContador(0);
const b = criarContador(10);
console.log(a(), a(), b());
console.log(a());
```

```output
1 2 11
3
```

```notes
2 = "`contagem` pertence a esta chamada de `criarContador`."
4 = "A seta altera `contagem` depois de `criarContador` ter retornado."
9 = "`b` tem a sua própria `contagem`, que começa em 10."
```

## lacos.js

```javascript
const comVar = [];
for (var i = 0; i < 3; i++) {
  comVar.push(() => i);
}
const comLet = [];
for (let j = 0; j < 3; j++) {
  comLet.push(() => j);
}
console.log(comVar[0](), comVar[1](), comVar[2]());
console.log(comLet[0](), comLet[1](), comLet[2]());
```

```output
3 3 3
0 1 2
```

```notes
2 = "Um só `i` para o laço inteiro, e ele termina em 3."
6 = "Um `j` novo a cada volta."
9 = "As três setas leem o mesmo `i`."
10 = "Cada seta guardou o seu `j`."
```

## incidente_tratadores.log

{{quiz:c3-incident-1}}

# O que é `this`?

- Em `obj.metodo()`, o `this` é `obj`.
- Um método tirado do seu objeto perde o `this`.
- Uma seta não tem `this` próprio, e o `bind` fixa o `this` de vez.

## ideia.md

```md
# O que é `this`?
- O `this` é decidido por como a função é chamada, não por onde ela foi escrita.
- Em `obj.metodo()`, o `this` é o objeto antes do ponto.
- `const f = obj.metodo; f()` não tem objeto antes do ponto. Num módulo, o `this` fica `undefined`.
- É o que acontece quando um método é passado como callback ou guardado para ser chamado depois.
- Uma função de seta não tem `this` próprio. Ela usa o `this` do código ao redor.
- `obj.metodo.bind(obj)` devolve uma função nova cujo `this` é sempre `obj`.
- Conserte um `this` perdido com um embrulho de seta ou com `bind`, sem adivinhar.
- Veja a MDN, "this".
```

```notes
2 = "Quem decide é o ponto de chamada."
4 = "O ponto sumiu, então não há objeto."
6 = "Use uma seta dentro de um método para guardar o `this` do método."
7 = "`bind` é uma função nova: a antiga não muda."
```

## seta_this.js

```javascript
const equipe = {
  nome: "equipe da noite",
  membros: ["Ada", "Bo"],
  listar() {
    this.membros.forEach((m) => {
      console.log(`${this.nome}: ${m}`);
    });
  },
};
equipe.listar();
const copia = equipe.listar;
const fixa = copia.bind(equipe);
fixa();
```

```output
equipe da noite: Ada
equipe da noite: Bo
equipe da noite: Ada
equipe da noite: Bo
```

```notes
5 = "`forEach` recebe uma função e a chama uma vez para cada item."
6 = "A seta não tem `this` próprio, então usa o de `listar`."
12 = "`bind` cria uma função que sempre usa `equipe`."
13 = "`fixa` funciona mesmo chamada sem um ponto."
```

## solto.js

```javascript
const lampada = {
  rotulo: "lampada",
  descrever() {
    return `isto e a ${this.rotulo}`;
  },
};
console.log(lampada.descrever());
const solta = lampada.descrever;
console.log(solta());
```

```output
isto e a lampada
solto.js:4
    return `isto e a ${this.rotulo}`;
                            ^

TypeError: Cannot read properties of undefined (reading 'rotulo')
    at descrever (solto.js:4:29)
    at solto.js:9:13
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
4 = "`this.rotulo` precisa que o `this` seja `lampada`."
8 = "`solta` é a mesma função, sem objeto antes da chamada."
9 = "A chamada não tem ponto, então o `this` é `undefined` e ler `rotulo` falha."
```

## armadilha_callback.js

{{quiz:c4-trap-1}}

## incidente_this.log

{{quiz:c4-incident-1}}

# Extra: funções que recebem e devolvem funções

- Uma função é um valor, então dá para passá-la e devolvê-la.
- Uma função que recebe ou devolve uma função é de ordem superior.
- Uma closure faz a função devolvida lembrar da sua preparação.

## ideia.md

```md
# Funções que recebem e devolvem funções
- Uma função é um valor: guarde, passe como argumento, devolva.
- Uma função que recebe uma função, ou devolve uma, é de ordem superior.
- Passe uma função para dizer o que fazer, e deixe a outra função decidir quando e quantas vezes.
- Devolva uma função para fixar algumas escolhas antes: `comPrefixo("aviso")` dá uma função que sempre usa esse prefixo.
- A função devolvida lembra das escolhas por uma closure.
- Um embrulho como `umaVez` junta as duas coisas: recebe uma função e devolve uma nova que a vigia.
- `(...args)` e `fn(...args)` repassam qualquer número de argumentos sem mudar nada.
- Veja a MDN, "Functions".
```

```notes
4 = "Quem chama dá a ação. O auxiliar dá o laço."
5 = "O prefixo é definido uma vez e guardado pela closure."
7 = "O embrulho é o mesmo padrão: recebe uma função, devolve uma função."
8 = "Resto na entrada, spread na saída: o embrulho não liga para quantos argumentos há."
```

## auxiliares.js

```javascript
function comPrefixo(prefixo) {
  return (msg) => `[${prefixo}] ${msg}`;
}
function repetir(vezes, acao) {
  for (let i = 0; i < vezes; i++) {
    acao(i);
  }
}
const aviso = comPrefixo("aviso");
repetir(2, (i) => console.log(aviso(`tentativa ${i + 1}`)));
```

```output
[aviso] tentativa 1
[aviso] tentativa 2
```

```notes
1 = "Uma fábrica: devolve uma função."
4 = "`repetir` recebe uma função e decide quantas vezes chamá-la."
10 = "A seta é a ação. `aviso` já conhece o seu prefixo."
```

## uma_vez.js

```javascript
function umaVez(fn) {
  let feito = false;
  let resultado;
  return (...args) => {
    if (!feito) {
      resultado = fn(...args);
      feito = true;
    }
    return resultado;
  };
}
const iniciar = umaVez((nome) => {
  console.log("iniciar", nome);
  return nome.length;
});
console.log(iniciar("bd"));
console.log(iniciar("cache"));
```

```output
iniciar bd
2
2
```

```notes
2 = "`feito` e `resultado` são privados da função devolvida."
4 = "Resto na entrada, spread na saída: qualquer número de argumentos passa."
5 = "Só a primeira chamada roda `fn`."
9 = "Toda chamada seguinte devolve o resultado guardado."
17 = "A segunda chamada não imprime `iniciar` e devolve o primeiro resultado."
```
