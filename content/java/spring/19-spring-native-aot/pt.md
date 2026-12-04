+++
title = "Native image, AOT e CRaC"
npc = "Seu Gervásio Conserva"
hello = [
  "Conserva se faz no verão para abrir rápido no inverno.",
  "Mas o que foi para o pote não muda mais. Pôs pimenta demais, come com pimenta.",
]
after = "Decida antes, sirva rápido. E confira o rótulo do pote antes de fechar."

[techniques.build-time-profiles]
name = "Perfis decididos no build"
desc = "Com AOT, @Profile e condições valem como estavam no build: faça o build sem perfis, ou com os de produção passados ao process-aot."

[techniques.reflection-hint]
name = "Dica de reflexão"
desc = "Tipo lido por reflexão fora das assinaturas de controller precisa de @RegisterReflectionForBinding ou RuntimeHints, senão some do binário nativo."

[techniques.extracted-app-cache]
name = "Cache na app extraída"
desc = "O cache AOT do Boot só vale com a aplicação extraída (jarmode=tools), o mesmo JDK e o mesmo classpath do treino."
+++

# Dois relógios: subida e aquecimento

- Subida vai do processo nascer até o readiness. Aquecimento vem depois, até o JIT compilar o que é quente. Primeiro meço qual dói.
- Quatro ferramentas, cada uma corta um pedaço: AOT do Spring, cache AOT do JDK, CRaC e native image.
- Quanto mais rápido sobe, mais foi decidido antes e menos pode mudar depois.

## ideia.md

```md
# Dois relógios
- **Subida**: do processo nascer até o readiness. A **JVM** (Java Virtual Machine, Máquina Virtual Java) carrega classes, o Spring monta e cria os beans, abre o pool e o servidor.
- **Aquecimento**: depois, o **JIT** (Just-In-Time, Bem na Hora) compila os métodos quentes. Até lá, o p99 fica alto.
- Quatro ferramentas: o **AOT** (Ahead-Of-Time, Antes da Execução) do Spring, o cache AOT do **JDK** (Java Development Kit, Kit de Desenvolvimento Java), o **CRaC** (Coordinated Restore at Checkpoint, Restauração Coordenada a partir de Checkpoint) e o native image.
- **Quanto mais rápido sobe, mais foi decidido antes.**
- Escolho por quanto da vida do processo é subida: serviço ligado semanas fica na JVM. Processo que nasce e morre por pedido vai para nativo ou snapshot.
```

```notes
4 = "Conexões com o banco e o servidor web, nenhuma técnica corta."
```

```panel
kind = "table"
title = "O mapa do mestre"
header = ["Técnica", "Corta", "Preço"]
rows = [
  ["AOT do Spring", "análise de configuração", "mundo fechado"],
  ["cache AOT do JDK", "carga de classes; no 25, parte do aquecimento", "treino no build, mesmo JDK"],
  ["CRaC", "quase toda a subida", "JDK especial, só Linux, segredos"],
  ["native image", "subida e aquecimento", "build lento, pico menor"],
]
```

## incidente-autoscaling.log

{{quiz:c1-incident-1}}

# AOT do Spring: decidir no build

- O process-aot sobe o contexto no build só até as definições e gera o código que registra os beans. Os beans ainda são criados na subida.
- Mundo fechado: @Profile e @ConditionalOnProperty valem com o ambiente do build, e viram código fixo.
- Propriedade de valor (URL, timeout) continua valendo.

## ideia.md

```md
# Decidir no build
- O `process-aot` sobe o contexto no build só até as definições de beans, sem criar nenhum.
- Gera código que **registra** cada definição com fornecedor direto (`MinhaConfig::new`), os proxies **CGLIB** (Code Generation Library, Biblioteca de Geração de Código) e as dicas para o GraalVM.
- No native image esse código é obrigatório. Na JVM, só com `-Dspring.aot.enabled=true`.
- **Mundo fechado**: `@Profile` e `@ConditionalOnProperty` são avaliados com o ambiente do build e viram código fixo.
```

