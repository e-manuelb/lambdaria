+++
title = "Agendador de tarefas distribuído"
npc = "Mestre de Obras Cândido Cronograma"
hello = [
  "Meia-noite é a hora em que cinco milhões de tarefas batem o ponto juntas.",
  "No meu canteiro, o prazo do peão começa quando ele pega a ferramenta, não quando entra na fila.",
]
after = "Cronograma bom é o que aguenta a virada do dia."

[techniques.skip-locked-batch]
name = "Lote com SKIP LOCKED"
desc = "Cada despachante pega um lote de vencidos com FOR UPDATE SKIP LOCKED: lotes diferentes, sem esperar o outro."

[techniques.lease-on-claim]
name = "Lease no claim, não na fila"
desc = "QUEUED não tem prazo; o lease nasce no claim de QUEUED para RUNNING e o heartbeat o renova."

[techniques.time-partitioning]
name = "Partição por dia, sem DELETE"
desc = "Jobs particionados por run_at; a retenção faz DROP da partição já encerrada, sem deixar tuplas mortas."
+++

# A virada da meia-noite

- Dimensiono pelo pico, não pela média: 1,16 mil/s no dia, mas 8,3 mil/s na virada. A melhor decisão é desfazer o pico, espalhando o run_at.
- A tabela é cadastro e fila; vários despachantes pegam lotes com FOR UPDATE SKIP LOCKED, sem esperar um pelo outro.
- Para poucas tarefas periódicas, um agendador no próprio app com lock compartilhado basta; milhões de jobs com hora própria pedem tabela e despachante.

## ideia.md

```md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante se pagam com milhões de jobs de hora própria. Para poucas, o @Scheduled do Spring roda em cada pod: um lock compartilhado como o ShedLock escolhe um."
6 = "FOR UPDATE trava as linhas lidas até o commit. Com SKIP LOCKED, quem chega depois pula as travadas em vez de esperar."
```

```python name=ideia.md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante valem com milhões de jobs de hora própria. Para poucos, o APScheduler roda dentro de cada pod, e um lock compartilhado escolhe um."
6 = "FOR UPDATE trava as linhas lidas até o commit. Com SKIP LOCKED, quem chega depois pula as travadas em vez de esperar."
```

```typescript name=ideia.md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante valem com milhões de jobs de hora própria. Para poucos, cada pod arma um `setTimeout`, e um lock compartilhado escolhe um."
6 = "FOR UPDATE trava as linhas lidas até o commit. Com SKIP LOCKED, quem chega depois pula as travadas em vez de esperar."
```

```go name=ideia.md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante se pagam com milhões de jobs de hora própria. Para poucos, um cron como o robfig/cron roda em cada pod: um lock escolhe um."
6 = "FOR UPDATE trava as linhas lidas até o commit. Com SKIP LOCKED, quem chega depois pula as travadas em vez de esperar."
```

```ruby name=ideia.md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante compensam com milhões de jobs. Para poucos, o rufus-scheduler em cada pod dispara em todos: um lock escolhe um. O recorrente do Solid Queue já deduplica."
6 = "FOR UPDATE trava as linhas até o commit; com SKIP LOCKED, os outros pulam. No Active Record: `jobs.lock(\"FOR UPDATE SKIP LOCKED\").pluck(:id)`."
```

```csharp name=ideia.md
# Agendador: o pico manda, não a média
- Perto da hora, segundos de atraso sim, minutos não. Nenhum job perdido. Cobrar uma vez.
- 100 milhões de execuções por dia dão 1,16 mil/s. Mas 5 milhões de renovações às 00:00, cobradas em 10 min, pedem 8,3 mil/s: fator 7,2.
- O pico bate no banco, nos workers e no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento). Desfaça-o: espalhe o `run_at` com um deslocamento aleatório.
- A tabela é cadastro e fila. O despachante lê o índice parcial `(run_at) where status = 'SCHEDULED'`.
- Vários despachantes pegam lotes com `FOR UPDATE SKIP LOCKED`. Um job por consulta trava em ~200/s; lote de 500 dá ~5 mil/s.
```

```notes
3 = "Gente e sistema agendam em hora redonda: meia-noite, hora cheia, dia 1º."
5 = "Tabela e despachante se pagam com milhões de jobs de hora própria. Para poucas, um `PeriodicTimer` roda em cada pod: um lock compartilhado escolhe um."
6 = "FOR UPDATE trava as linhas lidas até o commit. Com SKIP LOCKED, quem chega depois pula as travadas em vez de esperar."
```

```panel
kind = "bars"
title = "Execuções por segundo"
caption = "Meia-noite espalhada: depois do sorteio de até 2 h no run_at, o 429 do PSP sumiu."
unit = "jobs/s"
items = [
  { label = "média do dia", value = 1160.0, color = "ok", text = "1.160" },
  { label = "virada, em 10 min", value = 8330.0, color = "erro", text = "8.330" },
  { label = "espalhado em 2 h", value = 690.0, color = "acento", text = "~690" },
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# O prazo nasce no claim

- O ciclo é SCHEDULED, QUEUED, RUNNING, DONE; falhou, volta com novo run_at e, no limite, vai para a DLQ.
- QUEUED não tem lease: o prazo mede quem executa, não quanto o job esperou na fila.
- O lease nasce no claim atômico, e o heartbeat o renova; o varredor devolve RUNNING vencido e QUEUED velho de 1 h.

## ideia.md

```md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. No `scheduleAtFixedRate` do Java, uma exceção não tratada suprime em silêncio as execuções seguintes: use try/catch.
```

```notes
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```python name=ideia.md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. No asyncio, uma exceção que escapa do laço encerra a task do heartbeat, e ninguém é avisado até alguém dar await nela: use try/except.
```

```notes
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```typescript name=ideia.md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. No Node, uma rejeição sem tratamento no callback do `setInterval` derruba o processo inteiro por padrão: use try/catch.
```

```notes
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```go name=ideia.md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. Em Go, um `panic` não recuperado na própria goroutine derruba o processo inteiro, mesmo que nasça na goroutine do heartbeat.
```

```notes
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```ruby name=ideia.md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. Em Ruby, uma exceção que escapa da thread do heartbeat mata só essa thread: sai um aviso no stderr e o job segue sem renovação até alguém chamar `join`. Use `rescue` dentro do laço.
```

```notes
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```csharp name=ideia.md
# O prazo nasce no claim
- Ciclo: `SCHEDULED`, `QUEUED`, `RUNNING`, `DONE`. Se falha, volta com novo `run_at` (backoff). Sem tentativas, vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas).
- `QUEUED` não tem lease: no pico, o job espera minutos na fila.
- O lease nasce no claim atômico. Só um vence, e a mensagem duplicada recebe zero linhas.
- A regra: o prazo mede quem executa. Como no consultório, a consulta conta quando o médico chama.
- Durante a execução, um **heartbeat** renova o lease. No .NET, uma exceção que escapa do laço deixa a `Task` do heartbeat em falha, e ninguém fica sabendo até alguém dar await nela: use try/catch dentro do laço.
```

```notes
2 = "Para apagar linhas, o EF Core tem `ExecuteDeleteAsync`: um `DELETE` no banco, sem carregar nada."
3 = "QUEUED volta só por idade na fila, ~1 h: o caso da mensagem perdida, que o outbox evita na origem."
```

```panel
kind = "flow"
title = "O ciclo de um job"
steps = [
  "SCHEDULED",
  "QUEUED",
  "RUNNING",
  "DONE",
]
```

## LeaseNaFila.java

```java
public class LeaseNaFila {
    public static void main(String[] args) {
        long jobs = 5_000_000;  // vencem 00:00
        long janela = 600;      // aceito: 10 min
        long media = 100_000_000L / 86_400;
        long precisa = (jobs + janela - 1) / janela;
        System.out.println("media: " + media + "/s, "
            + "drena em " + jobs / media / 60 + " min");
        System.out.println("para 10 min: "
            + precisa + "/s");
        // lease de 5 min desde o enfileiramento
        long lease = 300;
        for (long taxa : new long[]{media, precisa}) {
            long aTempo = Math.min(jobs, taxa * lease);
            System.out.println("a " + taxa
                + "/s, vencem na fila: "
                + (jobs - aTempo));
        }
        // lease no claim: mede so a execucao
        long execMs = 200, leaseMs = 60_000;
        System.out.println("lease no claim: "
            + (execMs > leaseMs ? jobs : 0)
            + " vencem");
    }
}
```

```output
media: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
5 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
20 = "O lease mede 200 ms de execução, não minutos de fila."
```

```python name=lease_na_fila.py
jobs = 5_000_000  # vencem 00:00
janela = 600  # aceito: 10 min
media = 100_000_000 // 86_400
precisa = (jobs + janela - 1) // janela
print(f"média: {media}/s, "
      f"drena em {jobs // media // 60} min")
