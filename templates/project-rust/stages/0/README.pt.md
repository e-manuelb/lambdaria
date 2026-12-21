# Etapa 0: o esqueleto roda

O serviço de chamados começa pequeno: uma rota que avisa que ele está de pé.
Nesta etapa você põe o projeto para rodar na sua máquina e vê o primeiro
teste passar, aqui e no GitHub Actions.

## O que o serviço precisa fazer

- Escutar na porta da variável de ambiente `PORT` (8080 se ela não existir).
- Responder `GET /health` com `200 OK` e o corpo JSON `{"status":"ok"}`.

O template já faz as duas coisas, então esta etapa é sobre as ferramentas:
compilar, rodar, chamar e testar.

## Rode o serviço

```sh
cargo run
```

Em outro terminal:

```sh
curl -i http://localhost:8080/health
```

Você deve ver `HTTP/1.1 200 OK` e `{"status":"ok"}`. Para parar o serviço,
use Ctrl-C.

## Rode os testes da etapa

Os testes sobem o seu serviço numa porta livre e falam com ele por HTTP:

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_0
```

A primeira linha copia os testes da sua própria pasta `stages/`, o que
ajuda enquanto você trabalha. No GitHub, o workflow baixa os testes
oficiais na tag de `lambdaria.toml`; para fazer o mesmo aqui, rode
`scripts/fetch-suites.sh` sem a variável.

## Pronto quando

`lambdaria / stage-0` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
