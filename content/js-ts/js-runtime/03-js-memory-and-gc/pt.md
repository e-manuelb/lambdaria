+++
title = "Memória e coleta de lixo"
npc = "Mestre Teodoro Balde"
hello = [
  "Cuidado com o balde. Tudo o que você despeja fica até ninguém mais conseguir alcançar.",
  "O coletor varre de graça, mas nunca adivinha o que você queria jogar fora.",
]
after = "Balde leve. Ponha limite no que cresce, retire o que registrou, prenda o dado extra ao dono e feche as coisas você mesmo."

[techniques.cap-every-cache-size]
name = "Limite todo cache"
desc = "Uma coleção alimentada por entrada de fora ganha um tamanho máximo e uma regra para qual entrada sai."

[techniques.release-listeners-and-timers]
name = "Retire o que você registra"
desc = "O que se inscreve num objeto de vida mais longa, como um ouvinte ou um intervalo, é removido quando o dono acaba."

[techniques.weakmap-for-object-metadata]
name = "Prenda o dado extra ao objeto"
desc = "Dado sobre um objeto vai num `WeakMap` com esse objeto como chave, para poder sair quando ele sair."

[techniques.dispose-explicitly-not-by-finalizer]
name = "Feche com as próprias mãos"
desc = "Arquivos, travas e escritas em espera são liberados por um passo explícito no seu código. O finalizador é só uma rede de segurança."
+++

# O heap e suas gerações

- Os objetos moram no heap.
- O que se alcança fica.
- A maioria dos objetos morre cedo.

## ideia.md

```md
# O heap e suas gerações
- O heap é a memória em que o V8 guarda objetos, arrays, funções e a maioria das strings.
- O coletor parte das raízes (o código em execução, variáveis de módulo, o objeto global) e segue cada referência. O que ele acha é mantido.
- O que ele não consegue achar pode ser liberado, seja qual for o formato ou o tamanho.
- Objetos novos vão para a geração jovem, um espaço pequeno, coletado com frequência e rapidez.
- Um objeto que sobrevive a algumas dessas coletas vai para a geração velha, coletada com menos frequência e mais cara.
- Orinoco é o nome do trabalho do coletor do V8: boa parte roda em paralelo ou ao lado do seu programa, para as pausas serem curtas.
- Veja a MDN, "Memory management".
```

```notes
2 = "Não é o mesmo lugar dos números locais de uma chamada em curso."
3 = "As raízes são os pontos de partida."
5 = "Barata de limpar, porque pouco sobrevive."
6 = "Os sobreviventes são promovidos."
```

## alcance.ts

```typescript
type No = { id: string; refs: No[] };
const no = (id: string): No => ({ id, refs: [] });
const app = no("app");
const menu = no("menu");
const prato = no("prato");
const rascunho = no("rascunho");
app.refs.push(menu);
menu.refs.push(prato);
rascunho.refs.push(prato);

function alcancaveis(raizes: No[]): string[] {
  const vistos = new Set<No>();
  const fila = [...raizes];
  while (fila.length > 0) {
    const atual = fila.pop()!;
    if (vistos.has(atual)) continue;
    vistos.add(atual);
    fila.push(...atual.refs);
  }
  return [...vistos].map((n) => n.id).sort();
}

console.log(alcancaveis([app]));
menu.refs.length = 0;
console.log(alcancaveis([app]));
console.log(alcancaveis([app, rascunho]));
```

```output
[ 'app', 'menu', 'prato' ]
[ 'app', 'menu' ]
[ 'app', 'menu', 'prato', 'rascunho' ]
```

```notes
1 = "O tipo é apagado. Os objetos e o percurso são de execução."
17 = "Um objeto visitado não é percorrido duas vezes."
23 = "`rascunho` aponta para `prato`, mas nada aponta para `rascunho`."
26 = "Com `rascunho` como raiz, `prato` é achado de novo."
```

## geracoes.ts

