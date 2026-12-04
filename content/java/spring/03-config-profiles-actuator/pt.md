+++
title = "Configuração, perfis e Actuator"
npc = "Seu Policarpo Regador"
hello = [
  "A água chega de todo lado: chuva, mangueira, poço.",
  "Quando duas fontes molham o mesmo canteiro, eu sei qual manda.",
]
after = "Antes de culpar o YAML, pergunte ao /actuator/env de onde veio a água."

[techniques.strongest-source-wins]
name = "A fonte mais forte vence"
desc = "Argumento, -D e variável de ambiente vencem qualquer arquivo; perfil só desempata entre arquivos, e o último ativo ganha."

[techniques.typed-properties]
name = "Propriedades tipadas e validadas"
desc = "@ConfigurationProperties com @Validated num record: valor errado ou ausente barra a subida, sem padrão silencioso."

[techniques.internal-actuator-port]
name = "Actuator em porta interna"
desc = "Exponha endpoints um a um, numa management.server.port fora do balanceador e com Spring Security, nunca include \"*\"."
+++

# Quem manda no valor

- O Environment é uma lista ordenada de fontes: para cada chave, a primeira que a define vence.
- Da mais forte para a mais fraca: argumento --, propriedade -D, variável de ambiente e só então os arquivos. Perfil só desempata entre arquivos.
- Valor de produção diferente do YAML? Pergunto ao /actuator/env/<chave> qual fonte venceu.

## ideia.md

```md
# Quem manda no valor
- O **Environment** é uma lista ordenada: a primeira fonte que define a chave vence.
- Ordem: argumento `--`, depois `-D` (propriedade do sistema da **JVM**, Java Virtual Machine, Máquina Virtual Java), depois variável de ambiente, e só então os arquivos **YAML** (YAML Ain't Markup Language, YAML Não É Linguagem de Marcação).
- Entre arquivos, **fora do jar vence dentro**, e o de perfil vence o base.
- Entre perfis ativos, o **último da lista** ganha.
```

```notes
3 = "É ordem por TIPO de fonte, não por especificidade: o perfil prod não é mais forte que uma variável."
5 = "Com prod,eu vale o eu. Trocar para eu,prod inverte, e já derrubou deploy de quem reordenou a variável."
```

```panel
kind = "flow"
title = "Da mais forte para a mais fraca"
caption = "A ordem completa tem mais itens; estas são as do dia a dia."
steps = [
  "--pix.timeout=1s",
  "-Dpix.timeout=9s",
  "PIX_TIMEOUT=2s",
  "./config/application.yml",
  "application-prod.yml",
  "application.yml",
]
```

## Fontes.java

```java
import java.util.List;
import java.util.Map;

public class Fontes {
    record Fonte(String nome,
                 Map<String, String> v) {}

    // PIX_LIMITEDIARIO -> pix.limitediario
    static String daEnv(String nome) {
        return nome.toLowerCase().replace('_', '.');
    }

    public static void main(String[] args) {
        String env = daEnv("PIX_TIMEOUT");
        // da mais forte para a mais fraca
        var fontes = List.of(
            new Fonte("argumento --", Map.of()),
            new Fonte("-D do sistema", Map.of()),
            new Fonte("variável de ambiente",
                Map.of(env, "2s")),
            new Fonte("application-prod.yml",
                Map.of("pix.timeout", "3s")),
            new Fonte("application.yml",
                Map.of("pix.timeout", "5s")));

        boolean venceu = false;
        for (Fonte f : fontes) {
            String val = f.v().get("pix.timeout");
            if (val == null) continue;
            System.out.println((venceu
                ? "sombreado " : "VENCE     ")
                + val + " <- " + f.nome());
            venceu = true;
        }
    }
}
```

```output
VENCE     2s <- variável de ambiente
sombreado 3s <- application-prod.yml
sombreado 5s <- application.yml
```

