+++
title = "AWS para backend"
npc = "Capitã Eclusa"
hello = [
  "Alto lá! Ninguém atraca no meu estaleiro sem passar pela portaria.",
  "Cada cais tem a lista de quem pode entrar. E a minha lista de proibidos ninguém fura.",
]
after = "Nome na lista de proibidos, porta fechada. Nem o almirante passa."

[techniques.explicit-deny-wins]
name = "Deny explícito vence"
desc = "O que nunca deve acontecer ganha um Deny explícito: nenhum Allow, nem AdministratorAccess, passa por cima dele."

[techniques.generous-visibility-timeout]
name = "Visibilidade acima do pior caso"
desc = "Visibility timeout maior que o processamento mais lento (ou estendido durante ele), para a mensagem não voltar à fila no meio do trabalho."

[techniques.source-security-group]
name = "Security group como origem"
desc = "O banco aceita a porta 5432 só de quem tem o sg-app, nunca de 0.0.0.0/0; a regra vale mesmo com IPs que mudam."
+++

# O caminho do POST até o banco

- Só o ALB fica na subnet pública; task e banco, nas privadas.
- O security group só permite, cita outro security group e descarta em silêncio: sem regra, o pool espera 30 s.

## ideia.md

```md
# O caminho do POST até o banco
- Na **AWS** (Amazon Web Services, Serviços Web da Amazon), uma região tem várias **AZs** (Availability Zone, Zona de Disponibilidade): data centers com rede própria.
- A **VPC** (Virtual Private Cloud, Nuvem Privada Virtual) é a sua rede, dividida em subnets por zona. Subnet **pública** tem rota para o internet gateway.
- Só o **ALB** (Application Load Balancer, Balanceador de Carga de Aplicação) fica nas públicas.
- A task do **ECS** (Elastic Container Service, Serviço de Contêineres Elástico) e o **RDS** (Relational Database Service, Serviço de Banco Relacional) ficam nas **privadas**, sem IP público.
- **Security group** só permite, guarda estado e pode citar outro security group como origem.
- O que não tem regra **some em silêncio**.
```

```notes
5 = "Privada até o SQS (Simple Queue Service, Serviço de Fila Simples) exige NAT (Network Address Translation, Tradução de Endereços de Rede) ou VPC endpoint. O NAT cobra por GB."
```

```panel
kind = "flow"
title = "O POST /pedidos, seta por seta"
caption = "Cada seta tem uma regra; a origem é um security group, não um IP. "
steps = [
  "cliente",
  "Route 53",
  "internet gateway",
  "ALB (pública)",
  "task ECS (privada)",
  "RDS (privada)",
]
```

## incidente-sg.log

{{quiz:c1-incident-1}}

# Quem pode fazer o quê: IAM

- O IAM avalia em três passos: Deny que casa nega; senão Allow que casa permite; senão nega.
- Não existe ordem entre políticas: nem AdministratorAccess passa por cima de um Deny.
- O serviço assume uma role e recebe credencial temporária, nunca access key no código.
- A execution role age antes do código (imagem, logs, segredos); a task role é a do código.

## ideia.md

```md
# Quem pode fazer o quê
- Toda chamada passa pelo **IAM** (Identity and Access Management, Gerenciamento de Identidade e Acesso).
- Três passos: um **Deny** que casa nega; senão, um **Allow** que casa permite; senão, nega.
- O serviço assume uma **role** e recebe credencial temporária. Nunca access key no código.
- A **task role** é a do seu código. A **execution role** age antes dele: puxa a imagem do **ECR** (Elastic Container Registry, Registro de Contêineres Elástico) e manda logs.
- **Menor privilégio**: ações e **ARNs** (Amazon Resource Name, Nome de Recurso da Amazon) específicos, nunca `s3:*` em `*`.
```

```notes
3 = "Uma política de bucket pode negar quem não chega pelo VPC endpoint (aws:SourceVpce): protege até de chave vazada."
```