```typescript
type Item = { nome: string; idade: number; util: number };
const itens: Item[] = [
  { nome: "temp", idade: 0, util: 0 },
  { nome: "resposta", idade: 0, util: 1 },
  { nome: "config", idade: 0, util: 9 },
];
let jovem = [...itens];
const velha: string[] = [];

for (let rodada = 1; rodada <= 3; rodada++) {
  jovem = jovem.filter((item) => item.util >= rodada);
  for (const item of jovem) item.idade += 1;
  velha.push(...jovem.filter((i) => i.idade === 2).map((i) => i.nome));
  jovem = jovem.filter((i) => i.idade < 2);
  console.log(rodada, jovem.map((i) => i.nome), velha);
}
```

```output
1 [ 'resposta', 'config' ] []
2 [] [ 'config' ]
3 [] [ 'config' ]
```

```notes
1 = "Um modelo em TypeScript puro, não o V8. `util` é por quanto tempo o programa ainda usa."
11 = "Objetos mortos simplesmente não são levados adiante."
13 = "Duas sobrevivências e ele é promovido."
```

# Vazamentos comuns

- Vazamento é dado que você não quer mais, mas ainda alcança.
- Conte o que você guarda.
- Retire o que registrar.

## ideia.md

```md
# Vazamentos comuns
- Uma linguagem com coletor também vaza: o coletor só libera o que é inalcançável.
- Um `Map` usado como cache cresce a cada chave nova, a menos que algo remova entradas.
- Um `Map` lembra a ordem de inserção, então a primeira chave é a entrada mais antiga.
- Uma closure mantém as variáveis que usa enquanto a própria função for mantida.
- `emitter.on` guarda a sua função dentro do emissor. `emitter.off` retira a função que você passar, uma cópia por chamada.
- `setInterval` mantém o callback, e tudo o que ele capturou, até o `clearInterval`.
- Observe contagens, não megabytes: `map.size`, `listenerCount`, o número de timers ativos.
- O Rust do Lambdaria faz o mesmo com os baldes do chat em `crates/server/src/limit.rs`: um balde cheio de novo é descartado.
```

```notes
3 = "Crescimento sem saída."
6 = "O emissor guarda a sua função, e a função guarda os dados dela."
8 = "Um número que dá para pôr num teste."
```

## limitado.ts

```typescript
class Recentes<V> {
  private itens = new Map<string, V>();
  private readonly limite: number;
  constructor(limite: number) {
    this.limite = limite;
  }
  guardar(chave: string, valor: V): void {
    this.itens.delete(chave);
    this.itens.set(chave, valor);
    if (this.itens.size > this.limite) {
      const antiga = this.itens.keys().next().value!;
      this.itens.delete(antiga);
    }
  }
  chaves(): string[] {
    return [...this.itens.keys()];
  }
}

const visitas = new Recentes<number>(2);
visitas.guardar("inicio", 1);
visitas.guardar("ajuda", 2);
visitas.guardar("inicio", 3);
visitas.guardar("sacola", 4);
console.log(visitas.chaves());
```

```output
[ 'inicio', 'sacola' ]
```

```notes
3 = "Um campo comum: propriedades de parâmetro não são TypeScript apagável."
8 = "Apagar antes manda uma chave conhecida para o fim."
10 = "O limite."
11 = "Primeira chave, entrada mais antiga."
```

## relogios.ts

```typescript
const timers = () =>
  process.getActiveResourcesInfo().filter((r) => r === "Timeout").length;

function vigiar(nome: string): () => void {
  const amostras: string[] = [];
  const id = setInterval(() => amostras.push(nome), 1_000);
  return () => clearInterval(id);
}

console.log("antes", timers());
const pararUm = vigiar("norte");
const pararDois = vigiar("sul");
console.log("vigiando", timers());
pararUm();
console.log("um parado", timers());
pararDois();
console.log("todos parados", timers());
```

```output
antes 0
vigiando 2
um parado 1
todos parados 0
```

```notes
2 = "Conta os timers ainda vivos."
6 = "O callback mantém `amostras` vivo."
7 = "Devolva o jeito de desfazer."
```

## armadilha_placar.ts

{{quiz:c2-trap-1}}

## incidente_ouvintes.log

{{quiz:c2-incident-1}}

# Referências fracas e finalizadores

