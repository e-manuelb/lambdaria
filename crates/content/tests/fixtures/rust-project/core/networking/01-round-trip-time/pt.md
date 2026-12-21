+++
title = "Tempo de ida e volta"
npc = "Piloto Ada Ping"
hello = [
  "Toda mensagem que você envia precisa voltar antes de você saber que chegou.",
  "Vamos cronometrar essa viagem.",
]
after = "Agora você distingue uma rede lenta de um servidor lento."

[techniques.measure-rtt]
name = "Medir a ida e volta"
desc = "Tempo entre enviar um pedido e receber a resposta."

[techniques.set-timeouts]
name = "Definir um timeout"
desc = "Desistir de esperar depois de um tempo conhecido, em unidade conhecida."
+++

# O que é uma ida e volta

- O tempo de ida e volta (RTT) vai do envio até a resposta.
- Ele inclui os dois sentidos, não só um.

## idea.md

```md
# Tempo de ida e volta

Um pedido viaja até o servidor, e a resposta viaja de volta.
O RTT é o tempo entre enviar e receber a resposta.
```

```notes
3 = "Os dois sentidos contam."
```

```panel
kind = "flow"
title = "Uma ida e volta"
steps = ["cliente envia", "servidor responde", "cliente recebe"]
```

## Rtt.java

```java
public class Rtt {
    public static void main(String[] args) {
        long enviadoEm = 100;
        long respostaEm = 160;
        System.out.println("rtt = " + (respostaEm - enviadoEm) + " ms");
    }
}
```

```output
rtt = 60 ms
```

```notes
5 = "Hora da resposta menos hora do envio."
```

## Wait.java

{{quiz:c1-trap-1}}

# Extra: quando a viagem demora demais

- Um timeout transforma uma resposta lenta em um erro claro.

## incident-slow-login.log

{{quiz:c2-incident-1}}