```panel
kind = "list"
title = "A ordem do IAM"
caption = "Na mesma conta, basta um Allow na identidade OU no recurso."
items = [
  "1. Deny casa? **Nega.**",
  "2. Allow casa? **Permite.**",
  "3. Nada casou? **Nega.**",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-ecs.log

{{quiz:c2-incident-1}}

# A fila entrega pelo menos uma vez

- O SQS standard entrega pelo menos uma vez: receber esconde a mensagem, e só apagar a tira.
- Passou do visibility timeout sem apagar, ela volta e o trabalho roda duas vezes.
- Correção: timeout acima do pior caso e consumidor idempotente pelo id do pedido.
- A DLQ recebe a mensagem após maxReceiveCount recebimentos, não quando o timeout estoura.

## ideia.md

```md
# A fila entrega pelo menos uma vez
- Como a bandeja da cozinha: o prato pego some da bandeja por um tempo, o **visibility timeout** (30 s por padrão).
- O SQS standard entrega **pelo menos uma vez**, sem ordem garantida.
- Terminou? **Apague**. Se não apagar a tempo, a mensagem volta para outro consumidor.
- Falha sempre? Vai para a **DLQ** (Dead-Letter Queue, Fila de Mensagens Mortas) após `maxReceiveCount` recebimentos.
- Trabalho duplicado é normal: o consumidor é **idempotente**, pela chave natural (id do pedido).
```

```notes
4 = "@SqsListener do Spring Cloud AWS 3: apaga se o método termina sem exceção."
```

```panel
kind = "table"
title = "standard x FIFO"
caption = "Nenhuma das duas dispensa o consumidor idempotente."
header = ["", "standard", "FIFO"]
rows = [
  ["Ordem", "sem garantia", "por grupo de mensagens"],
  ["Deduplicação", "nenhuma", "de envios, numa janela de 5 minutos"],
  ["Vazão", "quase sem limite", "menor"],
]
```

## Fila.java

```java
public class Fila {
    // SQS: quem recebe deixa a mensagem invisível
    // por "vis" segundos; se não apagar, ela volta.
    static int entregas(int duracao, int vis) {
        int n = 0, visivelEm = 0;
        int apagaEm = Integer.MAX_VALUE;
        for (int t = 0; t <= 120; t++) {
            if (t == apagaEm) break; // apagada
            if (t < visivelEm) continue;
            n++; // um consumidor recebe
            visivelEm = t + vis;
            apagaEm = Math.min(apagaEm, t + duracao);
            System.out.println("  t=" + t
                + "s entrega " + n);
        }
        return n;
    }

    static void caso(int duracao, int vis) {
        System.out.println("processa em " + duracao
            + " s, visibilidade " + vis + " s:");
        int n = entregas(duracao, vis);
        System.out.println("  notas emitidas: " + n);
    }

    public static void main(String[] args) {
        caso(12, 30);
        caso(45, 30); // passou do timeout
        caso(45, 90); // timeout > pior caso
    }
}
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
11 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
28 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento."
```

```python name=fila.py
# SQS: quem recebe deixa a mensagem invisível
# por "vis" segundos; se não apagar, ela volta.
def entregas(duracao: int, vis: int) -> int:
    n = 0
    visivel_em = 0
    apaga_em = float("inf")
    for t in range(121):
        if t == apaga_em:
            break  # apagada
        if t < visivel_em:
            continue
        n += 1  # um consumidor recebe
        visivel_em = t + vis
        apaga_em = min(apaga_em, t + duracao)
        print(f"  t={t}s entrega {n}")
    return n


def cenario(duracao: int, vis: int) -> None:
    print(f"processa em {duracao} s, visibilidade {vis} s:")
    n = entregas(duracao, vis)
    print(f"  notas emitidas: {n}")


cenario(12, 30)
cenario(45, 30)  # passou do timeout
cenario(45, 90)  # timeout > pior caso
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
13 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
14 = "No boto3, quem apaga é você: `delete_message`."
15 = "2ª entrega no ApproximateReceiveCount: sinal de processamento lento ou que falhou."
```

```go name=fila.go
package main

import "fmt"

// SQS: quem recebe deixa a mensagem invisível
// por "vis" segundos; se não apagar, ela volta.
func entregas(duracao, vis int) int {
	n, visivelEm := 0, 0
	apagaEm := -1 // nada agendado ainda
	for t := range 121 {
		if t == apagaEm {
			break // apagada
		}
		if t < visivelEm {
			continue
		}
		n++ // um consumidor recebe
		visivelEm = t + vis
		if apagaEm < 0 {
			apagaEm = t + duracao
		}
		fmt.Printf("  t=%ds entrega %d\n", t, n)
	}
	return n
}

func caso(duracao, vis int) {
	fmt.Printf("processa em %d s, visibilidade %d s:\n",
		duracao, vis)
	fmt.Println("  notas emitidas:", entregas(duracao, vis))
}

func main() {
	caso(12, 30)
	caso(45, 30) // passou do timeout
	caso(45, 90) // timeout > pior caso
}
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
17 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
35 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento."
```

```typescript name=fila.ts
// SQS: quem recebe deixa a mensagem invisível
// por "vis" segundos; se não apagar, ela volta.
function entregas(duracao: number, vis: number): number {
  let n = 0;
  let visivelEm = 0;
  let apagaEm = Infinity;
  for (let t = 0; t <= 120 && t < apagaEm; t++) {
    if (t < visivelEm) continue;
    n++; // um consumidor recebe
    visivelEm = t + vis;
    apagaEm = Math.min(apagaEm, t + duracao);
    console.log(`  t=${t}s entrega ${n}`);
  }
  return n;
}