- `WeakRef` não mantém o alvo vivo.
- Um finalizador pode rodar tarde, ou nunca.
- A limpeza é sua.

## ideia.md

```md
# Referências fracas e finalizadores
- `new WeakRef(objeto)` segura um objeto sem mantê-lo vivo. `deref()` devolve o objeto, ou `undefined` depois que ele foi coletado.
- O alvo dura pelo menos o resto do turno atual do event loop, então um `WeakRef` recente nunca some debaixo dos seus pés.
- O `FinalizationRegistry` chama você algum tempo depois que um objeto registrado é coletado. Sem data, e ao sair pode não chamar.
- Então um finalizador não pode ser a única coisa que salva dados ou solta uma trava.
- Libere com `try` e `finally`, ou declare o recurso com `using`: o método `[Symbol.dispose]()` roda quando o bloco termina.
- Os exemplos forçam uma coleta com `--expose-gc` e `global.gc()`. É ferramenta de demonstração, não de produção.
- Um `WeakMap` guarda dados extras sob um objeto sem manter esse objeto vivo. As chaves precisam ser objetos.
- Veja a MDN, "WeakRef" e "FinalizationRegistry".
```

```notes
3 = "Estável durante o turno todo."
4 = "Uma chamada de cortesia, não uma promessa."
6 = "Roda em toda saída, erros também."
```

## referencia_fraca.ts

```typescript
import { setImmediate as proximoTurno } from "node:timers/promises";

let relatorio: { linhas: number } | null = { linhas: 40 };
const ref = new WeakRef(relatorio);

global.gc!();
console.log("mesmo turno:", ref.deref()?.linhas);

relatorio = null;
await proximoTurno();
global.gc!();
console.log("turno depois:", ref.deref());
```

```output
mesmo turno: 40
turno depois: undefined
```

```notes
4 = "Não mantém o objeto."
6 = "`--expose-gc` fornece o `gc`. O `!` é apagado."
9 = "A última referência forte vai embora."
12 = "Nada mais o alcançava."
```

## descarte.ts

```typescript
const registro: string[] = [];

class Diario {
  private linhas: string[] = [];
  escrever(linha: string): void {
    this.linhas.push(linha);
  }
  [Symbol.dispose](): void {
    registro.push(`gravou ${this.linhas.length}`);
  }
}

function salvar(falhar: boolean): void {
  using diario = new Diario();
  diario.escrever("aberto");
  if (falhar) throw new Error("disco cheio");
  diario.escrever("fechado");
}

salvar(false);
try {
  salvar(true);
} catch (erro) {
  registro.push((erro as Error).message);
}
console.log(registro);
```

```output
[ 'gravou 2', 'gravou 1', 'disco cheio' ]
```

```notes
8 = "Chamado pelo `using`, no fim do bloco."
14 = "A liberação fica presa ao escopo, não ao coletor."
16 = "Mesmo este caminho grava antes."
24 = "`as Error` é só tipo."
```

## incidente_exportacao.log

{{quiz:c3-incident-1}}

# Olhando o heap

- Conte os objetos vivos.
- Compare dois momentos.
- Um limite maior só compra tempo.

## ideia.md

```md
# Olhando o heap
- Um heap snapshot lista cada objeto vivo e quem o referencia. O Chrome DevTools abre o arquivo.
- Tire um, deixe o programa trabalhar, tire outro: o que cresceu entre os dois é o suspeito.
- `v8.writeHeapSnapshot()` grava um a partir do código. Ele pausa o programa, então use com cuidado.
- `--heapsnapshot-near-heap-limit=1` grava um quando o heap está para acabar.
- `--max-old-space-size=N` define o limite da geração velha em megabytes. Um limite maior dá mais folga, não menos crescimento.
- Quando ele se esgota, o Node para com `JavaScript heap out of memory`. Nenhum `try` pega isso.
- `v8.queryObjects(Classe, { format: "count" })` faz uma coleta completa e conta os sobreviventes. Ainda é experimental.
```

```notes
3 = "Dois pontos fazem uma tendência."
5 = "Um arquivo para depois da queda."
8 = "Uma contagem confiável, para testes e depuração."
```

