+++
title = "Modelando erros"
npc = "Mestra Ines Harrow"
hello = [
  "Entre, cuidado com os livros-caixa. No meu escritório toda falha tem nome, forma e um lugar para ir.",
  "Hoje você aprende quais falhas são respostas e quais são bugs, como mandá-las pela fronteira sem perder a causa e como relatar todos os problemas de uma vez.",
]
after = "Bem arquivado. Devolva as falhas esperadas, mapeie-as uma vez na fronteira com a causa anexada e junte todos os problemas antes de responder."

[techniques.result-for-expected-failures]
name = "Devolva um resultado para falhas esperadas"
desc = "Uma falha que quem chama deve prever (entrada ruim, não encontrado, recusado) faz parte da resposta: devolva uma união com uma tag `ok` e estreite-a. Um bug, como uma pré-condição quebrada, continua lançando."

[techniques.map-errors-at-the-boundary-keep-the-cause]
name = "Mapeie erros uma vez na fronteira e guarde a causa"
desc = "Na borda do programa (um handler HTTP, uma CLI), transforme cada erro em um status e uma mensagem segura num só lugar. Embrulhe erros de nível mais baixo com `cause`, para o log seguir a cadeia inteira."

[techniques.collect-all-validation-errors]
name = "Junte todos os erros de validação"
desc = "Verifique cada campo e junte os problemas numa lista, em vez de parar no primeiro. Quem chama recebe tudo o que corrigir numa só ida e volta, e uma lista vazia significa entrada válida."
+++

# Um resultado como união

- Uma falha que faz parte da resposta pode ser um valor.
- Uma tag `ok` separa o sucesso da falha.
- Um teste na tag estreita o tipo.

## ideia.md

```md
# Um resultado como união
- Algumas falhas são normais: um número que não converte, um nome que falta, um cartão recusado. Quem chama deve prevê-las.
- Modele a resposta como uma união discriminada: `{ ok: true; value: T } | { ok: false; error: E }`. A tag `ok` distingue os dois casos.
- O tipo de erro `E` pode ser uma pequena união própria, com uma tag `kind` para cada caso.
- Um teste em `ok` estreita o tipo: o `value` só existe no ramo de sucesso.
- Agora o compilador obriga quem chama a olhar a falha antes de usar o valor.
- Pular a checagem é um erro de tipo, não uma surpresa em tempo de execução.
- Veja o TypeScript Handbook, "Narrowing".
```

```notes
2 = "Uma falha que quem chama deve esperar."
3 = "Uma tag separa os dois casos."
4 = "Uma tag `kind` dentro do erro."
5 = "`value` só existe depois da checagem."
```

## resultado.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
type ErroQtd = { kind: "vazio" } | { kind: "nao_numero"; texto: string };
function lerQtd(texto: string): Result<number, ErroQtd> {
  if (texto.trim() === "") return { ok: false, error: { kind: "vazio" } };
  const n = Number(texto);
  if (Number.isNaN(n)) return { ok: false, error: { kind: "nao_numero", texto } };
  return { ok: true, value: n };
}
for (const t of ["12", "", "x1"]) {
  const r = lerQtd(t);
  if (r.ok) console.log("qtd", r.value);
  else console.log("erro", r.error.kind);
}
```

```output
qtd 12
erro vazio
erro nao_numero
```

```notes
1 = "Um resultado genérico: dois formatos, uma tag."
2 = "O lado do erro também é uma união."
4 = "A falha é devolvida, não lançada."
11 = "Depois do teste, `r.value` é permitido."
12 = "No outro ramo, `r.error` é."
```

## esqueceu.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function metade(n: number): Result<number, string> {
  if (n % 2 !== 0) return { ok: false, error: "impar" };
  return { ok: true, value: n / 2 };
}
const r = metade(8);
console.log(r.value);
```

```output
esqueceu.ts(7,15): error TS2339: Property 'value' does not exist on type 'Result<number, string>'.
  Property 'value' does not exist on type '{ ok: false; error: string; }'.
```

```notes
7 = "Sem checar `ok`: o compilador recusa `value`."
```

# O que devolve, o que lança

- Uma falha esperada devolve um resultado.
- Uma pré-condição quebrada é um bug, e lança.
- Capture só o erro que você quer virar resultado.