function cenario(duracao: number, vis: number): void {
  console.log(`processa em ${duracao} s, ` +
    `visibilidade ${vis} s:`);
  const n = entregas(duracao, vis);
  console.log(`  notas emitidas: ${n}`);
}

cenario(12, 30);
cenario(45, 30); // passou do timeout
cenario(45, 90); // timeout > pior caso
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
9 = "Receber esconde a mensagem e não apaga: a fila não faz ideia de que o consumidor ainda está ocupado."
21 = "Uma segunda entrega aparece em ApproximateReceiveCount: sinal cedo de que o processamento está lento."
```

```kotlin name=fila.kt
// SQS: quem recebe deixa a mensagem invisível
// por "vis" segundos; se não apagar, ela volta.
fun entregas(duracao: Int, vis: Int): Int {
    var n = 0
    var visivelEm = 0
    var apagaEm = Int.MAX_VALUE
    for (t in 0..120) {
        if (t == apagaEm) break // apagada
        if (t < visivelEm) continue
        n++ // um consumidor recebe
        visivelEm = t + vis
        apagaEm = minOf(apagaEm, t + duracao)
        println("  t=${t}s entrega $n")
    }
    return n
}

fun main() {
    // 12 s cabe; 45 s estoura; visibilidade > pior caso
    val casos = listOf(12 to 30, 45 to 30, 45 to 90)
    for ((duracao, vis) in casos) {
        println("processa em $duracao s, visibilidade $vis s:")
        val n = entregas(duracao, vis)
        println("  notas emitidas: $n")
    }
}
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
11 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
24 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento."
```

```csharp name=Fila.cs
Cenario(12, 30);
Cenario(45, 30); // passou do timeout
Cenario(45, 90); // timeout > pior caso

static void Cenario(int duracao, int vis)
{
    Console.WriteLine(
        $"processa em {duracao} s, visibilidade {vis} s:");
    var n = Entregas(duracao, vis);
    Console.WriteLine($"  notas emitidas: {n}");
}

// SQS: quem recebe deixa a mensagem invisível
// por "vis" segundos; se não for apagada, ela volta.
static int Entregas(int duracao, int vis)
{
    int n = 0, visivelEm = 0, apagarEm = int.MaxValue;
    // t == apagarEm quer dizer que o consumidor apagou
    for (var t = 0; t <= 120 && t != apagarEm; t++)
    {
        if (t < visivelEm) continue;
        n++; // um consumidor recebe
        visivelEm = t + vis;
        apagarEm = Math.Min(apagarEm, t + duracao);
        Console.WriteLine($"  t={t}s entrega {n}");
    }
    return n;
}
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
2 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento."
23 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
24 = "No .NET, é o seu código que apaga: `DeleteMessageAsync`."
```

```ruby name=fila.rb
# SQS: quem recebe deixa a mensagem invisível
# por "vis" segundos; se não apagar, ela volta.
def entregas(duracao, vis)
  apaga_em = duracao # o primeiro consumidor termina aqui
  recebimentos = 0.step(by: vis, to: 120).take_while { it < apaga_em }
  recebimentos.each.with_index(1) do |t, n|
    puts "  t=#{t}s entrega #{n}"
  end
  recebimentos.size
end

def cenario(duracao, vis)
  puts "processa em #{duracao} s, visibilidade #{vis} s:"
  puts "  notas emitidas: #{entregas(duracao, vis)}"
end

cenario(12, 30)
cenario(45, 30) # passou do timeout
cenario(45, 90) # timeout > pior caso
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
4 = "`Aws::SQS::QueuePoller` apaga após um bloco sem erro."
5 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
7 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento."
```

```cpp name=fila.cpp
#include <algorithm>
#include <climits>
#include <print>

// SQS: quem recebe deixa a mensagem invisível
// por "vis" segundos; se não apagar, ela volta.
int deliveries(int duration, int vis) {
    int count = 0;
    int visible_at = 0;
    int delete_at = INT_MAX;
    for (int t = 0; t <= 120 && t != delete_at; t++) {
        if (t < visible_at) {
            continue;
        }
        count++; // um consumidor recebe
        visible_at = t + vis;
        delete_at = std::min(delete_at, t + duration);
        std::println("  t={}s entrega {}", t, count);
    }
    return count;
}

void scenario(int duration, int vis) {
    std::println("processa em {} s, visibilidade {} s:", duration, vis);
    int count = deliveries(duration, vis);
    std::println("  notas emitidas: {}", count);
}