## censo.ts

```typescript
import { queryObjects } from "node:v8";

class Senha {
  readonly id: number;
  constructor(id: number) {
    this.id = id;
  }
}

const abertas = new Map<number, Senha>();
const vivas = () => queryObjects(Senha, { format: "count" });

for (let id = 1; id <= 6; id++) abertas.set(id, new Senha(id));
new Senha(99);
console.log("depois de abrir:", vivas());

for (const id of [1, 2, 3, 4]) abertas.delete(id);
console.log("depois de fechar:", vivas());
```

```output
depois de abrir: 6
depois de fechar: 2
```

```notes
11 = "Só contam os sobreviventes de uma coleta completa."
14 = "Nada guarda esta, então ela não entra na conta."
17 = "Tirar do mapa libera a senha."
```

## tendencia.ts

```typescript
import { queryObjects } from "node:v8";

class Rascunho {}
const historico: Rascunho[] = [];

function editar(): void {
  const rascunho = new Rascunho();
  historico.push(rascunho);
}

for (let rodada = 1; rodada <= 3; rodada++) {
  for (let i = 0; i < 100; i++) editar();
  const vivos = queryObjects(Rascunho, { format: "count" });
  console.log("rodada", rodada, "rascunhos vivos", vivos);
}
```

```output
rodada 1 rascunhos vivos 100
rodada 2 rascunhos vivos 200
rodada 3 rascunhos vivos 300
```

```notes
8 = "Toda edição é lembrada para sempre."
13 = "Uma contagem que só sobe aponta um vazamento."
```

## comandos.sh

```bash
set -e
# heap menor, para o vazamento falhar mais cedo nos testes
node --max-old-space-size=256 servidor.ts
# guarda um snapshot quando o heap está quase cheio
node --heapsnapshot-near-heap-limit=1 servidor.ts
```

```notes
3 = "Em megabytes."
5 = "No máximo um arquivo."
```

## incidente_heap.log

{{quiz:c4-incident-1}}

# Extra: buffers e memória fora do heap

- Os bytes de um `Buffer` ficam fora do heap do V8.
- O limite do heap não os conta.
- Um pedaço compartilha memória.

## ideia.md

```md
# Extra: buffers e memória fora do heap
- Um `Buffer` é um objeto pequeno no heap que aponta para bytes guardados fora dele.
- `process.memoryUsage()` os informa como `arrayBuffers` e `external`, separados de `heapUsed`.
- Então um processo pode ficar grande com o heap calmo, e `--max-old-space-size` não limita esses bytes.
- `buf.subarray(inicio, fim)` não copia: é uma janela sobre a mesma memória.
- Enquanto a janela vive, toda a memória por trás dela continua viva.
- `Buffer.from(janela)` copia só os bytes da janela para uma memória nova.
- Veja a documentação do Node.js, "Buffer".
```

```notes
3 = "Olhe os dois números."
5 = "Rápido, e fácil de esquecer."
7 = "Uma cópia deixa a grande ir embora."
```

## fora.ts

```typescript
const heapAntes = process.memoryUsage().heapUsed;
const foraAntes = process.memoryUsage().arrayBuffers;

const quadros = Buffer.alloc(20_000_000);

const depois = process.memoryUsage();
console.log(depois.arrayBuffers - foraAntes >= quadros.length);
console.log(depois.heapUsed - heapAntes < 5_000_000);
```

```output
true
true
```

```notes
4 = "Vinte milhões de bytes."
7 = "Eles aparecem fora do heap."
8 = "O heap quase não se mexeu. Nenhuma medida é impressa."
```

## janela.ts

```typescript
const envio = Buffer.alloc(1_000_000, "a");

const janela = envio.subarray(0, 3);
const copia = Buffer.from(janela);
envio[0] = "z".charCodeAt(0);

console.log(janela.toString(), copia.toString());
console.log(janela.buffer === envio.buffer, copia.buffer === envio.buffer);
```

```output
zaa aaa
true false
```

```notes
3 = "Mesma memória de `envio`."
4 = "Memória nova, três bytes de dados."
7 = "A janela vê a mudança. A cópia não."
```
