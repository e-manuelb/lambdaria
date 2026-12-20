+++
title = "Perda de pacotes"
npc = "Guardiã Rhea Retry"
hello = ["Alguns pacotes nunca chegam.", "Nós os enviamos de novo, mas com educação."]
after = "Agora um pacote perdido é só um pequeno atraso."

[techniques.retry-with-backoff]
name = "Repetir com espera crescente"
desc = "Tentar de novo, esperando um pouco mais a cada vez."
+++

# Perdido no caminho

- Um pacote pode ser descartado em qualquer ponto entre duas máquinas.
- Repetir com uma espera crescente evita inundar a rede.

## idea.md

```md
Um pacote descartado parece exatamente um pacote lento.
Espere, tente de novo, e espere mais na próxima vez.
```

```panel
kind = "bars"
title = "Esperas entre tentativas"
unit = "ms"
items = [
  { label = "1ª", value = 100, color = "#3b6fd1" },
  { label = "2ª", value = 200, color = "#3b6fd1" },
  { label = "3ª", value = 400, color = "#d9b45a", text = "última tentativa" },
]
```

## Retry.java

```java
public class Retry {
    public static void main(String[] args) {
        long esperaMs = 100;
        for (int tentativa = 1; tentativa <= 3; tentativa++) {
            System.out.println("attempt " + tentativa + " waits " + esperaMs + " ms");
            esperaMs *= 2;
        }
    }
}
```

```output
attempt 1 waits 100 ms
attempt 2 waits 200 ms
attempt 3 waits 400 ms
```

```notes
6 = "Dobre a espera depois de cada tentativa."
```

## incident-lost-order.log

{{quiz:c1-incident-1}}