```notes
4 = "O ganho na JVM sozinho é moderado. Costuma vir junto com o cache AOT ou com o nativo."
```

```panel
kind = "flow"
title = "Build e subida"
steps = [
  "Build: varre e avalia as condições",
  "Build: gera o código de registro",
  "Subida: só executa a lista pronta",
]
```

## MundoFechado.java

```java
import java.util.List;
import java.util.Set;

public class MundoFechado {
    // perfil null = bean sem @Profile
    record Bean(String nome, String perfil) {}

    static final List<Bean> CODIGO = List.of(
        new Bean("PedidoService", null),
        new Bean("DadosDeExemplo", "dev"));

    // avalia os @Profile com os perfis dados
    static List<String> avaliar(Set<String> ativos) {
        return CODIGO.stream()
            .filter(b -> b.perfil() == null
                || ativos.contains(b.perfil()))
            .map(Bean::nome).toList();
    }

    public static void main(String[] args) {
        var dev = Set.of("dev");
        System.out.println("sem AOT, sobe com dev: "
            + avaliar(dev));

        // AOT: a decisão vira código no build
        var gerado = avaliar(Set.of());
        System.out.println("build sem perfil gera: "
            + gerado);
        System.out.println("com AOT, sobe com dev: "
            + gerado);

        // build herdou o perfil dev do pipeline
        var gerado2 = avaliar(dev);
        System.out.println("build com dev gera: "
            + gerado2);
        System.out.println("produção, sem perfil: "
            + gerado2);
    }
}
```

```output
sem AOT, sobe com dev: [PedidoService, DadosDeExemplo]
build sem perfil gera: [PedidoService]
com AOT, sobe com dev: [PedidoService]
build com dev gera: [PedidoService, DadosDeExemplo]
produção, sem perfil: [PedidoService, DadosDeExemplo]
```

```notes
26 = "A decisão vira código: o build não tinha perfil."
33 = "O caso real: o build herdou SPRING_PROFILES_ACTIVE=dev de um passo de testes."
```

## incidente-redis.log

{{quiz:c2-incident-1}}

# Native image: só entra o que a análise alcança

- O native-image compila em código de máquina o que alcança a partir do main. Reflexão, recursos, proxies e serialização precisam de dica.
- O erro só aparece no binário: o CI roda a suíte em modo nativo, e o agente do GraalVM acha as dicas que faltam.
- Nativo ganha em subida e memória. O pico da JVM aquecida costuma ser maior.

## ideia.md

```md
# Só entra o que a análise alcança
- O native-image parte do `main` e compila em código de máquina tudo o que alcança. Sem JVM e sem JIT: sobe em fração de segundo, usa menos memória e não aquece.
- Reflexão, recursos, proxies e serialização a análise não vê: precisam de dica.
- O AOT do Spring gera as dicas dos beans e controllers. O resto é um `RuntimeHintsRegistrar` com `@ImportRuntimeHints`, ou `@RegisterReflectionForBinding`.
- O **CI** (Continuous Integration, Integração Contínua) roda a suíte em modo nativo. O agente do GraalVM, na JVM, acha o que falta.
```

```notes
3 = "Um **DTO** (Data Transfer Object, Objeto de Transferência de Dados) lido só dentro de um método não aparece em assinatura nenhuma."
```

```panel
kind = "table"
title = "O preço do nativo"
header = ["Preço", "Detalhe"]
rows = [
  ["build", "minutos e muita memória; o desenvolvimento segue na JVM"],
  ["binário", "um por sistema e arquitetura, sem compilação cruzada"],
  ["GC e PGO", "o Community usa Serial GC. G1 e **PGO** (Profile-Guided Optimization, Otimização Guiada por Perfil), só no Oracle GraalVM"],
  ["pico", "geralmente abaixo da JVM aquecida"],
]
```

