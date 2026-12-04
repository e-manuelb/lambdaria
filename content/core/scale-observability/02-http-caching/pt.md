+++
title = "Cache HTTP"
npc = "Leiturista Severino Ponteiro"
hello = [
  "Leio o medidor e anoto a hora. Até a próxima ronda, a leitura vale.",
  "Venceu? Pergunto ao medidor se mudou. Não copio o painel inteiro de novo.",
]
after = "Leitura pública vai para o quadro geral. A de cada casa fica com o dono."

[techniques.private-or-no-store]
name = "Private ou no-store"
desc = "Resposta com dado de usuário leva private ou no-store, para a CDN compartilhada nunca guardá-la."

[techniques.version-etag]
name = "ETag da versão da linha"
desc = "ETag tirada do @Version: igual em toda instância, e o checkNotModified responde 304 sem montar o corpo."

[techniques.vary-header]
name = "Vary no que muda"
desc = "Se a resposta muda por Origin ou Accept-Encoding, o Vary põe esse cabeçalho na chave da CDN; nunca Vary: Cookie."
+++

# Fresca, velha e o 304

- Fresca (idade < max-age): o cache responde sem falar com a origem. O max-age é o atraso máximo que aceito ver.
- Velha: o cache manda a ETag em If-None-Match. Casou, 304 sem corpo e o prazo renova; não casou, 200 com o corpo novo.
- O 304 poupa o corpo, não a ida e volta. Só o max-age poupa a viagem.
- no-cache guarda e revalida a cada uso; no-store não guarda. Sempre declaro o Cache-Control.

## ideia.md

```md
# Rótulo de validade na resposta
- Na resposta **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), o **Cache-Control** é a data no leite. `max-age=60`: por 60 s a cópia está **fresca** e ninguém pergunta à origem.
- Passou do prazo, a cópia está **velha**: o cache revalida com `If-None-Match` e a **ETag** (Entity Tag, Etiqueta da Entidade). Casou, volta **304** sem corpo. Não casou, volta 200 com o corpo novo.
- **O 304 poupa o corpo, não o RTT** (Round-Trip Time, Tempo de Ida e Volta). Só o max-age poupa a viagem.
- **no-cache** guarda, mas revalida a cada uso. **no-store** não guarda.
```

```notes
2 = "Sem prazo declarado, o cache usa uma heurística: uma fração da idade desde o Last-Modified."
3 = "Last-Modified e If-Modified-Since fazem o mesmo com data de 1 s de resolução. Com os dois, a ETag manda."
```

```panel
kind = "table"
title = "Três jeitos de atender"
header = ["Situação", "Quem responde", "Corpo", "Viagem"]
rows = [
  ["fresca", "o cache", "0", "nenhuma"],
  ["velha e igual", "304", "0", "1 RTT"],
  ["velha e mudou", "200", "inteiro", "1 RTT"],
]
```

## Revalida.java

```java
public class Revalida {
    static int versao = 7; // @Version da linha
    static String etagGuardada; // no navegador
    static long frescaAte = -1; // max-age=60

    static String origem(String ifNoneMatch) {
        String etag = "\"42-v" + versao + "\"";
        if (etag.equals(ifNoneMatch))
            return "304 " + etag; // sem corpo
        return "200 " + etag;     // corpo inteiro
    }

    static void get(long t) {
        System.out.printf("t=%3ds  ", t);
        if (t < frescaAte) {
            System.out.println("fresca, usa "
                + etagGuardada);
            return;
        }
        String pedido = etagGuardada == null
            ? "GET"
            : "If-None-Match: " + etagGuardada;
        String r = origem(etagGuardada);
        etagGuardada = r.substring(4);
        frescaAte = t + 60; // 200 e 304 renovam
        System.out.println(pedido + " -> " + r);
    }

    public static void main(String[] args) {
        get(0);
        get(30);
        get(90);
        versao = 8; // preço muda na origem
        get(120);   // ainda fresca: preço velho
        get(160);
    }
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
25 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
34 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

## incidente-catalogo.log

{{quiz:c1-incident-1}}

# Quem pode guardar: navegador ou CDN

- Cache compartilhado atende muita gente: resposta com dado de usuário vai com private ou no-store.
- A RFC só protege a requisição com Authorization. Sessão por cookie não tem essa proteção, e é onde vaza.
- s-maxage dá à CDN um prazo maior que o do navegador. Se a resposta muda por Origin, o Vary entra na chave.
- No Spring, cada rota declara a política com CacheControl.

## ideia.md

```md
# Quem guarda a resposta da sua API?
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) fala com um navegador, que atende uma pessoa, ou com uma **CDN** (Content Delivery Network, Rede de Distribuição de Conteúdo), que atende muita gente.
- `private`: só o navegador guarda. `public`: qualquer um. `s-maxage`: prazo só do compartilhado.
- A **RFC** (Request for Comments, Pedido de Comentários) 9111 só protege sozinha a requisição com `Authorization`. Sessão por **cookie** não tem proteção.
- A chave do cache é a **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) mais os cabeçalhos do **Vary**.
- **Purge** tira algo da CDN antes do prazo.
```

```notes
3 = "O s-maxage vale para todo cache compartilhado, não só para a CDN (ver extra)."
```

```panel
kind = "table"
title = "Que política vai em cada rota"
header = ["Rota", "Cache-Control", "Por quê"]
rows = [
  ["catálogo", "`public, max-age=60, s-maxage=300`", "igual para todos; a CDN segura mais"],
  ["/me/pedidos", "`private, no-cache`", "dado do usuário logado"],
  ["extrato", "`no-store`", "sensível, não vai para o disco"],
  ["index.html", "`no-cache` + ETag", "sempre revalida; aponta para o deploy novo"],
  ["app.3f9a1c.js", "`public, max-age=31536000, immutable`", "o hash no nome muda a cada build"],
]
```

## Politicas.java

```java
import static java.time.Duration.*;
import org.springframework.http.CacheControl;

