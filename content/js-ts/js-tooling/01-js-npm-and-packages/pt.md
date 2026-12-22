+++
title = "npm e pacotes"
npc = "Mestre Evandro Fardo"
hello = [
  "Cuidado com as caixas. Toda uma tem etiqueta, e eu leio a etiqueta antes de abrir qualquer coisa.",
  "Hoje você aprende o que o seu projeto declara precisar, que versões você realmente recebe e o que roda ao desempacotar.",
]
after = "Carga bem arrumada. Registre o que instalou, instale exatamente aquilo e olhe antes de deixar o script de um estranho rodar."

[techniques.install-from-the-lockfile]
name = "Instale a partir do lockfile"
desc = "Versione o `package-lock.json` e use `npm ci` no CI: toda máquina recebe as mesmas versões, e uma divergência para a instalação."

[techniques.bound-every-version-range]
name = "Limite toda faixa de versão"
desc = "Nunca dependa de `*` ou `latest`. Um circunflexo, um til ou uma versão exata dizem que mudanças você aceita."

[techniques.block-untrusted-install-scripts]
name = "Bloqueie scripts de instalação suspeitos"
desc = "O script de um pacote roda com as suas permissões. Instale com `--ignore-scripts` e libere só o que você conferiu."
+++

# O que o package.json declara

- `dependencies` rodam em produção; `devDependencies` compilam e testam.
- `scripts` dá nomes a comandos.
- `type`, `engines` e `private` mudam o comportamento do projeto.

## ideia.md

```md
# O que o package.json declara
- `package.json` é a declaração do projeto: nome, versão, scripts e do que ele depende.
- `dependencies` são necessárias para rodar. `devDependencies`, só para compilar e testar.
- `npm ci --omit=dev` deixa o segundo grupo fora de uma instalação de produção.
- `scripts` dá nomes a comandos: `npm run checar` roda o script chamado `checar`.
- `"type": "module"` faz os arquivos `.js` serem módulos ES.
- `engines` declara quais versões do Node você suporta. O npm só avisa, a menos que `engine-strict` esteja ligado.
- `"private": true` faz o npm recusar a publicação do projeto.
- Veja a documentação do npm, "package.json".
```

```notes
3 = "Duas listas, dois fins."
6 = "Muda como o `.js` é lido."
```

## package.json

```json
{
  "name": "api-padaria",
  "private": true,
  "type": "module",
  "engines": { "node": ">=26" },
  "scripts": {
    "checar": "tsc --noEmit",
    "test": "node --test"
  },
  "dependencies": { "fastify": "5.12.9" },
  "devDependencies": { "typescript": "6.0.3" }
}
```

```notes
5 = "Uma declaração, não uma trava."
10 = "Vai para produção."
11 = "Fica na máquina de quem desenvolve."
```

## listas.ts

```typescript
const manifesto = `{
  "name": "api-padaria",
  "dependencies": { "fastify": "5.12.9", "zod": "4.6.7" },
  "devDependencies": { "typescript": "6.0.3" }
}`;

type Manifesto = {
  dependencies?: Record<string, string>;
  devDependencies?: Record<string, string>;
};
const { dependencies = {}, devDependencies = {} } = JSON.parse(manifesto) as Manifesto;
console.log("producao:", Object.keys(dependencies).join(", "));
console.log("so ferramentas:", Object.keys(devDependencies).join(", "));
```

```output
producao: fastify, zod
so ferramentas: typescript
```

```notes
11 = "Lista ausente vira vazia."
```

## roteiros.ts

```typescript
const manifesto = `{
  "name": "quadro-mares",
  "scripts": { "test": "node --test", "checar": "tsc", "start": "node principal.ts" }
}`;

const { scripts } = JSON.parse(manifesto) as { scripts: Record<string, string> };

for (const [nome, comando] of Object.entries(scripts)) {
  console.log(`npm run ${nome} -> ${comando}`);
}
console.log("start também roda com npm start:", "start" in scripts);
```

```output
npm run test -> node --test
npm run checar -> tsc
npm run start -> node principal.ts
start também roda com npm start: true
```