print(f"para 10 min: {precisa}/s")

# lease de 5 min desde o enfileiramento
lease = 300
for taxa in (media, precisa):
    a_tempo = min(jobs, taxa * lease)
    print(f"a {taxa}/s, vencem na fila: "
          f"{jobs - a_tempo}")

# lease no claim: mede só a execução
exec_ms, lease_ms = 200, 60_000
print(f"lease no claim: "
      f"{jobs if exec_ms > lease_ms else 0} vencem")
```

```output
média: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
3 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
17 = "O lease mede 200 ms de execução, não minutos de fila."
```

```typescript name=lease-na-fila.ts
const jobs = 5_000_000; // vencem 00:00
const janelaS = 600; // aceito: 10 min
const media = Math.floor(100_000_000 / 86_400);
const precisa = Math.ceil(jobs / janelaS);
const drenaMin = Math.floor(jobs / media / 60);
console.log(
  `média: ${media}/s, drena em ${drenaMin} min`,
);
console.log(`para 10 min: ${precisa}/s`);

// lease de 5 min desde o enfileiramento
const lease = 300;
for (const taxa of [media, precisa]) {
  const aTempo = Math.min(jobs, taxa * lease);
  console.log(
    `a ${taxa}/s, vencem na fila: ${jobs - aTempo}`,
  );
}

// lease no claim: mede só a execução
const execMs = 200;
const leaseMs = 60_000;
const vencidos = execMs > leaseMs ? jobs : 0;
console.log(`lease no claim: ${vencidos} vencem`);
```

```output
média: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
5 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
23 = "O lease mede 200 ms de execução, não minutos de fila."
```

```kotlin name=leaseNaFila.kt
fun main() {
    val jobs = 5_000_000L // vencem 00:00
    val janela = 600L // aceito: 10 min
    val media = 100_000_000L / 86_400
    val precisa = (jobs + janela - 1) / janela
    println("média: $media/s, " +
        "drena em ${jobs / media / 60} min")
    println("para 10 min: $precisa/s")
    // lease de 5 min desde o enfileiramento
    val lease = 300L
    for (taxa in listOf(media, precisa)) {
        val aTempo = minOf(jobs, taxa * lease)
        println("a $taxa/s, vencem na fila: ${jobs - aTempo}")
    }
    // lease no claim: mede só a execução
    val execMs = 200L
    val leaseMs = 60_000L
    val vencidos = if (execMs > leaseMs) jobs else 0L
    println("lease no claim: $vencidos vencem")
}
```

```output
média: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
7 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
18 = "O lease mede 200 ms de execução, não minutos de fila."
```

```go name=lease_na_fila.go
package main

import "fmt"

