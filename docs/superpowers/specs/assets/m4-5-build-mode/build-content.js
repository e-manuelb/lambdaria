/* M4.5 · build mode reference · illustrative content (synthetic). In the real client this comes from the server
   (stage list, island names, incidents) and from the track's workshop files. Nothing here is lesson or quiz text. */
const TRACKS = {
  rust: { name: 'Rust', band: { light: '#f2a072', base: '#d0663a', dark: '#8a3a1c' }, template: 'lambdaria/lambdaria-project-rust' },
  python: { name: 'Python', band: { light: '#86e0c4', base: '#3fae8f', dark: '#1f6a54' } },
};
// stage → island map is illustrative (the real map lives in the track's project file)
const STAGES = [
  { glyph: 'pulse', island: { pt: 'Fundamentos', en: 'Fundamentals' }, title: { pt: 'O esqueleto roda: GET /health', en: 'The skeleton runs: GET /health' } },
  { glyph: 'ticket', island: { pt: 'Redes', en: 'Networking' }, title: { pt: 'CRUD de tickets', en: 'Ticket CRUD' } },
  { glyph: 'pages', island: { pt: 'Backend: Axum, Tokio e sqlx', en: 'Backend: Axum, Tokio & sqlx' }, title: { pt: 'Paginação e idempotência', en: 'Pagination and idempotency' },
    guide: { pt: 'Liste os tickets em páginas com um cursor estável e faça o POST aceitar a chave Idempotency-Key: o mesmo pedido duas vezes cria um ticket só.',
      en: 'List tickets in pages with a stable cursor and make POST accept the Idempotency-Key header: the same request twice creates one ticket.' } },
  { glyph: 'db', island: { pt: 'Dados', en: 'Data' }, title: { pt: 'Postgres, migrações e transações', en: 'Postgres, migrations and transactions' } },
  { glyph: 'lock', island: { pt: 'HTTP e Segurança', en: 'HTTP & Security' }, title: { pt: 'Login e permissão por ticket', en: 'Login and per-ticket permission' } },
  { glyph: 'mail', island: { pt: 'Arquitetura', en: 'Architecture' }, title: { pt: 'Outbox e eventos', en: 'Outbox and events' } },
  { glyph: 'shield', island: { pt: 'Concorrência e Async', en: 'Concurrency & Async' }, title: { pt: 'Timeouts, novas tentativas, disjuntor', en: 'Timeouts, retries, circuit breaker' } },
  { glyph: 'graph', island: { pt: 'Escala e Observabilidade', en: 'Scale & Observability' }, title: { pt: 'Logs, métricas e trace ids', en: 'Logs, metrics and trace ids' } },
  { glyph: 'flag', island: { pt: 'Runtime e Desempenho', en: 'Runtime & Performance' }, title: { pt: 'Fechamento: tudo passa + README', en: 'Wrap-up: everything passes + README' } },
];
// the mix shown in the "linked" shots: 0 and 1 passed, 2 failed, 3 passed but waiting for its island, 4–8 not checked
const MIX = ['passed', 'passed', 'failed', 'waiting', 'none', 'none', 'none', 'none', 'none'];

const EXERCISES = [
  { file: 'contar_palavras', title: { pt: 'Contar palavras', en: 'Count words' } },
  { file: 'validar_ticket', title: { pt: 'Validar um ticket', en: 'Validate a ticket' } },
  { file: 'paginar_lista', title: { pt: 'Paginar uma lista', en: 'Paginate a list' } },
  { file: 'sem_duplicados', title: { pt: 'Remover duplicados mantendo a ordem', en: 'Remove duplicates keeping the order' } },
];
// the open exercise in the IDE shots (exercise 01); statement + stub + tests
const EX1 = {
  statement: {
    pt: ['Escreva contar_palavras(texto) que devolve um dicionário palavra → quantas vezes aparece.', 'Ignore maiúsculas e a pontuação (, . ! ?).', 'Texto vazio devolve {}.'],
    en: ['Write contar_palavras(texto) that returns a dict word → how many times it appears.', 'Ignore case and punctuation (, . ! ?).', 'Empty text returns {}.'],
  },
  stub: [
    'def contar_palavras(texto):',
    '    contagem = {}',
    '    for palavra in texto.lower().split():',
    '        contagem[palavra] = contagem.get(palavra, 0) + 1',
    '    return contagem',
  ],
  tests: [
    'from solucao import contar_palavras',
    '',
    'def test_vazio():',
    '    assert contar_palavras("") == {}',
    '',
    'def test_maiusculas():',
    '    assert contar_palavras("Oi oi") == {"oi": 2}',
    '',
    'def test_ignora_pontuacao():',
    '    assert contar_palavras("oi, oi") == {"oi": 2}',
  ],
};

const INCIDENTS = [
  { id: 'slow-db', state: 'closed', needs: 3, issue: 12,
    title: { pt: 'Banco lento', en: 'Slow database' },
    story: { pt: 'A lista de tickets leva 4 s. Falta um índice na coluna de busca.', en: 'The ticket list takes 4 s. The search column is missing an index.' } },
  { id: 'retry-storm', state: 'open', needs: 3, issue: 15,
    title: { pt: 'Tempestade de novas tentativas', en: 'Retry storm' },
    story: { pt: 'Um cliente repete o pedido sem esperar e derruba o serviço. Faça as tentativas esperarem cada vez mais.', en: 'A client retries without waiting and takes the service down. Make retries wait longer each time.' } },
  { id: 'unbounded-query', state: 'offered', needs: 2,
    title: { pt: 'Consulta sem limite', en: 'Unbounded query' },
    story: { pt: 'Alguém pediu todos os tickets de uma vez e a memória acabou. Ponha um teto na página.', en: 'Someone asked for every ticket at once and memory ran out. Put a cap on the page size.' } },
  { id: 'pool-exhausted', state: 'locked', needs: 6,
    title: { pt: 'Pool de conexões esgotado', en: 'Connection pool exhausted' },
    story: { pt: 'Sob carga, os pedidos esperam uma conexão que nunca chega.', en: 'Under load, requests wait for a connection that never comes.' } },
  { id: 'dup-events', state: 'locked', needs: 5,
    title: { pt: 'Eventos duplicados', en: 'Duplicate events' },
    story: { pt: 'O mesmo evento sai duas vezes depois de um reinício.', en: 'The same event goes out twice after a restart.' } },
];

const PLAYER = { name: 'Lia', login: 'lia-dev', repo: 'lia-dev/tickets-rust', branch: 'main', linked: { pt: '12 de dez.', en: 'Dec 12' } };
const OTHER = { name: 'Enzo', login: 'enzo-rs', repo: 'enzo-rs/tickets-rust',
  look: { id: 'enzo', skin: '#c68a5e', hair: '#2a1a12', shirt: '#3f6fb0', pants: '#2e2a3a' } };