```notes
1 = "Um manifesto como texto."
8 = "Cada script é uma linha de comando."
```

# Versões e o lockfile

- Uma faixa diz que versões são aceitas.
- O lockfile diz qual você recebeu.
- `npm ci` instala exatamente aquilo.

## ideia.md

```md
# Versões e o lockfile
- Uma versão é `MAJOR.MINOR.PATCH`: quebras, recursos novos, correções. É uma promessa do autor, não uma garantia.
- `^1.4.2` aceita qualquer `1.x.y` a partir de `1.4.2`. `~1.4.2` aceita só correções. `1.4.2` é exato.
- Abaixo de `1.0.0` o circunflexo é mais rígido: `^0.3.1` fica dentro de `0.3`, e `^0.0.3` é só `0.0.3`.
- Uma faixa `*` ou `latest` aceita qualquer versão, inclusive as que quebram.
- `package-lock.json` registra a versão exata e o hash de integridade de cada pacote, inclusive os indiretos.
- `npm install` resolve as faixas e pode reescrever o lock.
- `npm ci` instala exatamente o que o lock diz e falha quando ele diverge do `package.json`.
- Versione o lock, como o Rust versiona o `Cargo.lock`. Os exemplos JS do Lambdaria ficam fixados em `crates/content/data/js-ts-examples/`.
- Veja a documentação do npm, "package-lock.json" e "npm-ci".
```

```notes
3 = "Três promessas diferentes."
8 = "Sem resolver, sem reescrever."
```

## faixas.ts

```typescript
type Versao = [maior: number, menor: number, correcao: number];
const ler = (v: string) => v.split(".").map(Number) as Versao;

function circunflexo(base: string, candidata: string): boolean {
  const [a, b, c] = ler(base);
  const [x, y, z] = ler(candidata);
  if (a === 0 && b === 0) return x === 0 && y === 0 && z === c;
  if (a === 0) return x === 0 && y === b && z >= c;
  return x === a && (y > b || (y === b && z >= c));
}

for (const v of ["1.4.3", "1.9.0", "2.0.0", "1.4.1"]) {
  console.log(`^1.4.2 ${v} ${circunflexo("1.4.2", v)}`);
}
console.log(`^0.3.1 0.4.0 ${circunflexo("0.3.1", "0.4.0")}`);
console.log(`^0.0.3 0.0.4 ${circunflexo("0.0.3", "0.0.4")}`);
```

```output
^1.4.2 1.4.3 true
^1.4.2 1.9.0 true
^1.4.2 2.0.0 false
^1.4.2 1.4.1 false
^0.3.1 0.4.0 false
^0.0.3 0.0.4 false
```

```notes
7 = "Abaixo de 0.1.0, só ela mesma."
8 = "O caso zero é mais estreito."
9 = "Mesmo maior, no mínimo isto."
```

## circunflexo.ts

```typescript
const partes = (v: string) => v.split(".").map(Number);

function noCircunflexo(base: string, v: string): boolean {
  const [maiorBase = 0, menorBase = 0, correcaoBase = 0] = partes(base);
  const [maior = 0, menor = 0, correcao = 0] = partes(v);
  if (maior !== maiorBase) return false;
  if (menor !== menorBase) return menor > menorBase;
  return correcao >= correcaoBase;
}

for (const v of ["2.3.0", "2.3.4", "2.9.0", "3.0.0"]) {
  console.log(v, "em ^2.3.1:", noCircunflexo("2.3.1", v));
}
```

```output
2.3.0 em ^2.3.1: false
2.3.4 em ^2.3.1: true
2.9.0 em ^2.3.1: true
3.0.0 em ^2.3.1: false
```

```notes
3 = "Para major 1 ou mais."
6 = "Nunca passa de um major."
```

## comandos.sh

```bash
set -e
# muda as faixas e depois o lock
npm install zod@4.6.7
# no CI: instala o lock, sem resolver
npm ci
# producao: deixa as ferramentas de fora
npm ci --omit=dev
```

```notes
3 = "Grava o `package.json` e o lock."
5 = "Falha se os dois divergirem."
```