## incidente-json-vazio.log

{{quiz:c3-incident-1}}

## Dicas.java

```java
import org.springframework.aot.hint.*;
import org.springframework.aot.hint.predicate.*;

public class Dicas {
    record FreteExpresso() {}
    record Cotacao(String cep, double valor) {}

    static class Registro
            implements RuntimeHintsRegistrar {
        public void registerHints(RuntimeHints h,
                ClassLoader cl) {
            h.resources()
                .registerPattern("tabelas/frete-*.csv");
            h.reflection().registerType(
                FreteExpresso.class, MemberCategory
                    .INVOKE_PUBLIC_CONSTRUCTORS);
        }
    }

    public static void main(String[] args) {
        var h = new RuntimeHints();
        new Registro().registerHints(h, null);
        var res = RuntimeHintsPredicates.resource();
        var ref = RuntimeHintsPredicates.reflection();
        var csv = "tabelas/frete-sp.csv";
        System.out.println("recurso: "
            + res.forResource(csv).test(h));
        System.out.println("FreteExpresso: "
            + ref.onType(FreteExpresso.class).test(h));
        System.out.println("Cotacao: "
            + ref.onType(Cotacao.class).test(h));

        new BindingReflectionHintsRegistrar()
            .registerReflectionHints(h.reflection(),
                Cotacao.class);
        System.out.println("Cotacao com binding: "
            + ref.onType(Cotacao.class).test(h));
    }
}
```

```output
recurso: true
FreteExpresso: true
Cotacao: false
Cotacao com binding: true
```

```notes
30 = "Este teste roda em segundos na JVM. Ele confere a dica que você escreveu, não descobre a que você esqueceu."
33 = "É o que o `@RegisterReflectionForBinding` usa por baixo."
```

# Cache AOT do JDK: mesma JVM, classes prontas

- O cache guarda, de uma execução de treino, as classes lidas, carregadas e ligadas (no JDK 25, também perfis). A JVM segue a mesma.
- No Boot: app extraída, treino com spring.context.exit=onRefresh, produção com -XX:AOTCache.
- Só vale com o mesmo JDK até o patch e classpath compatível. Senão a JVM sobe sem ele, calada: em homologação, AOTMode=on.

## ideia.md

```md
# Mesma JVM, classes prontas
- O cache AOT (Projeto Leyden) guarda, de uma execução de treino, as classes já lidas, carregadas e ligadas. No JDK 25, também perfis de métodos, para o JIT começar mais cedo.
- Não é código compilado nem snapshot de memória. A JVM é a mesma: JIT, todos os coletores, todas as ferramentas.
- No Boot, com Java 25: extraio o jar, treino no build com `-XX:AOTCacheOutput=app.aot -Dspring.context.exit=onRefresh`, e a produção sobe com `-XX:AOTCache=app.aot`, também da pasta extraída: o cache não funciona com o fat jar.
- Só vale com o mesmo JDK (até o patch), o mesmo sistema operacional e arquitetura e um classpath compatível. Senão a JVM avisa e sobe sem ele.
- Em homologação, `-XX:AOTMode=on` falha em vez de degradar calado.
```

```notes
2 = "A **JEP** (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 483 mediu o Spring PetClinic: de 4,5 s para 2,6 s, 42% menos."
4 = "Abaixo do Java 25, o Boot recomenda **CDS** (Class Data Sharing, Compartilhamento de Dados de Classes). Bean que conecta no banco ao nascer tenta conectar no treino."
```

```panel
kind = "flow"
title = "Do build à produção"
caption = "Com Buildpacks: `BP_JVM_AOTCACHE_ENABLED=true`."
steps = [
  "Extrair o jar",
  "Treino: sobe o contexto e sai",
  "Produção com `-XX:AOTCache`",
]
```

## incidente-patch-jdk.log

{{quiz:c4-incident-1}}