## ideia.md

```md
# O que devolve, o que lança
- Devolva um resultado quando quem chama pode fazer algo com a falha: pedir de novo, mostrar uma mensagem, tentar outro caminho.
- Lance quando o código está errado: um índice fora do limite, uma pré-condição que quem chama quebrou, um estado que não pode existir. Um bug deve ser barulhento e trazer um stack trace.
- Não transforme um bug em resultado. Um `{ ok: false }` para um erro de programação o esconde.
- Quando uma biblioteca lança num caso normal, como `JSON.parse` em texto do usuário, capture na chamada e devolva um resultado.
- Capture só o tipo esperado, com `instanceof`, e relance o resto.
- Um `catch` genérico que devolve uma falha engole bugs.
- Veja a MDN, "SyntaxError".
```

```notes
2 = "Quem chama pode agir: devolva."
3 = "O código está errado: lance."
4 = "Um bug não deve parecer uma falha normal."
6 = "Só o tipo esperado é capturado."
```

## dominio.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function sacar(saldo: number, valor: number): Result<number, "insuficiente"> {
  if (!Number.isInteger(valor) || valor <= 0) {
    throw new RangeError(`valor invalido: ${valor}`);
  }
  if (valor > saldo) return { ok: false, error: "insuficiente" };
  return { ok: true, value: saldo - valor };
}
console.log(sacar(50, 20));
console.log(sacar(50, 80));
try {
  sacar(50, -5);
} catch (e) {
  console.log(e instanceof RangeError ? e.name : "outro");
}
```

```output
{ ok: true, value: 30 }
{ ok: false, error: 'insuficiente' }
RangeError
```

```notes
4 = "Uma pré-condição quebrada: quem chama tem um bug."
6 = "Falta de saldo é uma resposta normal."
12 = "Um valor negativo lança, como um bug deve fazer."
```

## json.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
function lerJson(texto: string): Result<unknown, string> {
  try {
    return { ok: true, value: JSON.parse(texto) };
  } catch (e) {
    if (e instanceof SyntaxError) return { ok: false, error: "json ruim" };
    throw e;
  }
}
console.log(lerJson('{"a":1}'));
console.log(lerJson("{"));
```

```output
{ ok: true, value: { a: 1 } }
{ ok: false, error: 'json ruim' }
```

```notes
4 = "A biblioteca lança; aqui vira um valor."
6 = "Só um `SyntaxError` é esperado."
7 = "Qualquer outro é um bug: relance."
```

## armadilha_pega_tudo.ts

{{quiz:c2-trap-1}}

# A fronteira

- Na borda, cada erro vira um status e uma mensagem.
- Faça esse mapeamento num só lugar.
- Embrulhe erros inferiores com `cause` para a cadeia sobreviver.

## ideia.md

```md
# A fronteira
- A fronteira é onde seu código encontra o exterior: um handler HTTP, uma linha de comando, um consumidor de mensagens. O exterior não conhece suas classes.
- Mapeie todo erro ali, numa só função: um erro de não encontrado vira 404, um erro de validação vira 400, qualquer outro vira 500 com uma mensagem genérica.
- A mensagem genérica mantém detalhes internos longe de quem chama.
- Dentro do código, não mapeie cedo. Deixe um erro inferior subir, ou embrulhe-o: `new Error("nao carregou o heroi", { cause: e })`.
- Com `cause`, o log pode percorrer a cadeia do topo até a raiz. Um embrulho sem `cause` a corta.
- Registre a cadeia inteira uma vez, na fronteira. Não registre e relance em cada nível.
- Veja a MDN, "Error: cause".
```

```notes
3 = "Uma função para o mapa inteiro."
4 = "Quem chama recebe uma mensagem segura."
5 = "Embrulhe com `cause`, não traduza ainda."
6 = "Sem `cause`, sem raiz no log."
```

## fronteira.ts