func main() {
	jobs := 5_000_000 // vencem 00:00
	janela := 600     // aceito: 10 min
	media := 100_000_000 / 86_400
	precisa := (jobs + janela - 1) / janela
	fmt.Printf("media: %d/s, drena em %d min\n",
		media, jobs/media/60)
	fmt.Printf("para 10 min: %d/s\n", precisa)

	// lease de 5 min desde o enfileiramento
	lease := 300
	for _, taxa := range []int{media, precisa} {
		aTempo := min(jobs, taxa*lease)
		fmt.Printf("a %d/s, vencem na fila: %d\n",
			taxa, jobs-aTempo)
	}

	// lease no claim: mede só a execução
	execMs, leaseMs := 200, 60_000
	vencidos := 0
	if execMs > leaseMs {
		vencidos = jobs
	}
	fmt.Printf("lease no claim: %d vencem\n",
		vencidos)
}
```

```output
media: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
9 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
25 = "O lease mede 200 ms de execução, não minutos de fila."
```

```ruby name=lease_na_fila.rb
jobs = 5_000_000 # vencem 00:00
janela = 600 # aceito: 10 min
media = 100_000_000 / 86_400
precisa = jobs.fdiv(janela).ceil
puts "média: #{media}/s, drena em #{jobs / media / 60} min"
puts "para 10 min: #{precisa}/s"
# lease de 5 min desde o enfileiramento
lease = 300
[media, precisa].each do |taxa|
  a_tempo = [jobs, taxa * lease].min
  puts "a #{taxa}/s, vencem na fila: #{jobs - a_tempo}"
end
# lease no claim: mede só a execução
exec_ms = 200
lease_ms = 60_000
vencidos = exec_ms > lease_ms ? jobs : 0
puts "lease no claim: #{vencidos} vencem"
```

```output
média: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
3 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
16 = "O lease mede 200 ms de execução, não minutos de fila."
```

```csharp name=lease_na_fila.cs
const long Jobs = 5_000_000; // vencem 00:00
const long Janela = 600; // aceito: 10 min
const long Media = 100_000_000 / 86_400;
const long Precisa = (Jobs + Janela - 1) / Janela;
Console.WriteLine($"média: {Media}/s, " +
    $"drena em {Jobs / Media / 60} min");
Console.WriteLine($"para 10 min: {Precisa}/s");

// lease de 5 min desde o enfileiramento
const long Lease = 300;
foreach (var taxa in (long[])[Media, Precisa])
{
    var aTempo = Math.Min(Jobs, taxa * Lease);
    Console.WriteLine(
        $"a {taxa}/s, vencem na fila: {Jobs - aTempo}");
}

// lease no claim: mede só a execução
var execucao = TimeSpan.FromMilliseconds(200);
var prazo = TimeSpan.FromSeconds(60);
Console.WriteLine("lease no claim: " +
    $"{(execucao > prazo ? Jobs : 0)} vencem");
```

```output
média: 1157/s, drena em 72 min
para 10 min: 8334/s
a 1157/s, vencem na fila: 4652900
a 8334/s, vencem na fila: 2499800
lease no claim: 0 vencem
```

```notes
6 = "Drenar 5 milhões a 1,16 mil/s leva 72 min. O negócio aceita 10."
19 = "O lease mede 200 ms de execução, não minutos de fila."
```

## incidente-meia-noite.log

{{quiz:c2-incident-1}}

# A proteção mora onde o efeito acontece

- O dono pode estar vivo sem saber que o lease venceu, e checar o relógio antes de escrever não resolve.
- O fencing token na linha do job protege o banco; a chave estável (job_id, scheduled_for) no PSP protege o que o rollback não desfaz.
- Exatamente uma vez não existe na execução: entrego pelo menos uma vez com efeito idempotente.

## ideia.md

```md
# A proteção mora onde o efeito acontece
- O dono pode estar vivo e não saber: pausa de **GC** (Garbage Collector, Coletor de Lixo), **VM** (Virtual Machine, Máquina Virtual) congelada, rede fora.
- Checar o relógio antes de escrever não salva: a pausa cabe entre a checagem e a escrita.
- O token na linha protege o banco: `where fencing_token = :meu`, e zero linhas é rollback.
- A chave no PSP protege o que o rollback não desfaz. Como o vigia que cochila: a fechadura só aceita a chave de número mais alto.
```

```panel
kind = "table"
title = "Onde marcar o job"
header = ["Marca", "Garantia", "Risco"]
rows = [
  ["antes do efeito", "no máximo uma vez", "cobrança perdida"],
  ["depois do efeito", "pelo menos uma vez", "cobrança dupla"],
  ["depois, com chave no PSP", "executa pelo menos uma vez, efeito uma vez", "nenhum"],
]
```

## FencingToken.java

```java
import java.util.*;

public class FencingToken {
    static long ultimoToken, venceEm, maiorToken;
    static String dono;
    static List<String> escritas = new ArrayList<>();

    // lock com lease: token crescente por concessao
    static Long adquirir(String quem, long agora) {
        if (dono != null && agora < venceEm) return null;
        dono = quem;
        venceEm = agora + 10_000;
        return ++ultimoToken;
    }

    static boolean escrever(long token, String v,
            boolean fencing) {
        if (fencing && token < maiorToken) return false;
        maiorToken = Math.max(maiorToken, token);
        escritas.add(v + " (token " + token + ")");
        return true;
    }

    static void pausaDeGc(boolean fencing) {
        dono = null;
        ultimoToken = 32;
        maiorToken = 0;
        escritas.clear();
        long a = adquirir("A", 0);
        // t=1s: A entra numa pausa de GC de 15 s
        long b = adquirir("B", 11_000);
        escrever(b, "fatura por B", fencing);
        // t=16s: A acorda achando que ainda tem o lock
        boolean ok = escrever(a, "fatura por A", fencing);
        System.out.println("fencing "
            + (fencing ? "ligado" : "desligado")
            + ": A " + (ok ? "aceita" : "RECUSADA"));
        System.out.println(escritas);
    }

