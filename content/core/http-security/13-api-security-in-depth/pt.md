+++
title = "Segurança de API a fundo"
npc = "Guardiã Zenaide"
hello = [
  "Muralha interna. Não pergunto primeiro quem você é; pergunto o que carrega e quem mandou cortar.",
  "Uma chave abre a porta para a qual foi feita, e mais nada. Toda porta que abro vai para o livro de registro.",
]
after = "Chaves estreitas, vida curta, hashes no cofre e cada passagem anotada. Essa muralha se sustenta."

[techniques.narrow-before-sharing]
name = "Estreitar antes de compartilhar"
desc = "Uma capability entregue a outra pessoa é estreitada antes com caveats: um recurso, uma ação, validade curta. Estreitar não exige chamar o emissor."

[techniques.hash-tokens-at-rest]
name = "Token aleatório, hash em repouso"
desc = "O token sai da fonte aleatória segura e só o hash dele é guardado, então uma cópia do banco não rende token utilizável."

[techniques.service-and-user]
name = "Serviço e usuário, os dois conferidos"
desc = "Uma chamada feita por um usuário leva o serviço (act) e o usuário (sub); quem recebe confere o escopo do serviço e os direitos do usuário."

[techniques.log-the-decision]
name = "Registrar a decisão, não o segredo"
desc = "O log de auditoria guarda quem, o quê, qual recurso e a decisão, negativas incluídas, e nunca um token, uma senha ou um payload inteiro."

[[further_reading]]
title = "API Security in Action"
author = "Neil Madden"
chapter = "capítulos 3, 6, 8, 9 e 11"
+++

# Quem pode o quê: papéis, atributos, capabilities

- RBAC agrupa permissões em papéis. É fácil de auditar e quebra quando a regra depende do dado: um papel por cliente ou por limite é explosão de papéis.
- ABAC decide por uma política sobre atributos do sujeito, do recurso e do contexto. Regras são alternativas: um allow basta. O padrão é negar.
- Uma capability leva o direito consigo. Macaroon é um token que qualquer um estreita com caveats e ninguém alarga, então delegar não chama o emissor.
- Papéis servem a deveres amplos, atributos a regras sobre o dado, capabilities a compartilhar uma coisa só.

## ideia.md

```md
# Três jeitos de responder "pode?"
**RBAC** (Role-Based Access Control): usuário, depois papéis, depois permissões. Deveres fixos como `clerk` e `auditor`.
**ABAC** (Attribute-Based Access Control): uma política sobre atributos de sujeito, recurso e contexto, como a hora ou a rede.
**Capability**: quem tem o token pode o que ele diz, sem consultar conta.
**Macaroon**: capability com **caveats** (validade, ação, recurso). Cada caveat só estreita, e quem segura o token soma um offline.
Confira no recurso, a cada requisição. Negue por padrão.
```

## politica.yaml

```yaml
roles:
  clerk: [invoice:read, invoice:create]
  auditor: [invoice:read, report:read]
rules:
  - action: invoice:approve
    allow_if:
      - subject.department == resource.department
      - resource.amount <= subject.approval_limit
      - subject.id != resource.created_by
default: deny
capability:
  grants: report:read on report/7
  caveats:
    - expires < 2026-12-20T00:00Z
    - action = report:read
```

```notes
2 = "RBAC: papel é o nome de um conjunto de permissões."
10 = "Nada permitiu: nega."
14 = "Caveats só estreitam o direito, e somar um não chama ninguém."
```

## armadilha-regras.yaml

{{quiz:c1-trap-1}}

## incidente-link.log

{{quiz:c1-incident-1}}

# Tokens que se pode retomar

- Token autocontido é assinado e a API o confere sozinha: barato, mas revogar espera o exp, a menos que se some estado. Com banco de tokens o token é opaco: cada requisição consulta, e revogar é um update.
- Escolha pela janela aceitável: quanto tempo um token roubado pode viver depois do "pare"? É comum o híbrido: acesso autocontido curto, refresh opaco revogável. Aqui vai além do mestre de sessão e token.
- Guarde só o hash de cada token. Um token aleatório de 128 bits ou mais pede só hash rápido, porque não há o que adivinhar; hash lento é para senha. Gere na fonte aleatória segura, nunca do relógio ou do id do usuário.
- Assinado não é secreto: qualquer um lê as claims. Para escondê-las, cifre o token, ou guarde as claims no banco e mande um token opaco.

## ideia.md

```md
# Onde mora o estado
**Autocontido**: assinatura mais claims, a API não chama ninguém. Revoga esperando o `exp`, com lista de bloqueio ou com versão por usuário.
**Banco de tokens**: o token é um identificador aleatório; a linha guarda usuário, escopos, validade e revogação.
**Hash em repouso**: grave o sha256 do token; o token em si só existe no cliente.
**Aleatório**: 128 bits ou mais da fonte aleatória segura.
**Cifre as claims** quando o payload deve ficar privado.
```

## tokens.sql

```sql
CREATE TABLE api_token (
  token_hash CHAR(64) PRIMARY KEY, -- sha256 do token
  user_id    BIGINT NOT NULL,
  scopes     TEXT NOT NULL,
  expires_at TIMESTAMP NOT NULL,
  revoked_at TIMESTAMP
);
-- por requisição: faça o hash do que chegou e consulte
SELECT user_id, scopes FROM api_token
 WHERE token_hash = :hash_of_presented_token
   AND revoked_at IS NULL AND expires_at > now();
-- revoga todos os tokens de um usuário
UPDATE api_token SET revoked_at = now()
 WHERE user_id = :user;
```