## incidente_deriva.log

{{quiz:c2-incident-1}}

## armadilha_manifesto.json

{{quiz:c2-trap-1}}

# Como o Node acha um pacote

- Um nome sem caminho é procurado em `node_modules`.
- `exports` lista o que o pacote oferece.
- Módulos ES ainda carregam CommonJS.

## ideia.md

```md
# Como o Node acha um pacote
- Para `import "saudacao"`, o Node procura em `node_modules` ao lado do arquivo e depois em cada pasta acima.
- `exports` lista as entradas públicas do pacote. Qualquer outro caminho falha com `ERR_PACKAGE_PATH_NOT_EXPORTED`.
- `imports` dá ao projeto apelidos privados que começam com `#`.
- `import` é o jeito dos módulos ES, `require` é o do CommonJS.
- `createRequire(import.meta.url)` cria um `require` dentro de um módulo ES.
- `tools/atlas/export.mjs` usa isso para carregar arquivos de dados CommonJS.
- Num módulo ES, um import relativo nomeia o arquivo inteiro, com a extensão, como em `./preco.js`.
- Veja a documentação do Node.js, "Modules: Packages" e "Modules: node:module API".
```

```notes
3 = "Só o que está listado."
6 = "Uma ponte para o CommonJS."
```

## resolver.ts

```typescript
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

const raiz = mkdtempSync(join(tmpdir(), "pkg-"));
const casa = join(raiz, "node_modules", "saudacao");
mkdirSync(casa, { recursive: true });
writeFileSync(join(casa, "package.json"), `{ "exports": "./ola.cjs" }`);
writeFileSync(join(casa, "ola.cjs"), `module.exports = "ola";`);
writeFileSync(join(casa, "segredo.cjs"), `module.exports = "oculto";`);

const carregar = createRequire(join(raiz, "aplicacao.js"));
console.log(carregar("saudacao"));
try {
  carregar("saudacao/segredo.cjs");
} catch (erro) {
  console.log((erro as NodeJS.ErrnoException).code);
}
```

```output
ola
ERR_PACKAGE_PATH_NOT_EXPORTED
```

```notes
9 = "A única porta."
13 = "Resolve como se estivesse em `aplicacao.js`."
16 = "O arquivo existe e continua fechado."
```

## embutidos.ts

```typescript
import { basename, extname } from "node:path";
import { createRequire } from "node:module";

const carregar = createRequire(import.meta.url);
const so = carregar("node:os") as { EOL: string };

const arquivo = basename(import.meta.filename);
console.log("extensão:", extname(arquivo));
console.log("o prefixo node: indica módulo embutido");
console.log("tamanho do fim de linha:", so.EOL.length);
```

```output
extensão: .ts
o prefixo node: indica módulo embutido
tamanho do fim de linha: 1
```

```notes
1 = "Embutido, nada a instalar."
4 = "A ponte para CommonJS."
```

## exportacoes.json

```json
{
  "name": "saudacao",
  "exports": {
    ".": "./indice.js",
    "./formatar": "./lib/formatar.js"
  },
  "imports": { "#dados/*": "./src/dados/*.js" }
}
```

```notes
5 = "Dois caminhos públicos, nada mais."
7 = "Um apelido privado deste pacote."
```

## incidente_caminho.log

{{quiz:c3-incident-1}}

# Código que roda na instalação

- Pacotes podem rodar scripts ao serem instalados.
- Uma letra trocada pode trazer um estranho.
- Ferramentas de auditoria ajudam, mas não provam segurança.

## ideia.md

```md
# Código que roda na instalação
- Os scripts `preinstall`, `install` e `postinstall` rodam com as permissões do seu usuário e podem ler seus arquivos e variáveis.
- `--ignore-scripts` os pula. Alguns pacotes precisam deles para compilar, então confira quais.
- O npm 11 roda os scripts das dependências e só avisa; o npm 12 os bloqueia se não estiverem em `allowScripts`.
- Typosquatting é publicar um nome a uma letra de um popular. Leia o nome antes de instalar.
- `npm audit` lista alertas conhecidos das suas versões. `npm audit signatures` confere assinaturas do registro.
- A procedência liga um pacote publicado à build que o gerou. Não diz que o código é seguro.
- O executor de exemplos do Lambdaria instala com `--ignore-scripts`.
- Veja a documentação do npm, "npm-ci".
```

```notes
2 = "Suas permissões, código alheio."
3 = "Desligado por escolha, ligado por necessidade."
```

## ganchos.ts

```typescript
const trava = `{
  "packages": {
    "node_modules/fastify": { "version": "5.12.9" },
    "node_modules/ajuda-cor": { "version": "1.0.1", "hasInstallScript": true }
  }
}`;