    public static void main(String[] args) {
        pausaDeGc(false);
        pausaDeGc(true);
        var chavesNoPsp = new HashSet<String>();
        var cobrancas = new ArrayList<String>();
        var chave = "9912001:2026-11-01T03:00:00Z";
        for (var w : List.of("worker-1", "worker-2")) {
            boolean nova = chavesNoPsp.add(chave);
            if (nova) cobrancas.add("R$ 39,90 de 4521");
            System.out.println(w + ": " + (nova
                ? "cobranca nova"
                : "PSP devolve a original"));
        }
        System.out.println("cobrancas: " + cobrancas);
    }
}
```

```output
fencing desligado: A aceita
[fatura por B (token 34), fatura por A (token 33)]
fencing ligado: A RECUSADA
[fatura por B (token 34)]
worker-1: cobranca nova
worker-2: PSP devolve a original
cobrancas: [R$ 39,90 de 4521]
```

```notes
18 = "Quem recusa é quem guarda o dado, não o cliente."
48 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```python name=fencing_token.py
ultimo_token = vence_em = maior_token = 0
dono: str | None = None
escritas: list[str] = []


# lock com lease: token crescente por concessão
def adquirir(quem: str, agora: int) -> int | None:
    global dono, vence_em, ultimo_token
    if dono is not None and agora < vence_em:
        return None
    dono = quem
    vence_em = agora + 10_000
    ultimo_token += 1
    return ultimo_token


def escrever(token: int, v: str, fencing: bool) -> bool:
    global maior_token
    if fencing and token < maior_token:
        return False
    maior_token = max(maior_token, token)
    escritas.append(f"{v} (token {token})")
    return True


def pausa_de_gc(fencing: bool) -> None:
    global dono, ultimo_token, maior_token
    dono, ultimo_token, maior_token = None, 32, 0
    escritas.clear()
    a = adquirir("A", 0)
    # t=1s: A entra numa pausa de 15 s
    b = adquirir("B", 11_000)
    escrever(b, "fatura por B", fencing)
    # t=16s: A acorda achando que ainda tem o lock
    ok = escrever(a, "fatura por A", fencing)
    print(f"fencing {'ligado' if fencing else 'desligado'}: "
          f"A {'aceita' if ok else 'RECUSADA'}")
    print(escritas)


pausa_de_gc(False)
pausa_de_gc(True)
chaves_no_psp: set[str] = set()
cobrancas: list[str] = []
chave = "9912001:2026-11-01T03:00:00Z"
for w in ("worker-1", "worker-2"):
    nova = chave not in chaves_no_psp
    chaves_no_psp.add(chave)
    if nova:
        cobrancas.append("R$ 39,90 de 4521")
    print(f"{w}: " + ("cobrança nova" if nova
                      else "PSP devolve a original"))
print(f"cobranças: {cobrancas}")
```

```output
fencing desligado: A aceita
['fatura por B (token 34)', 'fatura por A (token 33)']
fencing ligado: A RECUSADA
['fatura por B (token 34)']
worker-1: cobrança nova
worker-2: PSP devolve a original
cobranças: ['R$ 39,90 de 4521']
```

```notes
19 = "Quem recusa é quem guarda o dado, não o cliente."
48 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```typescript name=fencing-token.ts
let ultimoToken = 0;
let venceEm = 0;
let maiorToken = 0;
let dono: string | undefined;
const escritas: string[] = [];

// lock com lease: token crescente por concessão
function adquirir(quem: string, agora: number): number | null {
  if (dono && agora < venceEm) return null;
  dono = quem;
  venceEm = agora + 10_000;
  return ++ultimoToken;
}

function escrever(
  token: number,
  v: string,
  fencing: boolean,
): boolean {
  if (fencing && token < maiorToken) return false;
  maiorToken = Math.max(maiorToken, token);
  escritas.push(`${v} (token ${token})`);
  return true;
}

function pausaDeGc(fencing: boolean): void {
  dono = undefined;
  ultimoToken = 32;
  maiorToken = 0;
  escritas.length = 0;
  const a = adquirir("A", 0)!;
  // t=1s: A entra numa pausa de GC de 15 s
  const b = adquirir("B", 11_000)!;
  escrever(b, "fatura por B", fencing);
  // t=16s: A acorda achando que ainda tem o lock
  const ok = escrever(a, "fatura por A", fencing);
  const estado = fencing ? "ligado" : "desligado";
  const resultado = ok ? "aceita" : "RECUSADA";
  console.log(`fencing ${estado}: A ${resultado}`);
  console.log(escritas.join("; "));
}

pausaDeGc(false);
pausaDeGc(true);
const chavesNoPsp = new Set<string>();
const cobrancas: string[] = [];
const chave = "9912001:2026-11-01T03:00:00Z";
for (const w of ["worker-1", "worker-2"]) {
  const nova = !chavesNoPsp.has(chave);
  chavesNoPsp.add(chave);
  if (nova) cobrancas.push("R$ 39,90 de 4521");
  console.log(
    `${w}: ${nova ? "cobrança nova" : "PSP devolve a original"}`,
  );
}
console.log(`cobranças: ${cobrancas.join("; ")}`);
```

```output
fencing desligado: A aceita
fatura por B (token 34); fatura por A (token 33)
fencing ligado: A RECUSADA
fatura por B (token 34)
worker-1: cobrança nova
worker-2: PSP devolve a original
cobranças: R$ 39,90 de 4521
```

```notes
20 = "Quem recusa é quem guarda o dado, não o cliente."
50 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```kotlin name=fencingToken.kt
var ultimoToken = 0L
var venceEm = 0L
var maiorToken = 0L
var dono: String? = null
val escritas = mutableListOf<String>()

// lock com lease: token crescente por concessão
fun adquirir(quem: String, agora: Long): Long? {
    if (dono != null && agora < venceEm) return null
    dono = quem
    venceEm = agora + 10_000
    return ++ultimoToken
}

fun escrever(token: Long, v: String, fencing: Boolean): Boolean {
    if (fencing && token < maiorToken) return false
    maiorToken = maxOf(maiorToken, token)
    escritas += "$v (token $token)"
    return true
}

fun pausaDeGc(fencing: Boolean) {
    dono = null
    ultimoToken = 32
    maiorToken = 0
    escritas.clear()
    val a = checkNotNull(adquirir("A", 0))
    // t=1s: A entra numa pausa de GC de 15 s
    val b = checkNotNull(adquirir("B", 11_000))
    escrever(b, "fatura por B", fencing)
    // t=16s: A acorda achando que ainda tem o lock
    val ok = escrever(a, "fatura por A", fencing)
    println("fencing ${if (fencing) "ligado" else "desligado"}" +
        ": A ${if (ok) "aceita" else "RECUSADA"}")
    println(escritas)
}

fun main() {
    pausaDeGc(false)
    pausaDeGc(true)
    val chavesNoPsp = mutableSetOf<String>()
    val cobrancas = mutableListOf<String>()
    val chave = "9912001:2026-11-01T03:00:00Z"
    for (w in listOf("worker-1", "worker-2")) {
        val nova = chavesNoPsp.add(chave)
        if (nova) cobrancas += "R$ 39,90 de 4521"
        println("$w: " + if (nova) "cobrança nova"
            else "PSP devolve a original")
    }
    println("cobranças: $cobrancas")
}
```

