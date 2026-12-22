+++
title = "O navegador e as APIs da Web compartilhadas"
npc = "Mestra Celeste Vidraça"
hello = [
  "Duas janelas para a mesma linguagem: o navegador desenha a página, o Node responde a um soquete.",
  "Hoje você aprende quais ferramentas existem dos dois lados do vidro e quais só de um.",
]
after = "Vidro limpo. Pergunte em qual runtime você está antes de chamar uma API e deixe o trabalho lento longe da única thread."

[techniques.check-which-runtime-has-the-api]
name = "Confira qual runtime tem a API"
desc = "`window` e `document` são do navegador. Código que também roda no servidor não pode tocar neles ao ser carregado."

[techniques.delegate-events-to-a-parent]
name = "Delegue eventos ao elemento pai"
desc = "Um ouvinte no contêiner atende os filhos, os atuais e os futuros, olhando onde o evento começou."

[techniques.use-the-async-api-for-slow-work]
name = "Use a API assíncrona no trabalho lento"
desc = "Uma chamada terminada em `Sync` prende a única thread do JavaScript. A forma com promessa ou callback deixa o resto rodar."
+++

# O laço do navegador e a tela

- Uma thread roda scripts e desenha.
- Tarefas, microtarefas e um quadro.
- Trabalho longo trava a página.

## ideia.md

```md
# O laço do navegador e a tela
- O JavaScript de uma página roda numa só thread, a mesma que trata cliques e desenha a tela.
- O laço pega uma tarefa (um clique, um temporizador), executa até o fim e esvazia a fila de microtarefas (reações de promessas).
- Entre tarefas o navegador pode renderizar: recalcular estilos, calcular o layout (posições e tamanhos) e pintar os pixels.
- `requestAnimationFrame(fn)` pede que `fn` rode logo antes do próximo quadro, por isso serve para animação.
- Uma tarefa longa demais atrasa cliques e quadros. Divida o trabalho ou leve-o para um Web Worker.
- Uma microtarefa que sempre agenda outra nunca deixa o laço chegar à renderização.
- Estes exemplos precisam de uma página, por isso não são executados aqui. Veja a MDN, "Window: requestAnimationFrame() method".
```

```notes
2 = "Uma única thread."
4 = "Layout antes de pintar."
```

## quadro.js

```javascript
const caixa = document.querySelector("#caixa");
let x = 0;

function passo() {
  x += 4;
  caixa.style.transform = `translateX(${x}px)`;
  if (x < 200) requestAnimationFrame(passo);
}

requestAnimationFrame(passo);
```

```notes
7 = "Peça o próximo quadro."
```

## fatias.js

```javascript
const linhas = carregarLinhas();

function pintarFatia(inicio) {
  const fim = Math.min(inicio + 500, linhas.length);
  for (let i = inicio; i < fim; i++) pintarLinha(linhas[i]);
  if (fim < linhas.length) setTimeout(() => pintarFatia(fim), 0);
}

pintarFatia(0);
```

```notes
7 = "Cede a vez entre fatias."
```

# O DOM e os eventos

- A página é uma árvore de nós.
- Eventos sobem por ela.
- Um pai atende muitos filhos.

## ideia.md

```md
# O DOM e os eventos
- O DOM é a árvore de objetos que o navegador monta a partir do HTML. Scripts leem e mudam essa árvore.
- `document.querySelector(css)` acha o primeiro elemento que casa. `createElement` e `append` criam e anexam outros.
- `addEventListener(tipo, funcao)` registra uma função para um evento, sem apagar as outras.
- A maioria dos eventos borbulha: depois do alvo, passa pelo pai, pelo avô e assim até o documento.
- `event.target` é onde começou. `event.currentTarget` é o elemento cujo ouvinte está rodando.
- `closest(css)` sobe de um elemento até o ancestral mais próximo que casa, contando ele mesmo.
- `preventDefault()` cancela a ação do próprio navegador, como enviar um formulário. Não para o borbulhar.
- `textContent` insere texto como texto. `innerHTML` interpreta como marcação, o que é perigoso com dados do usuário.
```

```notes
5 = "Eles sobem."
9 = "Nunca com texto do usuário."
```

## montar.js

```javascript
const lista = document.querySelector("#tarefas");

for (const titulo of ["regar plantas", "alimentar gato"]) {
  const item = document.createElement("li");
  item.textContent = titulo;
  item.dataset.titulo = titulo;
  lista.append(item);
}
```

```notes
6 = "Texto, não marcação."
```

## delegar.js

```javascript
const lista = document.querySelector("#tarefas");

lista.addEventListener("click", (evento) => {
  const item = evento.target.closest("li");
  if (item === null || !lista.contains(item)) return;
  item.classList.toggle("feito");
  console.log("alternado", item.dataset.titulo);
});
```