```notes
2 = "Só o hash é guardado: uma tabela copiada não tem token utilizável."
9 = "O custo de revogar na hora: esta consulta roda no caminho quente, muitas vezes com cache de poucos segundos."
```

## armadilha-emissao.txt

{{quiz:c2-trap-1}}

## incidente-copia.log

{{quiz:c2-incident-1}}

# Serviço a serviço: quem chama, e por quem

- Sem usuário, o serviço se autentica como ele mesmo (client credentials, como no OAuth). Três jeitos: segredo compartilhado; o JWT bearer grant, em que o serviço assina uma asserção curta com a chave privada e a troca por um access token; ou mTLS, em que o certificado é a identidade.
- O mTLS prova qual serviço chama, não por quem. O servidor deve exigir o certificado, e certificados devem ser curtos e renovados por máquina.
- Cada serviço tem credencial própria e escopos mínimos: um segredo comum a todos faz qualquer vazamento ser total.
- Quando um usuário disparou a chamada, quem recebe precisa das duas identidades. Repassar o token do usuário o espalha; usar os direitos largos do serviço deixa o usuário pegá-los emprestado (confused deputy). Troque o token e autorize também pelos direitos do usuário.

## ideia.md

```md
# Duas identidades numa chamada
**Credencial do serviço**: quem chama. Um segredo, uma asserção assinada (**JWT bearer grant**) ou **mTLS**.
**Contexto do usuário**: por quem. No token trocado, `sub` é o usuário, `act` é o serviço, `aud` é quem recebe.
**Confused deputy**: um serviço com direitos largos é levado a usá-los por um usuário que não os tem.
Quem recebe confere o escopo do serviço **e** os direitos do usuário.
```

```notes
3 = "O usuário fica em sub; act diz qual serviço age."
```

## ledger.yaml

```yaml
tls:
  client_auth: require
  trusted_ca: internal-ca
  max_cert_lifetime: 24h
callers:
  billing: [ledger:write]
  reports: [ledger:read]
authorize:
  also_check: user
default: deny
```

```notes
2 = "require: conexão sem certificado válido é fechada no handshake."
6 = "Escopos pequenos, uma entrada por serviço."
```

## troca.txt

```text
# transcrição ilustrativa, não é saída de ferramenta
# 1. billing se prova com uma asserção assinada
POST /token
  grant_type = urn:ietf:params:oauth:grant-type:jwt-bearer
  assertion  = {iss: billing, sub: billing, aud: auth, exp: +60s}
  scope      = ledger:write
200 {access_token: ..., expires_in: 300}
# 2. em nome de um usuário: token exchange
POST /token
  grant_type    = urn:ietf:params:oauth:grant-type:token-exchange
  subject_token = <o token do usuário>
  audience      = ledger
200 {sub: user-42, act: {sub: billing}, aud: ledger}
```

```notes
5 = "Assinada com a chave privada do billing: o servidor de autorização guarda só a pública."
```

## armadilha-mtls.yaml

{{quiz:c3-trap-1}}

## incidente-extrato.log

{{quiz:c3-incident-1}}

# Ver e limitar: auditoria, rate limit, STRIDE

- Um log de auditoria responde quem fez o quê em qual recurso, quando, de onde e se foi permitido. Registre as negativas também, o serviço que age ao lado do usuário, e um id de requisição. Mantenha-o só de acréscimo e separado do log de depuração.
- Ele nunca guarda tokens, senhas ou payloads inteiros: o log é lido por mais gente do que o dado.
- Rate limit é controle de segurança, não só proteção de carga: deixa lentos o chute de senha, o chute de token, a enumeração e a raspagem. Limite por identidade (conta, chave de API) e por endpoint, mais apertado em login e recuperação, e responda 429 com Retry-After. Só por endereço, pune todos atrás de um proxy e deixa passar uma botnet.
- STRIDE percorre cada parte de um diagrama de fluxo de dados, em cada fronteira de confiança, com seis perguntas. Cada uma tem um controle desta ilha.

## stride.md

```md
# STRIDE: seis perguntas por fronteira
**S**poofing: alguém pode se passar por outro?
**T**ampering: o dado pode mudar no caminho ou parado?
**R**epudiation: alguém pode negar que fez?
**I**nformation disclosure: alguém pode ler o que não deve?
**D**enial of service: alguém pode esgotar o serviço?
**E**levation of privilege: alguém pode ganhar direitos?
Anote cada ameaça, seu controle e o que fica aceito.
```

```panel
kind = "table"
title = "Um controle para cada letra"
header = ["Letra", "Controle típico"]
rows = [
  ["Spoofing", "login, mTLS, asserção assinada"],
  ["Tampering", "TLS, assinaturas, hashes"],
  ["Repudiation", "log de auditoria"],
  ["Information disclosure", "claims cifradas, o mínimo de dados, tokens estreitos"],
  ["Denial of service", "rate limit, cotas"],
  ["Elevation of privilege", "negar por padrão, conferir no recurso"],
]
```

## evento-auditoria.json

```json
{
  "ts": "2026-12-13T10:14:07Z",
  "event": "invoice.approve",
  "decision": "deny",
  "reason": "amount_over_limit",
  "subject": "user-42",
  "acting_service": "billing",
  "resource": "invoice/981",
  "ip": "203.0.113.9",
  "request_id": "r-7f3a"
}
```

```notes
5 = "O motivo da decisão: a investigação começa aqui."
8 = "O recurso pelo id, nunca pelo conteúdo."
10 = "O id da requisição liga esta linha aos logs dos outros serviços."
```

## armadilha-auditoria.txt

{{quiz:c4-trap-1}}

## incidente-limite.log

{{quiz:c4-incident-1}}