```output
fencing desligado: A aceita
[fatura por B (token 34), fatura por A (token 33)]
fencing ligado: A RECUSADA
[fatura por B (token 34)]
worker-1: cobrança nova
worker-2: PSP devolve a original
cobranças: [R$ 39,90 de 4521]
```

```notes
16 = "Quem recusa é quem guarda o dado, não o cliente."
45 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```go name=fencing_token.go
package main

import (
	"fmt"
	"strings"
)

// lock com lease: token crescente por concessão
type trava struct {
	dono                   string
	venceEm, ultimo, maior int
	escritas               []string
}

func (t *trava) adquirir(quem string, agora int) (int, bool) {
	if t.dono != "" && agora < t.venceEm {
		return 0, false
	}
	t.dono = quem
	t.venceEm = agora + 10_000
	t.ultimo++
	return t.ultimo, true
}

func (t *trava) escrever(token int, v string, fencing bool) bool {
	if fencing && token < t.maior {
		return false
	}
	t.maior = max(t.maior, token)
	t.escritas = append(t.escritas,
		fmt.Sprintf("%s (token %d)", v, token))
	return true
}

func lista(s []string) string {
	return "[" + strings.Join(s, ", ") + "]"
}

func pausa(fencing bool) {
	t := &trava{ultimo: 32}
	a, _ := t.adquirir("A", 0)
	// t=1s: A fica congelado por 15 s
	b, _ := t.adquirir("B", 11_000)
	t.escrever(b, "fatura por B", fencing)
	// t=16s: A acorda achando que ainda tem o lock
	ok := t.escrever(a, "fatura por A", fencing)
	modo, resposta := "desligado", "RECUSADA"
	if fencing {
		modo = "ligado"
	}
	if ok {
		resposta = "aceita"
	}
	fmt.Printf("fencing %s: A %s\n", modo, resposta)
	fmt.Println(lista(t.escritas))
}

func main() {
	pausa(false)
	pausa(true)
	chavesNoPsp := map[string]bool{}
	var cobrancas []string
	chave := "9912001:2026-11-01T03:00:00Z"
	for _, w := range []string{"worker-1", "worker-2"} {
		resposta := "PSP devolve a original"
		if !chavesNoPsp[chave] {
			chavesNoPsp[chave] = true
			cobrancas = append(cobrancas, "R$ 39,90 de 4521")
			resposta = "cobranca nova"
		}
		fmt.Printf("%s: %s\n", w, resposta)
	}
	fmt.Println("cobrancas:", lista(cobrancas))
}
```

```output
fencing desligado: A aceita
[fatura por B (token 34), fatura por A (token 33)]
fencing ligado: A RECUSADA
[fatura por B (token 34)]
worker-1: cobranca nova
worker-2: PSP devolve a original
cobrancas: [R$ 39,90 de 4521]
```

```notes
26 = "Quem recusa é quem guarda o dado, não o cliente."
67 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```ruby name=fencing_token.rb
# lock com lease: token crescente por concessão
class Trava
  attr_reader :escritas

  def initialize(ultimo:)
    @ultimo = ultimo
    @maior = 0
    @dono = nil
    @escritas = []
  end

  def adquirir(quem, agora)
    return if @dono && agora < @vence_em

    @dono = quem
    @vence_em = agora + 10_000
    @ultimo += 1
  end

  def escrever?(token, valor, fencing:)
    return false if fencing && token < @maior

    @maior = [@maior, token].max
    @escritas << "#{valor} (token #{token})"
    true
  end
end

def pausa(fencing:)
  trava = Trava.new(ultimo: 32)
  a = trava.adquirir("A", 0)
  # t=1s: A fica congelado por 15 s
  b = trava.adquirir("B", 11_000)
  trava.escrever?(b, "fatura por B", fencing:)
  # t=16s: A acorda achando que ainda tem o lock
  ok = trava.escrever?(a, "fatura por A", fencing:)
  puts "fencing #{fencing ? "ligado" : "desligado"}: " \
       "A #{ok ? "aceita" : "RECUSADA"}"
  puts trava.escritas.inspect
end

pausa(fencing: false)
pausa(fencing: true)
chaves_no_psp = Set[]
cobrancas = []
chave = "9912001:2026-11-01T03:00:00Z"
%w[worker-1 worker-2].each do |worker|
  nova = chaves_no_psp.add?(chave)
  cobrancas << "R$ 39,90 de 4521" if nova
  puts "#{worker}: " \
       "#{nova ? "cobrança nova" : "PSP devolve a original"}"
end
puts "cobrancas: #{cobrancas}"
```

```output
fencing desligado: A aceita
["fatura por B (token 34)", "fatura por A (token 33)"]
fencing ligado: A RECUSADA
["fatura por B (token 34)"]
worker-1: cobrança nova
worker-2: PSP devolve a original
cobrancas: ["R$ 39,90 de 4521"]
```

```notes
21 = "Quem recusa é quem guarda o dado, não o cliente."
48 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
```