```notes
3 = "Um só ouvinte."
4 = "Sobe até o item."
```

## formulario.js

```javascript
const formulario = document.querySelector("#cadastro");

formulario.addEventListener("submit", (evento) => {
  evento.preventDefault();
  const dados = new FormData(formulario);
  console.log("nome:", dados.get("nome"));
});

formulario.addEventListener("input", () => {
  formulario.querySelector("button").disabled = false;
});
```

```notes
4 = "Sem recarregar a página."
```

## armadilha_menu.js

{{quiz:c2-trap-1}}

# APIs da Web que o Node compartilha

- `URL`, `fetch` e streams no Node.
- Eventos e cópias também.
- Mesmos nomes, sem import.

## ideia.md

```md
# APIs da Web que o Node compartilha
- O Node oferece várias APIs do navegador como globais, e um mesmo módulo costuma rodar nos dois lados.
- `URL` analisa um endereço. O `searchParams` lê e escreve a consulta, codificando os valores por você.
- `TextEncoder` transforma texto em bytes UTF-8, e `TextDecoder` faz o caminho de volta.
- `structuredClone(valor)` faz uma cópia profunda que mantém `Set`, `Map` e `Date`. Funções não podem ser copiadas.
- `EventTarget` dá a um objeto `addEventListener` e `dispatchEvent`. O disparo chama os ouvintes na hora.
- `fetch` resolve assim que os cabeçalhos da resposta chegam. Um 404 também resolve: confira `ok`.
- O `body` da resposta é um web stream. `pipeThrough` o passa por uma transformação, e `for await` o lê.
- Veja a MDN, "structuredClone", e a documentação do Node.js, "Globals".
```

```notes
4 = "Bytes, não caracteres."
7 = "Confira o status você mesmo."
```

## endereco.ts

```typescript
const url = new URL("/busca?q=cha verde&pagina=2", "http://loja.test");

console.log(url.pathname);
console.log(url.searchParams.get("q"));
console.log(url.search);
url.searchParams.set("pagina", "3");
console.log(url.href);

const bytes = new TextEncoder().encode("n\u00e9");
console.log(bytes.length);
console.log(new TextDecoder().decode(bytes));
```

```output
/busca
cha verde
?q=cha%20verde&pagina=2
http://loja.test/busca?q=cha+verde&pagina=3
3
né
```

```notes
7 = "Só esta parte muda."
11 = "A letra acentuada usa dois bytes."
```

## copia.ts

```typescript
const pedido = { id: 7, itens: new Set(["cha"]), em: new Date(0) };
const gemeo = structuredClone(pedido);
gemeo.itens.add("geleia");
console.log(pedido.itens.size, gemeo.itens.size);
console.log(gemeo.em instanceof Date);

const loja = new EventTarget();
loja.addEventListener("vendido", (evento) => {
  console.log("vendido", (evento as CustomEvent<string>).detail);
});
loja.dispatchEvent(new CustomEvent("vendido", { detail: "cha" }));
console.log("depois do disparo");
```

```output
1 2
true
vendido cha
depois do disparo
```

```notes
2 = "Uma cópia profunda."
12 = "Os ouvintes já rodaram."
```

## local.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const servidor = createServer((_req, res) => {
  res.end("primeira linha\nsegunda linha\n");
});
await new Promise<void>((pronto) => servidor.listen(0, "127.0.0.1", pronto));
const { port } = servidor.address() as AddressInfo;

const resposta = await fetch(`http://127.0.0.1:${port}/`);
console.log(resposta.status, resposta.ok);
let texto = "";
const decodificador = new TextDecoderStream();
for await (const pedaco of resposta.body!.pipeThrough(decodificador)) {
  texto += pedaco;
}
console.log(texto.trim().split("\n").length);
servidor.close();
```

```output
200 true
2
```

```notes
7 = "Qualquer porta livre, só nesta máquina."
15 = "Bytes viram texto."
```

## canal.ts

```typescript
const origem = new ReadableStream<string>({
  start(controle) {
    controle.enqueue("cha");
    controle.enqueue("geleia");
    controle.close();
  },
});
const gritar = new TransformStream<string, string>({
  transform(palavra, controle) {
    controle.enqueue(palavra.toUpperCase());
  },
});