public class Politicas {
    static void rota(String nome, CacheControl c) {
        System.out.println(nome + "  "
            + c.getHeaderValue());
    }

    public static void main(String[] args) {
        rota("catalogo", CacheControl
            .maxAge(ofSeconds(60)).cachePublic()
            .sMaxAge(ofSeconds(300))
            .staleWhileRevalidate(ofSeconds(30)));
        rota("pedidos ", CacheControl
            .noCache().cachePrivate());
        rota("extrato ", CacheControl.noStore());
        rota("app.js  ", CacheControl
            .maxAge(ofDays(365)).cachePublic()
            .immutable());
    }
}
```

```output
catalogo  max-age=60, public, s-maxage=300, stale-while-revalidate=30
pedidos   no-cache, private
extrato   no-store
app.js    max-age=31536000, public, immutable
```

```notes
14 = "Pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
20 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

## incidente-cdn.log

{{quiz:c2-incident-1}}

# ETag no Spring sem enganar ninguém

- A ETag barata vem do @Version da linha: o checkNotModified compara e responde 304 antes de serializar o corpo.
- O ShallowEtagHeaderFilter faz hash do corpo pronto: poupa banda, não banco nem CPU.
- A ETag sai igual em qualquer carga e instância: nada de hashCode de identidade.
- O Spring Security põe no-store em toda resposta sem Cache-Control próprio: a rota pública declara o seu.

## ideia.md

```md
# Três jeitos de gerar a ETag
- **@Version** da linha (**JPA**, Jakarta Persistence API, API de Persistência Jakarta): barata. O `checkNotModified` responde 304 antes de montar o corpo.
- **ShallowEtagHeaderFilter**: hash do corpo pronto. Poupa banda, não banco nem **CPU** (Central Processing Unit, Unidade Central de Processamento).
- **hashCode()** da entidade: hash de identidade, nunca casa.
- A ETag tem de sair igual em qualquer instância.
- O **Spring Security** escreve `no-cache, no-store` em toda resposta que sai sem Cache-Control próprio. Se o controller declara um, ele respeita.
```

```notes
2 = "O 304 tem de repetir o Cache-Control do 200 (RFC 9110, 15.4.5), senão o cache não renova o prazo. Para não ir ao banco, busque só a versão."
```

```panel
kind = "table"
title = "O que cada ETag poupa no 304"
header = ["ETag de onde", "Poupa", "Armadilha"]
rows = [
  ["`hashCode()` da entidade", "nada", "nunca casa"],
  ["ShallowEtagHeaderFilter", "só banda", "roda o controller inteiro"],
  ["@Version + checkNotModified", "banda e serialização", "nenhuma"],
]
```

```panel
kind = "list"
title = "O controller em 4 passos"
items = [
  "A ETag vem da versão: `\"42-v7\"`.",
  "`req.checkNotModified(etag)` compara com o If-None-Match.",
  "Casou: `status(NOT_MODIFIED).cacheControl(cache).build()`.",
  "Não casou: `ok().cacheControl(cache).eTag(etag).body(p)`.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-security.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Vary: Cookie dá uma cópia por usuário e derruba o acerto da CDN. A proteção é private.
- s-maxage vale para todo cache compartilhado; CDN-Cache-Control fala só com a CDN. Purge por etiqueta atualiza na hora.
- stale-if-error mantém o site no ar com a origem fora. O gzip enfraquece a ETag: If-None-Match segue dando 304, If-Match falha.

## incidente-vary.log

{{quiz:c4-incident-1}}

## cdn.md

```md
# CDN, purge e ETag fraca
- **CDN-Cache-Control** (RFC 9213): só a CDN lê, e vale mais que o Cache-Control. O `s-maxage` pega todo cache compartilhado.
- **Purge por etiqueta** (Surrogate-Key, Cache-Tag) apaga tudo o que a tem, disparado pelo mesmo evento que invalida o Redis.
- **stale-while-revalidate** tira a espera do caminho normal. **stale-if-error** serve a cópia velha com a origem fora.
- ETag **forte** promete bytes iguais. **Fraca** (`W/`) promete conteúdo equivalente.
```

```notes
3 = "Um produto aparece no detalhe, nas listagens e na busca: ninguém lista todas as URLs."
5 = "Atrás do balanceador, cada pedido pode cair noutra instância. ETag que depende da máquina (data do arquivo, hora do build) não casa no If-None-Match, e volta 200."
```

```panel
kind = "text"
title = "Navegador 1 min, CDN 10 min"
lines = [
  "`Cache-Control: max-age=60`",
  "`CDN-Cache-Control: max-age=600`",
  "`Surrogate-Key: produto-42 lista-cafeteiras`",
]
```

```panel
kind = "table"
title = "Fraca contra forte"
header = ["Comparação", "Regra", "Quem usa"]
rows = [
  ["fraca", "ignora o `W/` dos dois lados", "If-None-Match (o 304)"],
  ["forte", "as duas fortes e iguais", "If-Match (escrita condicional)"],
]
```

## incidente-gzip.log

{{quiz:c4-incident-2}}