```csharp name=fencing_token.cs
RodarPausaDeGc(fencing: false);
RodarPausaDeGc(fencing: true);

var chavesNoPsp = new HashSet<string>();
List<string> cobrancas = [];
var chave = "9912001:2026-11-01T03:00:00Z";
foreach (var worker in (string[])["worker-1", "worker-2"])
{
    var nova = chavesNoPsp.Add(chave);
    if (nova)
    {
        cobrancas.Add("R$ 39,90 de 4521");
    }
    var resultado = nova
        ? "cobrança nova"
        : "PSP devolve a original";
    Console.WriteLine($"{worker}: {resultado}");
}
Console.WriteLine($"cobranças: [{string.Join(", ", cobrancas)}]");

static void RodarPausaDeGc(bool fencing)
{
    var locks = new LockComLease(ultimoToken: 32);
    var banco = new Banco(fencing);
    var a = locks.Adquirir(agora: 0)!.Value;
    // t=1s: A entra numa pausa de GC de 15 s
    var b = locks.Adquirir(agora: 11_000)!.Value;
    banco.Gravar(b, "fatura por B");
    // t=16s: A acorda achando que ainda tem o lock
    var ok = banco.Gravar(a, "fatura por A");
    Console.WriteLine($"fencing {(fencing ? "ligado" : "desligado")}: " +
        $"A {(ok ? "aceita" : "RECUSADA")}");
    Console.WriteLine($"[{string.Join(", ", banco.Escritas)}]");
}

// lock com lease: token crescente por concessão
class LockComLease(long ultimoToken)
{
    private long _ultimoToken = ultimoToken;
    private long? _venceEm;

    public long? Adquirir(long agora)
    {
        if (agora < _venceEm)
        {
            return null;
        }
        _venceEm = agora + 10_000;
        return ++_ultimoToken;
    }
}

class Banco(bool fencing)
{
    private long _maiorToken;
    public List<string> Escritas { get; } = [];

    public bool Gravar(long token, string valor)
    {
        if (fencing && token < _maiorToken)
        {
            return false;
        }
        _maiorToken = Math.Max(_maiorToken, token);
        Escritas.Add($"{valor} (token {token})");
        return true;
    }
}
```

```output
fencing desligado: A aceita
[fatura por B (token 34), fatura por A (token 33)]
fencing ligado: A RECUSADA
[fatura por B (token 34)]
worker-1: cobrança nova
worker-2: PSP devolve a original
cobranças: [R$ 39,90 de 4521]
```

```notes
9 = "O PSP lembra a chave: a segunda tentativa devolve a cobrança original, sem cobrar de novo."
60 = "Quem recusa é quem guarda o dado, não o cliente."
```

## incidente-gc.log

{{quiz:c3-incident-1}}

# A tabela-fila envelhece

- Cada status e cada heartbeat deixam tupla morta; se o autovacuum não acompanha, a consulta do despachante passa de 2 ms para 400 ms.
- A causa costuma ser uma transação longa segurando o xmin; outro índice não ajuda.
- Retenção sem DELETE: partição diária por run_at e DROP da partição inteira, que é só metadado.

## ideia.md

```md
# A tabela-fila envelhece
- No PostgreSQL, um UPDATE grava uma versão nova e deixa a antiga morta: o **MVCC** (Multi-Version Concurrency Control, Controle de Concorrência Multiversão). Cada status e cada heartbeat deixa tupla morta na tabela e no índice parcial.
- O autovacuum limpa, mas uma transação longa segura o horizonte `xmin`.
- Correção: `autovacuum_vacuum_scale_factor` bem menor só nessa tabela, e caçar a transação longa.
- Retenção sem `DELETE`: partição diária por `run_at` e `DROP` da partição inteira, que é só metadado.
```

```notes
3 = "Um `hot_standby_feedback` numa réplica também segura o xmin."
5 = "Um retry que move o run_at para outro dia muda a partição: só se dropa partição sem job vivo."
```

```panel
kind = "table"
title = "O que monitorar na tabela-fila"
header = ["Sinal", "Por quê"]
rows = [
  ["razão dead/live", "o lixo que o índice carrega"],
  ["tempo desde o último autovacuum", "ele está acompanhando?"],
  ["idade da transação mais antiga", "quem segura o xmin"],
  ["latência da consulta do despachante", "a CPU fica baixa"],
]
```

## incidente-despachante.log

{{quiz:c4-incident-1}}

## Retencao.java

```java
public class Retencao {
    public static void main(String[] args) {
        long jobsPorDia = 100_000_000L;
        // QUEUED, RUNNING, DONE e 1 heartbeat
        long mudancas = 4;
        long mortas = jobsPorDia * mudancas;
        long delete = jobsPorDia; // limpa os DONE
        System.out.println("versoes mortas por dia: "
            + mortas);
        System.out.println("limpeza por DELETE: +"
            + delete);
        System.out.println("limpeza por DROP: +0");
    }
}
```

```output
versoes mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
5 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
7 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```python name=retencao.py
jobs_por_dia = 100_000_000
# QUEUED, RUNNING, DONE e 1 heartbeat
mudancas = 4
mortas = jobs_por_dia * mudancas
delete = jobs_por_dia  # limpa os DONE
print(f"versões mortas por dia: {mortas}")
print(f"limpeza por DELETE: +{delete}")
print("limpeza por DROP: +0")
```

```output
versões mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
3 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
5 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```typescript name=retencao.ts
const jobsPorDia = 100_000_000;
// QUEUED, RUNNING, DONE e 1 heartbeat
const mudancas = 4;
const mortas = jobsPorDia * mudancas;
const porDelete = jobsPorDia; // limpa os DONE
console.log(`versões mortas por dia: ${mortas}`);
console.log(`limpeza por DELETE: +${porDelete}`);
console.log("limpeza por DROP: +0");
```

```output
versões mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
3 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
5 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```kotlin name=retencao.kt
fun main() {
    val jobsPorDia = 100_000_000L
    // QUEUED, RUNNING, DONE e 1 heartbeat
    val mudancas = 4
    val mortas = jobsPorDia * mudancas
    val limpeza = jobsPorDia // limpa os DONE
    println("versões mortas por dia: $mortas")
    println("limpeza por DELETE: +$limpeza")
    println("limpeza por DROP: +0")
}
```

```output
versões mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
4 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
8 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```go name=retencao.go
package main

import "fmt"

func main() {
	jobsPorDia := 100_000_000
	// QUEUED, RUNNING, DONE e 1 heartbeat
	mudancas := 4
	mortas := jobsPorDia * mudancas
	apagados := jobsPorDia // limpa os DONE
	fmt.Println("versoes mortas por dia:", mortas)
	fmt.Printf("limpeza por DELETE: +%d\n", apagados)
	fmt.Println("limpeza por DROP: +0")
}
```