```typescript
class NaoEncontradoError extends Error {
  constructor(mensagem: string) {
    super(mensagem);
    this.name = "NaoEncontradoError";
  }
}
class InvalidoError extends Error {
  constructor(mensagem: string) {
    super(mensagem);
    this.name = "InvalidoError";
  }
}
function paraHttp(e: unknown): { status: number; corpo: string } {
  if (e instanceof NaoEncontradoError) return { status: 404, corpo: e.message };
  if (e instanceof InvalidoError) return { status: 400, corpo: e.message };
  return { status: 500, corpo: "erro interno" };
}
const falhas = [new NaoEncontradoError("heroi 9"), new InvalidoError("nome vazio"), new TypeError("x e undefined")];
for (const f of falhas) console.log(paraHttp(f));
```

```output
{ status: 404, corpo: 'heroi 9' }
{ status: 400, corpo: 'nome vazio' }
{ status: 500, corpo: 'erro interno' }
```

```notes
13 = "O único lugar que conhece códigos de status."
14 = "Erros esperados mantêm a mensagem."
16 = "Um bug recebe um corpo genérico: nada interno vaza."
```

## cadeia.ts

```typescript
function cadeia(e: unknown): string[] {
  const linhas: string[] = [];
  let atual: unknown = e;
  while (atual instanceof Error) {
    linhas.push(`${atual.name}: ${atual.message}`);
    atual = atual.cause;
  }
  return linhas;
}
function lerLinha(): never {
  throw new RangeError("linha 7 fora do limite");
}
function carregarHeroi(): never {
  try {
    lerLinha();
  } catch (e) {
    throw new Error("nao carregou o heroi", { cause: e });
  }
}
try {
  carregarHeroi();
} catch (e) {
  console.log(cadeia(e));
}
```

```output
[ 'Error: nao carregou o heroi', 'RangeError: linha 7 fora do limite' ]
```

```notes
5 = "Uma linha para cada elo da cadeia."
6 = "`cause` aponta um nível abaixo."
17 = "O embrulho guarda o erro original."
23 = "O log vê os dois níveis."
```

## incidente_causa.log

{{quiz:c3-incident-1}}

# Muitos problemas de uma vez

- Verifique cada campo e junte os problemas numa lista.
- Uma lista vazia significa entrada válida.
- Quem chama corrige tudo numa só ida e volta.

## ideia.md

```md
# Muitos problemas de uma vez
- Um formulário com cinco campos e três erros não deveria exigir três envios. Parar no primeiro problema faz o usuário pagar por cada ida e volta.
- Valide todos os campos, ponha cada problema numa lista e decida no fim.
- Um problema tem o nome do campo e uma mensagem, para quem chama mostrá-lo junto do campo certo.
- Devolva `Result<Limpo, Problema[]>`: uma lista vazia vira sucesso, uma cheia vira falha.
- As checagens não podem depender umas das outras: um nome ausente não esconde uma idade ruim.
- O carregador de conteúdo do Lambdaria faz o mesmo em Rust, veja `load_tree` em `crates/content/src/lesson.rs` e seu `ContentError`: ele junta uma lista de erros antes de desistir.
```

```notes
2 = "Não pare no primeiro problema."
3 = "Uma lista, preenchida por cada checagem."
4 = "Um campo e uma mensagem para cada problema."
5 = "A lista decide o resultado."
```

## coleta.ts

```typescript
type Problema = { campo: string; mensagem: string };
function validar(entrada: { nome: string; idade: number; email: string }): Problema[] {
  const problemas: Problema[] = [];
  if (entrada.nome.trim() === "") problemas.push({ campo: "nome", mensagem: "obrigatorio" });
  if (!Number.isInteger(entrada.idade) || entrada.idade < 0) problemas.push({ campo: "idade", mensagem: "deve ser inteiro a partir de 0" });
  if (!entrada.email.includes("@")) problemas.push({ campo: "email", mensagem: "deve conter @" });
  return problemas;
}
console.log(validar({ nome: "Ana", idade: 30, email: "ana@x.io" }));
console.log(validar({ nome: "", idade: -1, email: "nope" }));
```

```output
[]
[
  { campo: 'nome', mensagem: 'obrigatorio' },
  { campo: 'idade', mensagem: 'deve ser inteiro a partir de 0' },
  { campo: 'email', mensagem: 'deve conter @' }
]
```

```notes
3 = "A lista começa vazia."
4 = "Sem `return` aqui: a próxima checagem ainda roda."
7 = "Uma lista vazia significa válido."
```

## tipado.ts