type Entrada = { version: string; hasInstallScript?: boolean };
const { packages } = JSON.parse(trava) as { packages: Record<string, Entrada> };

for (const [caminho, entrada] of Object.entries(packages)) {
  if (entrada.hasInstallScript) console.log("revisar:", caminho.replace("node_modules/", ""));
}
```

```output
revisar: ajuda-cor
```

```notes
4 = "O lock marca pacotes com scripts."
12 = "Só esses pedem um segundo olhar."
```

## revisar_scripts.ts

```typescript
const pacotes: { nome: string; scripts?: Record<string, string> }[] = [
  { nome: "remo" },
  { nome: "ajuda-cor", scripts: { postinstall: "node pegar.js" } },
  { nome: "construtor", scripts: { test: "node --test" } },
];
const ganchos = ["preinstall", "install", "postinstall"];

const arriscados = pacotes.filter((p) =>
  ganchos.some((gancho) => p.scripts?.[gancho] !== undefined),
);

console.log(arriscados.map((p) => p.nome));
```

```output
[ 'ajuda-cor' ]
```

```notes
6 = "Os três que rodam na instalação."
8 = "Marque antes que rodem."
```

## revisao.sh

```bash
set -e
# leia o que rodaria antes de deixar rodar
npm ci --ignore-scripts
# alertas conhecidos e assinaturas do registro
npm audit
npm audit signatures
```

```notes
3 = "Nada dos pacotes roda."
```

## incidente_script.log

{{quiz:c4-incident-1}}

# Mais fundo: workspaces e publicação

- Um repositório, vários pacotes.
- `files` escolhe o que é enviado.
- Uma versão publicada não muda.

## ideia.md

```md
# Mais fundo: workspaces e publicação
- `"workspaces": ["pacotes/*"]` deixa um repositório abrigar vários pacotes, ligados num só `node_modules`.
- Um lockfile serve a todos.
- `files` lista o que entra no pacote publicado. `npm pack --dry-run` mostra o resultado.
- `npm publish` envia uma versão, e um número de versão não pode ser reutilizado com outro conteúdo.
- O aumento da versão diz o que mudou: correção sobe o patch, recurso novo o minor, quebra o major.
- Uma biblioteca deve declarar faixas; uma aplicação fixa com o seu lockfile.
- Veja a documentação do npm, "package.json".
```

```notes
4 = "Olhe antes de publicar."
6 = "Números têm significado."
```

## subir_versao.ts

```typescript
type Mudanca = "correcao" | "recurso" | "quebra";

function subir(versao: string, mudanca: Mudanca): string {
  const [maior, menor, correcao] = versao.split(".").map(Number) as [number, number, number];
  if (mudanca === "quebra") return `${maior + 1}.0.0`;
  if (mudanca === "recurso") return `${maior}.${menor + 1}.0`;
  return `${maior}.${menor}.${correcao + 1}`;
}

console.log(subir("2.3.4", "correcao"), subir("2.3.4", "recurso"), subir("2.3.4", "quebra"));
```

```output
2.3.5 2.4.0 3.0.0
```

```notes
5 = "Uma quebra zera os outros dois."
```

## pacotes.json

```json
{
  "name": "padaria",
  "private": true,
  "workspaces": ["pacotes/*"],
  "scripts": { "test": "npm test --workspaces" }
}
```

```notes
4 = "Cada pasta é um pacote próprio."
```