```output
versoes mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
8 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
10 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```ruby name=retencao.rb
jobs_por_dia = 100_000_000
# QUEUED, RUNNING, DONE e 1 heartbeat
mudancas = 4
mortas = jobs_por_dia * mudancas
apagados = jobs_por_dia # limpa os DONE
puts "versões mortas por dia: #{mortas}"
puts "limpeza por DELETE: +#{apagados}"
puts "limpeza por DROP: +0"
```

```output
versões mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
3 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
5 = "O DELETE em massa ainda soma mais uma versão morta por job. O DROP não gera nenhuma."
```

```csharp name=retencao.cs
const long JobsPorDia = 100_000_000;
// QUEUED, RUNNING, DONE e 1 heartbeat
const long Mudancas = 4;

var mortas = JobsPorDia * Mudancas;
var porDelete = JobsPorDia; // limpa os DONE
Console.WriteLine($"versões mortas por dia: {mortas}");
Console.WriteLine($"limpeza por DELETE: +{porDelete}");
Console.WriteLine("limpeza por DROP: +0");
```

```output
versões mortas por dia: 400000000
limpeza por DELETE: +100000000
limpeza por DROP: +0
```

```notes
3 = "Cerca de 4 versões por job: o status muda 3 vezes, mais ao menos um heartbeat."
6 = "O DELETE em massa soma mais uma versão morta por job. O DROP não gera nenhuma."
```

# Mais fundo: o que o entrevistador cava

- O lag é o SLI (Service Level Indicator, Indicador de Nível de Serviço) e o SLO (Service Level Objective, Objetivo de Nível de Serviço) é p99 abaixo de 5 s. Ponto cego: se nada executa, não há amostra.
- Só a próxima ocorrência de cada cron existe como job. Misfire é política por tipo de job.
- No horário de verão, declare a política e guarde scheduled_for em UTC (Coordinated Universal Time, Tempo Universal Coordenado).

## incidente-painel-verde.log

{{quiz:c5-incident-1}}

## HorarioDeVerao.java

```java
import java.time.*;

public class HorarioDeVerao {
    static void mostra(String nome, ZonedDateTime z) {
        System.out.println(nome + ": "
            + z.toLocalDateTime() + z.getOffset()
            + " = " + z.toInstant());
    }