```notes
9 = "Simplificado: o binder do Spring também tira hífens, por isso PIX_LIMITEDIARIO casa com limite-diario (cap. 3)."
19 = "No Spring, esta fonte se chama systemEnvironment. A do -D se chama systemProperties."
```

## incidente-env.log

{{quiz:c1-incident-1}}

# Perfil é kit local, não ambiente

- Perfil liga arquivos application-<perfil>.yml, documentos com on-profile e beans com @Profile.
- Serve para diferenças de desenvolvimento e teste: banco local, SQL no console, um cliente falso.
- Um perfil por ambiente com URL e senha é anti-pattern. O mesmo artefato roda em todo lugar, e o ambiente traz o que muda.

## ideia.md

```md
# O perfil liga um kit
- Um perfil liga um arquivo, um documento YAML com `spring.config.activate.on-profile` ou um `@Profile`.
- Serve para o local e os testes: banco em Docker, **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) no console, cliente falso.
- Anti-pattern: `application-hml.yml` e `application-prod.yml` com valores reais.
- O mesmo jar roda em todo ambiente. A variável de ambiente já vence o arquivo: use isso a seu favor.
```

```notes
2 = "spring.profiles.group junta vários sob um nome: local ativa local-db e sql-log de uma vez."
```

```panel
kind = "table"
title = "Perfil serve ou não serve"
header = ["Serve", "Não serve"]
rows = [
  ["banco local em Docker", "**URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) do banco de produção"],
  ["SQL no console da sua máquina", "senha de qualquer ambiente"],
  ["cliente falso do **PSP** (Prestador de Serviços de Pagamento) com `@Profile(\"local\")`", "um arquivo por ambiente que o jar carrega"],
]
```

## armadilha.yml

{{quiz:c2-trap-1}}

# Propriedades tipadas e validadas

- @ConfigurationProperties liga um prefixo a um record tipado: Duration aceita 5s e 500ms.
- Com @Validated, valor ausente ou inválido impede a subida: o deploy para no canary, não às 3h da manhã.
- @Value com chave errada e valor padrão cai no padrão em silêncio. Relaxed binding: limite-diario, limiteDiario, PIX_LIMITEDIARIO.

## ideia.md

```md
# Propriedades tipadas
- `@Value` espalha chaves em string pelo código.
- `@ConfigurationProperties("pix")` num **record** liga o prefixo inteiro e converte `Duration` e listas.
- Com `@Validated`, **falhar na subida é bom**.
- **Relaxed binding**: a mesma chave se escreve de quatro jeitos.
```

```notes
3 = "Registre com @ConfigurationPropertiesScan na classe principal. O record vem pronto por injeção no construtor."
```

```panel
kind = "table"
title = "Como escrever pix.limite-diario"
header = ["Onde", "Como"]
rows = [
  ["application.yml", "`pix.limite-diario`"],
  ["Java", "`limiteDiario`"],
  ["variável de ambiente", "`PIX_LIMITEDIARIO`"],
  ["lista por variável", "`PIX_CHAVES_0_` para `pix.chaves[0]`"],
]
```

## Binding.java

```java
import java.time.Duration;
import java.util.Map;
import org.springframework.boot.context.properties.bind.*;
import org.springframework.core.env.*;

public class Binding {
    record PixProps(Duration timeout, int limiteDiario) {}

    static void ligar(String timeout) {
        var fonte = new SystemEnvironmentPropertySource(
            "systemEnvironment", Map.of(
                "PIX_TIMEOUT", timeout,
                "PIX_LIMITEDIARIO", "50"));
        var env = new StandardEnvironment();
        env.getPropertySources().addFirst(fonte);
        try {
            var p = Binder.get(env)
                .bind("pix", PixProps.class).get();
            System.out.println("timeout=" + p.timeout()
                + " limiteDiario=" + p.limiteDiario());
        } catch (Exception e) {
            Throwable c = e;
            while (c.getCause() != null) c = c.getCause();
            var msg = c.getMessage();
            System.out.println("falhou: " + msg);
        }
    }