for await (const palavra of origem.pipeThrough(gritar)) {
  console.log(palavra);
}
```

```output
CHA
GELEIA
```

```notes
12 = "Entra uma palavra, sai uma."
```

## incidente_copia.log

{{quiz:c3-incident-1}}

# O pool de threads

- Parte do trabalho lento sai da thread principal.
- Chamadas Sync não saem.
- O pool tem quatro threads por padrão.

## ideia.md

```md
# O pool de threads
- O Node roda o seu JavaScript numa só thread. Uma biblioteca chamada libuv roda o laço de eventos em volta.
- Parte do trabalho vai para um pequeno pool de threads extras: leitura e escrita de arquivos, `dns.lookup` e chamadas pesadas de `crypto`, como `pbkdf2`.
- Soquetes de rede não usam o pool: o sistema operacional avisa o laço quando os dados chegam.
- O pool tem 4 threads por padrão. `UV_THREADPOOL_SIZE` muda isso e é lida na inicialização.
- Com o pool cheio, o próximo serviço espera na fila, mesmo que seja uma leitura minúscula.
- Uma função `Sync`, como `readFileSync`, faz o trabalho na thread principal. Nada mais roda até ela retornar.
- Chamadas Sync servem em um script de inicialização ou de linha de comando, não enquanto se atendem pedidos.
- Veja a documentação do Node.js, "Don't Block the Event Loop (or the Worker Pool)".
```

```notes
3 = "Fora da thread principal."
6 = "Uma fila pode se formar."
7 = "Segura tudo."
```

## travado.ts

```typescript
import { pbkdf2Sync } from "node:crypto";

setImmediate(() => console.log("proximo pedido"));

const chave = pbkdf2Sync("segredo", "sal", 200_000, 32, "sha256");
console.log("chave pronta", chave.length);
```

```output
chave pronta 32
proximo pedido
```

```notes
5 = "A thread fica ocupada aqui."
```

## no_pool.ts

```typescript
import { pbkdf2 } from "node:crypto";

pbkdf2("segredo", "sal", 200_000, 32, "sha256", (erro, chave) => {
  if (erro !== null) throw erro;
  console.log("chave pronta", chave.length);
});
setImmediate(() => console.log("proximo pedido"));
console.log("registrado");
```

```output
registrado
proximo pedido
chave pronta 32
```

```notes
3 = "Roda no pool."
7 = "Passa na frente."
```

## arquivos.ts

```typescript
import { readFileSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";

await writeFile("cardapio.txt", "cha\ngeleia\n");

setImmediate(() => console.log("temporizadores podem rodar"));
const agora = readFileSync("cardapio.txt", "utf8");
console.log("leitura sincrona", agora.length);

const depois = readFile("cardapio.txt", "utf8");
console.log("pedido feito");
console.log("leitura assincrona", (await depois).length);
```

```output
leitura sincrona 11
pedido feito
temporizadores podem rodar
leitura assincrona 11
```

```notes
7 = "Bloqueia até ler."
10 = "Devolve uma promessa na hora."
```

## incidente_saude.log

{{quiz:c4-incident-1}}

# Extra: o que roda onde

- Navegador, Node, edge.
- Nem todo global existe em todo lugar.
- Leia a tabela de compatibilidade.

## ideia.md

```md
# Extra: o que roda onde
- A linguagem (arrays, promessas, classes) é a mesma em todo lugar. Os globais em volta dependem do ambiente.
- Só em uma página no navegador: `window`, `document` e o DOM.
- Só no Node e em servidores parecidos: `process`, `Buffer` e módulos `node:`, como `node:fs`.
- Nos dois: `URL`, `fetch`, `structuredClone`, `AbortController`, `TextEncoder` e web streams.
- Runtimes de edge rodam perto do usuário com um conjunto menor, muitas vezes sem sistema de arquivos.
- Web Workers têm thread própria e não têm DOM.
- Para conferir uma API, leia a tabela de compatibilidade na MDN ou a documentação do Node.js, "Globals".
- `typeof nome` é seguro para um global que não existe, enquanto ler o nome lança erro.
- Os protótipos de design do Lambdaria em `docs/superpowers/specs/assets/`, como `top-down-village.html`, são JavaScript de navegador desenhando num canvas. O cliente em Rust os reimplementa.
```

```notes
3 = "Só na página."
9 = "A pergunta segura."
```

## onde.ts

```typescript
console.log("window:", typeof window);
console.log("document:", typeof document);
console.log("fetch:", typeof fetch);
console.log("process:", typeof process);
console.log("URL:", typeof URL);
```

```output
window: undefined
document: undefined
fetch: function
process: object
URL: function
```

```notes
1 = "Sem erro, só um texto."
```

## detectar.ts

```typescript
function tipoDeGuarda(): string {
  const escopo = globalThis as { document?: unknown };
  return escopo.document === undefined ? "arquivo" : "guarda do navegador";
}

console.log(tipoDeGuarda());
```

```output
arquivo
```

```notes
2 = "Pergunta na hora da chamada."
```

## comandos.sh

```bash
set -e
# as APIs da Web que sao globais neste Node
node -e "console.log(typeof fetch, typeof document)"
# quatro threads no pool por padrao; a variavel vem antes de iniciar
UV_THREADPOOL_SIZE=8 node servidor.js
```

## incidente_servidor.log

{{quiz:c5-incident-1}}

## armadilha_precos.ts

{{quiz:c5-trap-1}}