    public static void main(String[] args) {
        var lisboa = ZoneId.of("Europe/Lisbon");
        var gap = ZonedDateTime.of(
            2026, 3, 29, 1, 30, 0, 0, lisboa);
        mostra("gap", gap);
        var overlap = ZonedDateTime.of(
            2026, 10, 25, 1, 30, 0, 0, lisboa);
        mostra("overlap 1a", overlap);
        mostra("overlap 2a",
            overlap.withLaterOffsetAtOverlap());
    }
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
12 = "No **DST** (Daylight Saving Time, Horário de Verão), na primavera 1:30 não existe: o ZonedDateTime empurra para 2:30."
15 = "No outono, 1:30 acontece duas vezes. Ele fica com o offset anterior; a segunda sai de withLaterOffsetAtOverlap."
```

```python name=horario_de_verao.py
from datetime import UTC, datetime
from zoneinfo import ZoneInfo


def mostra(nome: str, z: datetime) -> None:
    utc = z.astimezone(UTC)
    # ida e volta por UTC: a hora local que existe
    local = utc.astimezone(z.tzinfo)
    print(f"{nome}: {local.isoformat()} "
          f"= {utc.isoformat()}")


lisboa = ZoneInfo("Europe/Lisbon")
gap = datetime(2026, 3, 29, 1, 30, tzinfo=lisboa)
mostra("gap", gap)
overlap = datetime(2026, 10, 25, 1, 30, tzinfo=lisboa)
mostra("overlap 1a", overlap)
mostra("overlap 2a", overlap.replace(fold=1))
```

```output
gap: 2026-03-29T02:30:00+01:00 = 2026-03-29T01:30:00+00:00
overlap 1a: 2026-10-25T01:30:00+01:00 = 2026-10-25T00:30:00+00:00
overlap 2a: 2026-10-25T01:30:00+00:00 = 2026-10-25T01:30:00+00:00
```

```notes
14 = "No **DST** (Daylight Saving Time, Horário de Verão), 1:30 não existe na primavera: o Python aceita, e a ida e volta por UTC mostra 2:30."
18 = "No outono, 1:30 acontece duas vezes. `fold=0`, o padrão, é a primeira; `fold=1` é a segunda."
```

```typescript name=horario-de-verao.ts
const lisboa = "Europe/Lisbon";
type Parede = {
  year: number; month: number; day: number;
  hour: number; minute: number;
};

function mostra(
  nome: string,
  parede: Parede,
  disambiguation: "compatible" | "later" = "compatible",
): void {
  const z = Temporal.ZonedDateTime.from(
    { ...parede, timeZone: lisboa },
    { disambiguation },
  );
  const local = z.toPlainDateTime().toString();
  console.log(
    `${nome}: ${local}${z.offset} = ${z.toInstant()}`,
  );
}

const gap = {
  year: 2026, month: 3, day: 29, hour: 1, minute: 30,
};
mostra("gap", gap);
const overlap = {
  year: 2026, month: 10, day: 25, hour: 1, minute: 30,
};
mostra("overlap 1a", overlap);
mostra("overlap 2a", overlap, "later");
```

```output
gap: 2026-03-29T02:30:00+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30:00+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30:00+00:00 = 2026-10-25T01:30:00Z
```

```notes
25 = "No **DST** (Daylight Saving Time, Horário de Verão), 1:30 não existe na primavera: com \"compatible\", o padrão, o Temporal empurra para 2:30."
30 = "No outono, 1:30 acontece duas vezes. \"compatible\" fica com a primeira; \"later\" pega a segunda."
```

```kotlin name=horarioDeVerao.kt
import java.time.ZoneId
import java.time.ZonedDateTime

fun mostrar(nome: String, z: ZonedDateTime) = println(
    "$nome: ${z.toLocalDateTime()}${z.offset}" +
        " = ${z.toInstant()}")

fun main() {
    val lisboa = ZoneId.of("Europe/Lisbon")
    val gap = ZonedDateTime.of(
        2026, 3, 29, 1, 30, 0, 0, lisboa)
    mostrar("gap", gap)
    val overlap = ZonedDateTime.of(
        2026, 10, 25, 1, 30, 0, 0, lisboa)
    mostrar("overlap 1a", overlap)
    mostrar("overlap 2a",
        overlap.withLaterOffsetAtOverlap())
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
10 = "No **DST** (Daylight Saving Time, Horário de Verão), na primavera 1:30 não existe: o ZonedDateTime empurra para 2:30."
16 = "No outono, 1:30 acontece duas vezes. Ele fica com o offset anterior; a segunda sai de withLaterOffsetAtOverlap."
```

```go name=horario_de_verao.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata" // fusos dentro do binário
)

func mostra(nome string, t time.Time) {
	fmt.Printf("%s: %s = %s\n", nome,
		t.Format("2006-01-02T15:04Z07:00"),
		t.UTC().Format(time.RFC3339))
}

func main() {
	lisboa, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	gap := time.Date(2026, 3, 29, 1, 30, 0, 0, lisboa)
	mostra("gap", gap)
	primeira := time.Date(2026, 10, 25, 0, 30, 0, 0,
		time.UTC).In(lisboa)
	mostra("overlap 1a", primeira)
	mostra("overlap 2a", primeira.Add(time.Hour))
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30Z = 2026-10-25T01:30:00Z
```

```notes
20 = "No **DST** (Daylight Saving Time, Horário de Verão), na primavera 1:30 não existe: o `time.Date` não devolve erro e aqui dá 2:30. A documentação não garante qual lado."
22 = "No outono 1:30 acontece duas vezes, com uma hora de diferença. Só pela hora local, o `time.Date` escolhe uma sem avisar, então parto do UTC."
```

```ruby name=horario_de_verao.rb
require "active_support"
require "active_support/time"

def mostra(nome, time)
  puts "#{nome}: #{time.strftime("%FT%R%:z")} " \
       "= #{time.utc.iso8601}"
end

lisboa = ActiveSupport::TimeZone["Europe/Lisbon"]
mostra("gap", lisboa.local(2026, 3, 29, 1, 30))
mostra("overlap 1a", lisboa.local(2026, 10, 25, 1, 30))
# a 2a vez: o bloco escolhe o último período
parede = Time.utc(2026, 10, 25, 1, 30)
utc = lisboa.tzinfo.local_to_utc(parede, &:last)
mostra("overlap 2a", utc.in_time_zone(lisboa))
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30+00:00 = 2026-10-25T01:30:00Z
```

```notes
10 = "No **DST** (Daylight Saving Time, Horário de Verão), na primavera 1:30 não existe: o `local` do `ActiveSupport::TimeZone` empurra para 2:30."
11 = "No outono 1:30 acontece duas vezes. O `local` fica com a primeira; a segunda vem do `local_to_utc` com um bloco que escolhe o último período."
```

```csharp name=horario_de_verao.cs
using System.Globalization;

var lisboa = TimeZoneInfo.FindSystemTimeZoneById("Europe/Lisbon");

var gap = new DateTime(2026, 3, 29, 1, 30, 0);
Mostrar("gap", new DateTimeOffset(gap, lisboa.GetUtcOffset(gap)));

var overlap = new DateTime(2026, 10, 25, 1, 30, 0);
var offsets = lisboa.GetAmbiguousTimeOffsets(overlap)
    .OrderDescending()
    .ToArray();
Mostrar("overlap 1a", new DateTimeOffset(overlap, offsets[0]));
Mostrar("overlap 2a", new DateTimeOffset(overlap, offsets[1]));

void Mostrar(string nome, DateTimeOffset momento)
{
    var local = TimeZoneInfo.ConvertTime(momento, lisboa);
    var cultura = CultureInfo.InvariantCulture;
    Console.WriteLine($"{nome}: " +
        local.ToString("yyyy-MM-ddTHH:mmzzz", cultura) + " = " +
        momento.UtcDateTime.ToString("s", cultura) + "Z");
}
```

```output
gap: 2026-03-29T02:30+01:00 = 2026-03-29T01:30:00Z
overlap 1a: 2026-10-25T01:30+01:00 = 2026-10-25T00:30:00Z
overlap 2a: 2026-10-25T01:30+00:00 = 2026-10-25T01:30:00Z
```

```notes
6 = "No **DST** (Daylight Saving Time, Horário de Verão), 1:30 não existe na primavera: `IsInvalidTime` acusa, mas `GetUtcOffset` responde +00:00, que aparece como 2:30."
9 = "No outono 1:30 acontece duas vezes. Só `GetUtcOffset` escolhe o horário padrão, a segunda; `GetAmbiguousTimeOffsets` devolve os dois."
```

## ideia.md

```md
# Crons, misfire, precisão e justiça
- Milhões de crons: só a próxima ocorrência existe como job. Ao despachar, a mesma transação calcula a seguinte.
- Uma unique em `(schedule_id, scheduled_for)` torna inofensiva a expansão repetida. Um ano de crons por hora seriam ~44 bilhões de linhas.
- **Misfire**: o fechamento diário roda uma vez ao voltar; o lembrete velho é descartado. O backlog drena com limite de vazão.
```

```panel
kind = "table"
title = "Precisão e justiça"
header = ["Problema", "Saída"]
rows = [
  ["precisão de 100 ms", "dois níveis: tabela durável e timer em memória, pelo mesmo claim"],
  ["um tenant ocupa tudo", "cota na criação e rodízio no despacho, com limite de concorrência"],
]
```