# CRaC e a hora de escolher

- O CRaC grava a memória de uma JVM de pé e restaura dali, com JIT. O onRefresh volta fria; o jcmd numa aplicação aquecida volta quente.
- O snapshot contém tudo o que a JVM leu, inclusive segredos. E @Scheduled(fixedRate) dispara as rodadas perdidas.
- Escolho por quanto da vida do processo é subida: serverless e escala a zero, nativo ou CRaC; Kubernetes ligado, cache AOT.

## ideia.md

```md
# Salvar o jogo
- O CRaC grava a memória de uma JVM em execução (com o **CRIU**, Checkpoint/Restore In Userspace, Checkpoint e Restauração no Espaço do Usuário) e restaura dali. É HotSpot completa, com JIT. Só Linux, e JDK com CRaC.
- *Coordinated*: arquivos e sockets fecham antes do checkpoint e reabrem depois. O Spring faz isso com `Lifecycle.stop` e `start`. Recurso seu precisa de `SmartLifecycle` ou `org.crac.Resource`.
- `onRefresh`: checkpoint no pipeline, sem tráfego. Pula a subida, não o aquecimento.
- `jcmd JDK.checkpoint` numa aplicação aquecida: volta quente, ao custo de rodar tráfego no build.
- O snapshot contém tudo o que a JVM leu, inclusive segredos.
- Entre checkpoint e restore o relógio salta. `@Scheduled(fixedRate)` conta rodadas pelo relógio e roda de uma vez as que ficaram para trás; `fixedDelay` e `cron` não acumulam.
```

```panel
kind = "table"
title = "Qual escolher"
header = ["Cenário", "Primeira escolha", "Por quê"]
rows = [
  ["serverless", "native image", "a partida a frio vira latência, e a memória vira custo"],
  ["escala a zero", "nativo ou CRaC", "a 1ª requisição espera a subida inteira"],
  ["Kubernetes sempre ligado", "JVM com cache AOT", "mantém JIT e ferramentas"],
  ["longa duração, carga alta", "JVM padrão", "pico e diagnóstico pesam mais"],
  ["CLI ou job curto", "native image", "dura menos que o aquecimento"],
]
```

## armadilha.java

{{quiz:c5-trap-1}}

# Mais fundo: o que o entrevistador cava

- O C2 compila depois de ver o tráfego real, especula e desotimiza se errar. O código AOT não pode apostar.
- Checkpoint no onRefresh pula a subida, não o aquecimento. Para voltar quente, só sob demanda numa JVM aquecida.
- O AOT não transforma o que só existe em runtime, como registerSingleton. O teste de predicados confere só a dica que você escreveu.

## jit-vs-aot.md

```md
# Por que o JIT ganha no pico
- O compilador AOT do nativo gera código que serve para qualquer entrada, sem ter visto nenhuma.
- O C2 da JVM compila depois de ver o tráfego real: faz inline da única implementação e corta o ramo que nunca rodou, deixando uma guarda barata.
- Se a aposta falha, a JVM **desotimiza**: volta a interpretar e recompila com o perfil novo.
- O código AOT não tem como voltar atrás. O PGO do Oracle GraalVM encurta a distância.
```

```panel
kind = "table"
title = "C2 e o compilador do nativo"
header = ["", "C2 da JVM", "Compilador do nativo"]
rows = [
  ["Vê o tráfego real?", "sim", "não"],
  ["Especula?", "sim", "não"],
  ["Volta atrás?", "sim, desotimiza", "não"],
]
```

```panel
kind = "list"
title = "O que o AOT do Spring não transforma"
items = [
  "Bean registrado em runtime, com lambda ou `registerSingleton`: no build não existe definição para virar código.",
  "Por isso declare `@Bean` simples, com o tipo mais preciso: o AOT não tem a instância para descobrir o tipo real.",
]
```

## incidente-restore-frio.log

{{quiz:c6-incident-1}}