```typescript
type Result<T, E> = { ok: true; value: T } | { ok: false; error: E };
type Problema = { campo: string; mensagem: string };
type Cadastro = { nome: string; idade: number };
function checar(nome: string, idade: number): Result<Cadastro, Problema[]> {
  const problemas: Problema[] = [];
  if (nome === "") problemas.push({ campo: "nome", mensagem: "obrigatorio" });
  if (idade < 18) problemas.push({ campo: "idade", mensagem: "deve ter 18 ou mais" });
  if (problemas.length > 0) return { ok: false, error: problemas };
  return { ok: true, value: { nome, idade } };
}
const r = checar("", 12);
if (!r.ok) for (const p of r.error) console.log(`${p.campo}: ${p.mensagem}`);
```

```output
nome: obrigatorio
idade: deve ter 18 ou mais
```

```notes
4 = "O lado do erro é uma lista."
8 = "Uma lista cheia vira a falha."
12 = "Quem chama mostra cada problema."
```

## incidente_formulario.log

{{quiz:c4-incident-1}}

# Extra: mensagens e códigos

- Uma mensagem de erro é lida por pessoas e logs.
- Nunca ponha senha ou token nela.
- Um `code` estável deixa quem chama comparar sem interpretar texto.

## ideia.md

```md
# Extra: mensagens e códigos
- Uma mensagem vai parar em logs, tickets, chats e às vezes na tela. Trate-a como pública.
- Não ponha segredos nela: uma senha, um token, o número inteiro de um cartão, uma chave. Nomeie a coisa (`user`, `cartao final 4242`), nunca o segredo.
- Se uma chamada precisa de detalhes, mantenha-os fora da mensagem: registre os seguros e descarte o resto.
- Uma mensagem é para pessoas, e suas palavras mudam. Não compare com ela.
- Dê aos erros um `code` estável: uma string curta como `"HERO_NOT_FOUND"`. Quem chama usa `switch` no código, e a mensagem pode ser reescrita.
- Trate um código como parte da sua API: não o renomeie sem cuidado.
- As ferramentas do Lambdaria mantêm códigos de saída estáveis do mesmo jeito: veja `ExitCode` em `crates/content/src/main.rs`.
```

```notes
2 = "Pense nela como texto público."
3 = "Nomeie a coisa, nunca o segredo."
5 = "As palavras mudam; quem chama não deve depender delas."
6 = "O código é a parte estável."
```

## codigos.ts

```typescript
class AppError extends Error {
  readonly code: string;
  constructor(code: string, mensagem: string, options?: ErrorOptions) {
    super(mensagem, options);
    this.name = "AppError";
    this.code = code;
  }
}
function descrever(e: unknown): string {
  if (!(e instanceof AppError)) return "inesperado";
  switch (e.code) {
    case "HEROI_AUSENTE":
      return "mostrar: heroi inexistente";
    case "SLOT_CHEIO":
      return "mostrar: escolha outro slot";
    default:
      return "mostrar: tente mais tarde";
  }
}
console.log(descrever(new AppError("HEROI_AUSENTE", "nenhum heroi com id 9")));
console.log(descrever(new AppError("SLOT_CHEIO", "todos os slots estao ocupados")));
console.log(descrever(new AppError("CODIGO_NOVO", "algo novo")));
console.log(descrever(new Error("boom")));
```

```output
mostrar: heroi inexistente
mostrar: escolha outro slot
mostrar: tente mais tarde
inesperado
```

```notes
2 = "Um campo que nunca muda de sentido."
11 = "Quem chama compara o código, não as palavras."
17 = "Um código novo ainda tem um padrão seguro."
```

## seguro.ts

```typescript
function entrar(usuario: string, senha: string): void {
  if (senha.length < 8) {
    throw new Error(`login falhou para o usuario ${usuario}: senha curta demais`);
  }
}
try {
  entrar("ana", "abc");
} catch (e) {
  console.log((e as Error).message);
}
```

```output
login falhou para o usuario ana: senha curta demais
```

```notes
3 = "A mensagem nomeia o usuário e a regra, não o segredo."
```

## armadilha_segredo.ts

{{quiz:c5-trap-1}}

## incidente_texto.log

{{quiz:c5-incident-1}}