int main() {
    scenario(12, 30);
    scenario(45, 30); // passou do timeout
    scenario(45, 90); // timeout > pior caso
}
```

```output
processa em 12 s, visibilidade 30 s:
  t=0s entrega 1
  notas emitidas: 1
processa em 45 s, visibilidade 30 s:
  t=0s entrega 1
  t=30s entrega 2
  notas emitidas: 2
processa em 45 s, visibilidade 90 s:
  t=0s entrega 1
  notas emitidas: 1
```

```notes
16 = "Receber esconde, não apaga: o SQS não sabe que o consumidor ainda trabalha."
17 = "Num consumidor real, o seu código chama `DeleteMessage` só depois que o trabalho dá certo."
18 = "O SQS conta ApproximateReceiveCount: a 2ª entrega já é sinal de processamento lento ou com falha."
```

## incidente-nota.log

{{quiz:c3-incident-1}}

# Onde roda e quando a zona cai

- API Spring Boot estável roda em contêiner no ECS com Fargate: JVM quente e pool normal.
- Lambda serve para evento, mas cobra partida a frio, 30 minutos por execução e rajada de conexões.
- Multi-AZ é desenhar antes: cada zona precisa aguentar o tráfego inteiro sozinha.
- No failover do RDS, o mesmo nome aponta para outro IP e o pool precisa reconectar.

## ideia.md

```md
# Onde roda e quando a zona cai
- **EC2** (Elastic Compute Cloud, Nuvem de Computação Elástica) é comprar o carro: o sistema operacional é seu.
- **ECS com Fargate** é alugar com motorista: você entrega o contêiner. Serve a API estável.
- **Lambda** é o aplicativo: bom para evento, mas com partida a frio da JVM, 30 minutos por execução e rajada de conexões no banco.
- **Multi-AZ** é folga por zona: cada uma aguenta o tráfego todo, ou a que sobra cai por sobrecarga.
- No failover do RDS, o mesmo nome aponta para outro IP: as conexões abertas morrem.
```

```notes
6 = "O DNS da JVM em até 60 s e o maxLifetime do pool já foram vistos no porto: aqui é onde eles cobram."
```

```panel
kind = "table"
title = "Onde rodar"
caption = "EKS (Elastic Kubernetes Service, Serviço Kubernetes Elástico): Kubernetes de verdade, só se a empresa já usa."
header = ["", "Você cuida de", "Cuidado com"]
rows = [
  ["EC2", "sistema operacional, patch, escala", "instância ociosa custa igual"],
  ["ECS + Fargate", "imagem e configuração da task", "preço por vCPU, acima do EC2 bem usado"],
  ["Lambda", "só o código", "partida a frio, 30 min, conexões"],
]
```

## incidente-zona.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Segredo na task definition é lido uma vez, quando o contêiner sobe: a rotação não chega às tasks antigas.
- Entre contas os dois lados precisam permitir, e a SCP só limita.
- Recuperação de desastre começa pelo RTO e RPO de cada serviço.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## envelope.md

```md
# Cifrar documento grande: envelope
- O **KMS** (Key Management Service, Serviço de Gerenciamento de Chaves) cifra até 4.096 bytes por chamada, e há cota de chamadas.
- Então: `GenerateDataKey`, cifra local, guarda a chave de dados cifrada ao lado, `Decrypt` só dela na leitura.
- A chave do KMS nunca sai do KMS.
- A key policy e o CloudTrail dizem quem pode e quem decifrou.
```

```panel
kind = "flow"
title = "Criptografia de envelope"
caption = "O AWS Encryption SDK e a criptografia do S3 e do RDS fazem isso por baixo."
steps = [
  "GenerateDataKey",
  "cifra local",
  "guarda",
  "lê",
]
```

```panel
kind = "list"
title = "O que mais ele cava"
items = [
  "**SCP** (Service Control Policy, Política de Controle de Serviço): teto para tudo que os principals de uma conta da organização podem fazer. Nunca concede, só limita. Entre contas, os dois lados precisam permitir.",
  "O **RDS** (Relational Database Service, Serviço de Banco de Dados Relacional) Proxy empresta uma conexão real só durante a transação. Estado de sessão no PostgreSQL (um SET de sessão, tabela temporária, cursor) prende o cliente à conexão: é o **pinning**.",
  "Região inteira fora: antes da arquitetura, dois números por serviço. **RTO** (Recovery Time Objective, Objetivo de Tempo de Recuperação) e **RPO** (Recovery Point Objective, Objetivo de Ponto de Recuperação). Quanto menores, mais cara a estratégia, de backup até ativo-ativo.",
]
```