    public static void main(String[] args) {
        ligar("500ms");
        ligar("abc");
    }
}
```

```output
timeout=PT0.5S limiteDiario=50
falhou: 'abc' is not a valid duration
```

```notes
17 = "É o mesmo Binder que o Boot usa para @ConfigurationProperties."
21 = "Na aplicação, isso vira APPLICATION FAILED TO START, com a fonte que trouxe o valor."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Actuator: saúde certa, porta fechada

- O /actuator/health agrega indicadores. Os grupos liveness e readiness viram probes do Kubernetes.
- Liveness pergunta "travei, me reinicie?" e só olha o estado interno. Readiness pergunta "posso receber tráfego?" e pode incluir o banco.
- Por HTTP só o health vem exposto. Listo os endpoints um a um, uso porta interna com Security e nunca include "*".

## ideia.md

```md
# Saúde certa, porta fechada
- O **health** agrega indicadores. Os grupos `liveness` e `readiness` são os probes.
- Liveness falhou: o Kubernetes **reinicia**. Readiness falhou: ele **tira do Service**.
- Banco no liveness transforma uma queda do banco em restart de todos os pods juntos.
- Métricas saem em `/actuator/prometheus`, pelo Micrometer.
- Exposição segura: lista explícita, porta própria e Security.
```

```notes
2 = "Um HealthIndicator próprio deve ser barato e ter timeout curto: o health é chamado a cada poucos segundos."
3 = "Fora do Kubernetes, ligue com management.endpoint.health.probes.enabled=true."
```

```panel
kind = "table"
title = "O que cada endpoint arrisca"
header = ["Endpoint", "Exposto no padrão?", "Risco"]
rows = [
  ["`health`", "sim", "detalhes só com show-details"],
  ["`info`, `metrics`, `prometheus`", "não", "seguros na rede interna"],
  ["`env`, `configprops`", "não", "valores mascarados, mas mapeiam as fontes"],
  ["`loggers`", "não", "POST muda o nível de log em execução"],
  ["`heapdump`", "não", "o heap tem senhas e tokens"],
]
```

## incidente-liveness.log

{{quiz:c4-incident-1}}

## armadilha.yml

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- Um -D escondido em JAVA_TOOL_OPTIONS vence o arquivo, e a JVM avisa com "Picked up" na partida.
- @PropertySource perde para o application.yml e entra tarde para logging.*. Variável de ambiente é copiada quando o processo nasce.
- spring.config.import traz segredos. Segredo obrigatório vai sem optional:. Desde o Boot 3.4, exposição e acesso são camadas separadas.

## incidente-tool-options.log

{{quiz:c5-incident-1}}

## segredos.md

```md
# Segredo vem de fora
- `spring.config.import` traz configuração de outro lugar.
- `configtree:/etc/secrets/`: o nome do arquivo é a chave e o conteúdo é o valor. Serve para um Secret do Kubernetes montado.
- `vault://` e `aws-parameterstore:` vêm do Spring Cloud. AWS é Amazon Web Services, Serviços Web da Amazon.
- Com `optional:`, local ausente passa. Sem ele, `ConfigDataLocationNotFoundException` para a subida.
- Variável de ambiente é copiada para o processo quando ele nasce. Depois disso, nada de fora a altera.
```

```panel
kind = "list"
title = "Onde o @PropertySource fica"
items = [
  "abaixo do application.yml",
  "acima só dos default properties",
  "lido no refresh do contexto, tarde para `logging.*`",
]
```

```panel
kind = "table"
title = "Actuator: camadas separadas (Boot 3.4+)"
header = ["Chave", "Decide"]
rows = [
  ["`management.endpoints.web.exposure.include`", "se o endpoint aparece por HTTP"],
  ["`management.endpoint.<id>.access`", "`none`, `read-only` (sem operações de escrita) ou `unrestricted`"],
  ["`management.endpoint.<id>.enabled`", "modelo antigo, trocado pelo access"],
]
```

## armadilha.yml

{{quiz:c5-trap-1}}
