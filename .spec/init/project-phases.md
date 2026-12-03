# Flash Sale de Ingressos (Rust) — Project Phases

<!-- inputs: project-description.md@sha256:bf3f3d600636 user-stories.md@sha256:3401bde762e5 database-schema.md@sha256:dafe930edda3 -->

## Overview

A construção segue a regra **fundação primeiro**. As três primeiras fases montam a base:

- **Phase 1:** ambiente, `.env` e limpeza do scaffold.
- **Phase 2:** banco, models com os relacionamentos completos e seed.
- **Phase 3:** fundação do frontend (tokens, fontes e componentes da base de design).

Em seguida vêm os fluxos:

- **Phase 4:** leitura da API (evento e stats).
- **Phase 5:** checkout, o núcleo transacional com `SELECT … FOR UPDATE` e o mapeamento de concorrência para 409.
- **Phase 6:** reset do benchmark.
- **Phase 7:** tela de checkout.
- **Phase 8:** verificação final, incluindo o critério de pronto com k6 (script externo a este repo).

São **8 fases**, e cada uma cabe em uma sessão de agente. As fases são referenciadas por número (`Phase 5`, `Phase 5.2`). **O MVP fecha na Phase 8**: o projeto só está pronto quando o critério do k6 (reset 100, 5.000 compras, `sold_tickets = 100`, `remaining_tickets = 0`, zero 5xx) for verificado. Antes de usar qualquer API do framework, o agente deve consultar a doc do `laravel-rust` 0.1.4 (skill `writing-laravel-rust-apps`, `<docs>/*.md`) e nunca adivinhar a partir do Laravel PHP.

**Conventions:**
- `[ ]` pendente · `[x]` já feito no codebase.
- Fases e sub-fases são numeradas (`Phase 1`, `Phase 5.3`) para referência pelos agentes de IA.
- Tarefas com regra de negócio listam os **feature tests** a gerar (`cargo test`, `#[laravel::test]`). Tarefas só de frontend listam **critérios de aceite** verificáveis e um **Design ref**.
- **Contrato externo é lei:** rotas, payloads, status e textos definidos aqui precisam ser iguais nas stacks PHP e Go. Não mude nomes de campos, códigos nem mensagens.
- **Textos fixos (pt-BR, iguais nas 3 stacks):**
  - 422 `message`: `"Os dados informados são inválidos."`
  - `errors.event_id`: `["Informe um evento válido."]`
  - `errors.email`: `["Informe um e-mail válido."]`
  - `errors.quantity`: `["A quantidade deve ser entre 1 e 4."]`
  - `errors.total_tickets`: `["O total de ingressos deve ser um número inteiro maior ou igual a zero."]`
  - 409: `"Ingressos esgotados."` (`sold_out`), `"Este e-mail já comprou para este evento."` (`already_purchased`), `"Muita concorrência, tente novamente."` (`conflict`).
  - Cada campo inválido traz exatamente uma mensagem, e só os campos inválidos aparecem em `errors`.

---

## Phase 1: Fundação — Ambiente, configuração e limpeza do scaffold

**Goal:** deixar o projeto configurado só pelo `.env`, com banco de teste isolado e sem o scaffold de demonstração. · **Depends on:** none · **Covers:** US-4.3, workflow 6

### Phase 1.1: Toolchain existente

- [x] **Task:** stack Laravel for Rust 0.1.4 + Inertia v3 + React 19 + TypeScript + Tailwind 4 + Vite Plus instalada e compilando.
  - **Acceptance criteria:**
    - `Cargo.toml` tem `laravel-rust` com a feature `database-mysql`, e o `package.json` tem `@inertiajs/react`, `react`, `tailwindcss` e `vite-plus`.
    - `src/app.rs` registra o middleware Inertia (`HandleInertiaRequests`) e as rotas web e api.
  - **Traces:** US-4.3, workflow 6

- [x] **Task:** harness de testes com banco isolado por teste (`src/testing.rs` com `.refresh_database()`).
  - **Acceptance criteria:**
    - `src/testing.rs` usa `for_testing` + `refresh_database()`, e `cargo test` executa os testes `#[laravel::test]` em `tests/`.
  - **Traces:** US-4.3

- [x] **Task:** CORS liberado para `api/*` (`src/config/cors.rs`).
  - **Acceptance criteria:**
    - O config de CORS cobre `paths: ["api/*"]` com métodos e origens `Any`.
  - **Traces:** US-4.3

### Phase 1.2: Configuração por ambiente

- [ ] **Task:** adicionar as chaves de ambiente que faltam ao `.env` e ao `.env.example`.
  - **Acceptance criteria:**
    - `.env` e `.env.example` têm `PAYMENT_LATENCY_MS=50` e `SERVER_PORT=8000` (nome da variável conforme `deployment.md` do framework; confirmar em `configuration.md`/`development.md`).
    - `.env.example` passa a usar `DB_CONNECTION=mysql` e `DATABASE_URL=mysql://root:password@127.0.0.1:3306/flashsalesrust` (hoje aponta para postgres).
    - Nenhum valor de conexão, porta ou latência fica fixo no código Rust; o código só lê do `.env` ou do config.
  - **Traces:** US-4.3, US-2.1

- [ ] **Task:** criar a seção de config `checkout` (por exemplo `src/config/checkout.rs`, com `#[derive(Section)]` como `services.rs`) que expõe `payment_latency_ms: u64`, lida de `PAYMENT_LATENCY_MS` com padrão `50`.
  - **Acceptance criteria:**
    - Sem `PAYMENT_LATENCY_MS` no ambiente, o valor efetivo é `50`.
    - Com `PAYMENT_LATENCY_MS=0`, o valor é `0` e a espera é desativada (a Phase 5 consome isso).
    - Um valor não numérico não derruba a aplicação com panic: cai no padrão 50 ou falha na inicialização com mensagem clara (escolher o comportamento suportado pelo framework).
  - **Feature tests:**
    - `payment_latency_defaults_to_50_ms` → sem a env var, o config retorna 50.
    - `payment_latency_can_be_zero` → com `PAYMENT_LATENCY_MS=0` (via `with_envs`), o config retorna 0.
  - **Traces:** US-2.1, US-4.3

- [ ] **Task:** banco de testes MySQL separado: criar `.env.testing` (copiado do `.env`) com `DATABASE_URL=mysql://root:password@127.0.0.1:3306/flashsalesrust_test`, e adicionar `("PAYMENT_LATENCY_MS", "0")` aos overrides de `src/testing.rs`.
  - **Acceptance criteria:**
    - `cargo test` não toca o banco `flashsalesrust` de desenvolvimento (o framework cria as cópias `flashsalesrust_test_N`).
    - Os testes rodam sem a espera de pagamento por padrão.
  - **Traces:** US-4.3

### Phase 1.3: Limpeza do scaffold

- [ ] **Task:** remover a demonstração do starter: rota `GET /api/version` e o teste dela; página `Welcome.tsx`, pasta `resources/js/pages/welcome/` (terrain), handler `welcome.rs` e o teste da Welcome; dependências `vgpu` e `@vgpu/wgsl` se ficarem sem uso.
  - **Acceptance criteria:**
    - `laravel route:list` (ou `cargo run -- route:list`) lista só `GET /`, `GET /api/events/{event}`, `GET /api/events/{event}/stats`, `POST /api/checkout`, `POST /api/admin/reset` e o health `/up` (as rotas novas entram nas Phases 4–7; aqui basta não sobrar nenhuma rota de demo).
    - `Error.tsx` e o middleware Inertia continuam funcionando.
    - `cargo clippy --all-targets` e `npm run types:check` passam.
  - **Traces:** US-4.3

- [ ] **Task:** tirar o worker de fila do `npm run dev` (filas estão fora do escopo): o script `dev` passa a rodar só `dev:server` e `dev:vite`, e `dev:queue` é removido.
  - **Acceptance criteria:**
    - `npm run dev` sobe o servidor Rust (`cargo run`) e o Vite, sem processo `queue:work`.
  - **Traces:** US-4.3

- [ ] **Task:** registrar o requisito de Node: o `engines` pede `^22.18 || ^24.11 || >=26`, e a máquina tem v20.19.6.
  - **Acceptance criteria:**
    - `npm run build` e `npm run dev` funcionam numa versão de Node suportada; se a v20 quebrar o Vite Plus, documentar no README a versão exigida (sem mexer no `engines`).
  - **Traces:** US-4.3

---

## Phase 2: Fundação — Banco, models e seed

**Goal:** criar as tabelas `events` e `orders` exatamente como o schema DBML, os models com os relacionamentos completos, as factories e o seed do evento. · **Depends on:** Phase 1 · **Covers:** tabelas `events`, `orders`; US-4.3, US-2.3, US-2.2

### Phase 2.1: Migrations

- [ ] **Task:** criar a migration da tabela `events` em `database/migrations/` (siga o padrão `0001_01_01_00000N_*.rs` com timestamp atual), usando o schema builder (`<docs>/schema.md`, `migrations.md`).
  - **Acceptance criteria:**
    - Colunas: `id()`, `name` string(255) not null, `price_cents` integer `.unsigned()`, `total_tickets` integer `.unsigned()`, `remaining_tickets` integer `.unsigned()` e `timestamps()`.
    - `CHECK` nomeado `events_remaining_tickets_check` com `remaining_tickets >= 0` (`table.check(...)`, ver `schema.md`).
    - Engine InnoDB (o padrão do MySQL); `laravel migrate` roda limpo do zero.
  - **Feature tests:**
    - `events_rejects_negative_remaining_tickets` → um `UPDATE` que deixaria `remaining_tickets` negativo falha no banco (`db::is_check_violation` ou erro de unsigned) e o valor anterior se mantém.
  - **Traces:** tabela events, US-2.2, US-2.5

- [ ] **Task:** criar a migration da tabela `orders`.
  - **Acceptance criteria:**
    - Colunas: `id()`, `event_id` big integer com FK para `events.id` (`ON DELETE CASCADE`), `email` string(255) not null, `quantity` tiny integer `.unsigned()`, `total_cents` integer `.unsigned()` e `timestamps()`.
    - Índice único composto `orders_event_id_email_unique` em `(event_id, email)`, que também serve à FK, então não é preciso um índice extra em `event_id`.
    - `CHECK` `orders_quantity_check` com `quantity BETWEEN 1 AND 4`.
  - **Feature tests:**
    - `orders_enforce_one_purchase_per_email_per_event` → inserir dois pedidos com o mesmo `(event_id, email)` falha com `db::is_unique_violation`.
    - `orders_unique_email_is_case_insensitive` → `A@B.com` e `a@b.com` no mesmo evento violam o índice (collation `*_ci` padrão do MySQL); documenta o comportamento.
  - **Traces:** tabela orders, US-2.3

### Phase 2.2: Models e factories

- [ ] **Task:** criar o model `Event` em `src/models/event.rs` (`#[model]`, padrão de `user.rs`) com campos `id: i64`, `name: String`, `price_cents`, `total_tickets`, `remaining_tickets` (inteiros sem sinal compatíveis, como `u32`), `created_at` e `updated_at`, e o relacionamento `orders()` **has many** `Order` (`<docs>/model-relationships.md`).
  - **Acceptance criteria:**
    - `Event` expõe a constante de domínio do seed (`DEFAULT_TOTAL_TICKETS = 100`, nome `"Beer and Code Conf 2027"`, `price_cents = 15000`), usada pelo seeder e pelo reset; não há outro valor fixo duplicado no código.
    - O relacionamento `orders()` funciona e retorna os pedidos do evento.
    - `EventFactory` fica no mesmo arquivo e cria um evento válido (por padrão, os valores do seed).
  - **Feature tests:**
    - `event_has_many_orders` → um evento com 2 pedidos retorna 2 em `orders()`.
  - **Traces:** tabela events, US-1.1, US-4.3

- [ ] **Task:** criar o model `Order` em `src/models/order.rs` com `id`, `event_id`, `email`, `quantity`, `total_cents`, `created_at` e `updated_at`, e o relacionamento `event()` **belongs to** `Event`. Exportar `Event`, `EventFactory`, `Order` e `OrderFactory` em `src/models/mod.rs`.
  - **Acceptance criteria:**
    - A serialização JSON de `created_at` sai em ISO 8601 UTC com precisão de segundos e sufixo `Z` (`"2026-12-02T12:00:00Z"`), o formato do contrato. Se o `Timestamp` padrão serializar de outro jeito, formatar explicitamente na resposta (Phase 5).
    - `OrderFactory` cria um pedido válido vinculado a um evento (`quantity` 1..4, `email` único via faker e `total_cents = quantity × price_cents`).
  - **Feature tests:**
    - `order_belongs_to_event` → `order.event()` retorna o evento dono.
  - **Traces:** tabela orders, US-2.1

### Phase 2.3: Seed

- [ ] **Task:** substituir o seeder padrão (`database/seeders/mod.rs`, hoje cria um "Test User") pelo seed do evento `id = 1`: `"Beer and Code Conf 2027"`, `price_cents = 15000`, `total_tickets = 100`, `remaining_tickets = 100`. O seed deve ser **idempotente** (`update_or_create`/`upsert` por `id`, `<docs>/seeding.md`).
  - **Acceptance criteria:**
    - `laravel migrate:fresh --seed` deixa exatamente 1 linha em `events` com os valores acima e 0 linhas em `orders`.
    - Rodar `laravel db:seed` duas vezes seguidas não falha nem duplica o evento.
  - **Feature tests:**
    - `database_seeder_creates_the_flash_sale_event` → depois do seed, o evento 1 tem os valores esperados.
    - `database_seeder_is_idempotent` → rodar o seeder 2× mantém 1 evento.
  - **Traces:** tabela events, US-4.3

---

## Phase 3: Fundação — Frontend (design system e componentes)

**Goal:** implementar os tokens visuais, as fontes e os componentes reutilizáveis da base de design, sem regra de negócio. · **Depends on:** Phase 1 · **Covers:** US-3.1, US-3.2 (base visual)

> A base de design é um HTML empacotado (abrir no navegador): o board **"Checkout"** (1280×800) mostra a tela completa e o board **"Componentes e estados"** mostra paleta, tipografia e estados. As cores, tamanhos e textos abaixo foram extraídos dela. **Divergências decididas pelo dev:** a linha "[Data e horário] · [Local]" sob o título **é removida**, e o contador usa `total`/`vendidos` vindos de `GET /api/events/1/stats`.

### Phase 3.1: Tokens e tipografia

- [ ] **Task:** definir os tokens no CSS do Tailwind 4 (`@theme` no CSS de entrada): fundo `#0E0F12`, superfície `#16181D`, elevado `#1E2128`, texto `#F3F3EF`, texto secundário `#A3A8B3`, texto terciário `#8A909B`/`#6F7580`, destaque `#FFB020` (hover `#FFC85C`), sucesso `#5EE0A8` (fundo `#10241B`, borda `#2D6A4F`), alerta `#FF8A6B` (barra crítica `#FF7A59`, fundo `#26170F`, borda `#6B3A24`), borda `#2A2E37`/`#3A3F4A`; keyframes `pulse` e `spin`; foco `outline: 2px solid #FFB020; outline-offset: 2px`; placeholder `#6F7580`.
  - **Acceptance criteria:**
    - Todas as cores da seção "Cores" do board "Componentes e estados" existem como tokens nomeados e nenhuma cor aparece solta nos componentes.
    - O `body` usa o fundo `#0E0F12` e o texto `#F3F3EF`.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → seção Cores
  - **Traces:** US-3.1

- [ ] **Task:** carregar as fontes localmente via pacotes `@fontsource` (sem CDN): **Space Grotesk 700** (títulos e botões), **Inter 400/500/600** (texto) e **JetBrains Mono 700/400** (números, preço, status HTTP e stack). Expor como `font-display`, `font-sans` e `font-mono` no tema.
  - **Acceptance criteria:**
    - O título do evento renderiza em Space Grotesk 700 com 56px no desktop, e o contador em JetBrains Mono 700.
    - Nenhuma requisição a `fonts.googleapis.com` na tela.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → seção Tipografia
  - **Traces:** US-3.1

### Phase 3.2: Componentes

- [ ] **Task:** criar o layout `CheckoutLayout`: header com o logo (quadrado 36px na cor de destaque com o ícone de raio) + "Flash Sale" (Space Grotesk 700, 19px) à esquerda e "Rodando em" + o pill `Rust` (mono 700, 13px, fundo elevado, borda, `border-radius: 999px`) à direita; `main` com `max-width: 1120px`, padding `16px 32px 64px`, `flex-wrap`, gap 32px, `section` com `flex: 999 1 520px` e `aside` com `flex: 1 1 380px`.
  - **Acceptance criteria:**
    - Em 1280px, o layout tem duas colunas como no board "Checkout"; abaixo de ~950px, o `aside` quebra para baixo sem overflow horizontal.
    - O pill mostra o texto fixo `Rust` (identifica esta stack).
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Checkout" → header/main
  - **Traces:** US-3.1

- [ ] **Task:** criar o componente `StockCounter` (props `remaining`, `total`, `sold`): card de superfície (radius 20px, padding 28px) com o rótulo "Ingressos restantes", o indicador "ao vivo · atualiza a cada 1s" com ponto verde pulsando, o número `remaining` (mono 700, 96px) + "/ {total}" (mono, 24px, secundário), a barra de 10px com largura `pct%` e transição `width .4s`, e o rodapé "{sold} vendidos" · "{pct}% do estoque".
  - **Acceptance criteria:**
    - `pct = round(remaining / total × 100)`; com `total = 0`, `pct = 0` (sem divisão por zero).
    - Estado **normal** (`pct > 20`): número `#F3F3EF`, barra na cor de destaque.
    - Estado **crítico** (`pct ≤ 20` e `remaining > 0`): número `#FF8A6B`, barra `#FF7A59`.
    - Estado **esgotado** (`remaining = 0`): número `#6F7580`, barra vazia.
    - Os três estados batem com a seção "Contador de estoque" (37/100, 12/100, 0/100).
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → Contador de estoque; board "Checkout" → card de restantes
  - **Traces:** US-3.1, US-4.2

- [ ] **Task:** criar os controles do formulário: `EmailField` (label "E-mail", input 52px com placeholder `voce@email.com` e `autocomplete="email"`; estado inválido com `aria-invalid="true"`, borda `#FF7A59` e mensagem com o badge `422` + texto vindo da API) e `QuantitySelector` (`fieldset`/`legend` "Quantidade", grid de 4 botões `1`–`4` com `aria-pressed`, o selecionado preenchido na cor de destaque com texto `#14110A`, e a nota "Até 4 ingressos por e-mail."; área opcional de erro com o badge `422`).
  - **Acceptance criteria:**
    - O seletor só permite os valores 1, 2, 3 e 4, começa em 1 e funciona por teclado (botões focáveis, foco visível).
    - Os estados Vazio, Foco e Erro do e-mail batem com a seção "Campo de e-mail".
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → Campo de e-mail, Quantidade
  - **Traces:** US-3.2

- [ ] **Task:** criar o `BuyButton` com 3 estados: **Padrão** ("Comprar", fundo de destaque, 56px, radius 14px, Space Grotesk 700, 18px), **Enviando** (desabilitado, `aria-busy`, spinner girando e o texto "Processando compra…", opacidade .75) e **Esgotado** (desabilitado, fundo elevado, texto secundário, "Esgotado", `cursor: not-allowed`).
  - **Acceptance criteria:**
    - Os três estados batem com a seção "Botão de compra"; nos estados desabilitados o botão não dispara submit.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → Botão de compra
  - **Traces:** US-3.2

- [ ] **Task:** criar o `FeedbackMessage` com as variantes:
  - **sucesso** (`role="status"`): ícone de check verde, título "Compra confirmada" + badge `201` e o texto "Pedido #{id} · {n} ingresso(s) para {email}".
  - **esgotado** (`role="alert"`, neutro): ícone de proibido, "Ingressos esgotados" + `409` e "Não há estoque suficiente para essa quantidade.".
  - **já comprou** (`role="alert"`, alerta): ícone de usuário com X, "Este e-mail já comprou" + `409` e "Cada e-mail pode comprar uma única vez por evento.".
  - **conflito** (`role="alert"`, neutro, sem design próprio, reaproveita o estilo do esgotado): título "Tente novamente" + `409` e o `message` da API.
  - **Acceptance criteria:**
    - Badges de status em mono 11px com borda; cores e ícones iguais aos da seção "Mensagens de retorno".
    - "1 ingresso" no singular e "N ingressos" no plural.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Componentes e estados" → Mensagens de retorno
  - **Traces:** US-3.2

- [ ] **Task:** criar os helpers de apresentação em `resources/js/lib/`: `formatBRL(cents)` com `Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' })` (`15000` → `R$ 150,00`) e os tipos TS do contrato (`EventPayload`, `StatsPayload`, `OrderPayload`, `ConflictError` com `error: 'sold_out' | 'already_purchased' | 'conflict'` e `ValidationError`).
  - **Acceptance criteria:**
    - Os tipos refletem exatamente os campos do contrato (snake_case), e `npm run types:check` passa.
  - **Traces:** US-3.1, US-3.2

---

## Phase 4: API de leitura — Evento e estatísticas

**Goal:** expor `GET /api/events/{event}` e `GET /api/events/{event}/stats` com o contrato exato. · **Depends on:** Phase 2 · **Covers:** US-1.1, US-4.2; workflows 1 e 4

### Phase 4.1: Evento público

- [ ] **Task:** criar o handler `src/http/handlers/events.rs::show` e registrar `route.get("/events/{event}", events::show)` em `src/routes/api.rs` (o grupo api já prefixa `/api`; confirmar em `routing.md`).
  - **Acceptance criteria:**
    - `GET /api/events/1` → 200 com **exatamente** `{"id":1,"name":"Beer and Code Conf 2027","price_cents":15000,"remaining_tickets":100}`, sem campos extras (sem `total_tickets` nem timestamps).
    - `GET /api/events/999` → 404, e um id não numérico (`/api/events/abc`) → 404, nunca 5xx.
    - Leitura simples, sem lock nem transação.
  - **Feature tests:**
    - `show_event_returns_public_contract` → payload JSON exato com os valores do evento.
    - `show_event_reflects_remaining_tickets` → depois de alterar `remaining_tickets` para 37, a resposta traz 37.
    - `show_unknown_event_returns_404` → 999 → 404.
  - **Traces:** US-1.1, workflow 1

### Phase 4.2: Estatísticas

- [ ] **Task:** criar o handler de sub-recurso `src/http/handlers/event_stats.rs::show` e registrar `route.get("/events/{event}/stats", event_stats::show)`.
  - **Acceptance criteria:**
    - Resposta 200 com exatamente `{"event_id","total_tickets","sold_tickets","orders_count","remaining_tickets"}`.
    - `sold_tickets = SUM(orders.quantity)` (0 quando não há pedidos, nunca `null`) e `orders_count = COUNT(orders)`, ambos filtrados pelo `event_id`.
    - Evento inexistente → 404.
  - **Feature tests:**
    - `stats_after_seed_are_zeroed` → `{"event_id":1,"total_tickets":100,"sold_tickets":0,"orders_count":0,"remaining_tickets":100}`.
    - `stats_sum_quantities_and_count_orders` → com pedidos de quantity 2, 3 e 1 (e `remaining_tickets` ajustado para 94): `sold_tickets = 6`, `orders_count = 3` e `sold + remaining = total`.
    - `stats_unknown_event_returns_404`.
  - **Traces:** US-4.2, workflow 4

---

## Phase 5: Checkout — Núcleo transacional

**Goal:** implementar `POST /api/checkout` com validação 422, a transação com `lock_for_update`, o pagamento simulado e o mapeamento de **toda** falha de concorrência para 409, sem nenhum 5xx por concorrência. · **Depends on:** Phases 2 e 4 · **Covers:** US-2.1, US-2.2, US-2.3, US-2.4, US-2.5; workflow 2

### Phase 5.1: Validação de entrada

- [ ] **Task:** criar o request tipado `CheckoutRequest { event_id, email, quantity }` com `Valid<T>` (`<docs>/validation.md`) no handler `src/http/handlers/checkouts.rs::store`, e registrar `route.post("/checkout", checkouts::store)`.
  - **Acceptance criteria:**
    - `event_id`: obrigatório e inteiro. `email`: obrigatório, string e e-mail válido. `quantity`: obrigatório, inteiro e entre 1 e 4.
    - Uma falha responde **422** com `{"message":"Os dados informados são inválidos.","errors":{...}}`, usando os textos fixos da seção Conventions: uma mensagem por campo e só os campos inválidos. Se o formato padrão do framework divergir, customizar as mensagens e/ou a resposta de erro de validação (`validation.md`, `errors.md`) para bater exatamente.
    - Um corpo vazio ou JSON malformado responde 4xx (422 com os campos obrigatórios, se o framework permitir), **nunca 5xx**.
    - A validação acontece **antes** de abrir a transação: nenhuma query de lock, nenhuma alteração de estoque ou pedido.
  - **Feature tests:**
    - `checkout_rejects_invalid_email` → `email: "ana@"` → 422, `errors.email == ["Informe um e-mail válido."]` e estoque intacto.
    - `checkout_rejects_missing_email` → sem email → 422 com `errors.email`.
    - `checkout_rejects_quantity_zero` → `quantity: 0` → 422, `errors.quantity == ["A quantidade deve ser entre 1 e 4."]`.
    - `checkout_rejects_quantity_five` → `quantity: 5` → 422.
    - `checkout_rejects_non_integer_quantity` → `quantity: "2"` ou `2.5` → 422 (definir e documentar se strings numéricas são aceitas; o padrão do contrato é inteiro JSON).
    - `checkout_rejects_missing_event_id` → 422 com `errors.event_id`.
    - `checkout_validation_message_is_fixed` → `message == "Os dados informados são inválidos."`, e só os campos inválidos aparecem em `errors`.
    - `checkout_validation_does_not_touch_stock` → depois de um 422, `remaining_tickets` e a contagem de `orders` não mudam.
  - **Traces:** US-2.4, workflow 2

### Phase 5.2: Fluxo transacional

- [ ] **Task:** implementar o fluxo de compra **exatamente** nesta ordem, com `db::transaction` (**não** usar `transaction_with_attempts`: retry mudaria o comportamento em relação às outras stacks): (1) abrir a transação → (2) `Event::query()...lock_for_update()` na linha do evento (`<docs>/queries.md`) → (3) se `remaining_tickets < quantity`, rollback e `sold_out` → (4) `tokio::time::sleep(PAYMENT_LATENCY_MS)`, só se > 0 → (5) `UPDATE events SET remaining_tickets = remaining_tickets - quantity` → (6) `INSERT` em `orders` com `total_cents = quantity × price_cents` → (7) commit. A lógica pode ficar em uma ação de domínio (`src/actions/checkout.rs`) ou no model `Event`, mantendo o handler enxuto.
  - **Acceptance criteria:**
    - Sucesso → **201** com exatamente `{"id","event_id","email","quantity","total_cents","created_at"}`, e `created_at` no formato `"YYYY-MM-DDTHH:MM:SSZ"` (UTC).
    - `remaining_tickets` diminui exatamente `quantity` e um pedido é gravado.
    - Evento inexistente (`event_id` válido, mas sem linha) → **404**, sem pedido.
    - Sem venda parcial: com 1 restante e `quantity = 2` → 409 `sold_out`, estoque continua 1.
    - A espera de pagamento acontece **dentro** da transação, com o lock mantido.
    - O e-mail é gravado como recebido (sem normalização); a unicidade segue a collation case-insensitive do MySQL (Phase 2.1).
  - **Feature tests:**
    - `checkout_succeeds_and_returns_order` → `{"event_id":1,"email":"ana@exemplo.com","quantity":2}` → 201, `total_cents == 30000`, `event_id == 1`, `quantity == 2` e `created_at` casa com `^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$`.
    - `checkout_decrements_stock` → depois do 201, `GET /api/events/1` mostra `remaining_tickets == 98` e há 1 linha em `orders`.
    - `checkout_sold_out_returns_409` → com `remaining_tickets = 0` → 409 `{"message":"Ingressos esgotados.","error":"sold_out"}`, nenhum pedido.
    - `checkout_insufficient_stock_is_not_partial` → `remaining = 1`, `quantity = 2` → 409 `sold_out` e `remaining` continua 1.
    - `checkout_exact_last_tickets_succeeds` → `remaining = 4`, `quantity = 4` → 201 e `remaining == 0`.
    - `checkout_unknown_event_returns_404` → `event_id: 999` → 404.
    - `checkout_waits_payment_latency` → com `PAYMENT_LATENCY_MS=50` (override no teste), a requisição leva ≥ 50ms; com 0, não espera (medir com folga).
  - **Traces:** US-2.1, US-2.2, workflow 2

- [ ] **Task:** tratar a compra repetida: a violação do índice único `(event_id, email)` no `INSERT` (`db::is_unique_violation`) vira **409** `{"message":"Este e-mail já comprou para este evento.","error":"already_purchased"}`, com rollback (o decremento do passo 5 é desfeito).
  - **Acceptance criteria:**
    - Uma segunda compra do mesmo e-mail → 409 `already_purchased`; o estoque fica igual ao de depois da primeira compra e existe só 1 pedido.
    - Sem pré-checagem obrigatória: a garantia é o índice do banco (uma pré-checagem é opcional, mas o 409 do índice é obrigatório).
  - **Feature tests:**
    - `checkout_same_email_twice_returns_409` → 1ª 201, 2ª 409 `already_purchased`.
    - `checkout_duplicate_rolls_back_stock` → depois do 409, `remaining_tickets` = `100 − q1` e `orders_count == 1`.
    - `checkout_duplicate_email_is_case_insensitive` → `Ana@Exemplo.com` depois de `ana@exemplo.com` → 409.
  - **Traces:** US-2.3, tabela orders

### Phase 5.3: Concorrência sem 5xx

- [ ] **Task:** mapear as falhas de concorrência para **409** `{"message":"Muita concorrência, tente novamente.","error":"conflict"}`: deadlock (MySQL 1213), lock wait timeout (1205), `NOWAIT` (3572, se usado) e timeout ao obter conexão do pool. `db::is_check_violation` (estoque negativo barrado pelo CHECK) vira 409 `sold_out`. Como o framework não expõe um helper público para 1213/1205, inspecionar o erro (fonte de `transaction_with_attempts` no crate, para reaproveitar a mesma detecção, ou o código/mensagem do driver MySQL). Usar um tipo de erro de domínio (`CheckoutError`, com `thiserror`) que implemente a resposta HTTP.
  - **Acceptance criteria:**
    - Nenhum desses erros sai como 5xx do `POST /api/checkout`; todos fazem rollback.
    - Erros **não** relacionados a concorrência (tabela inexistente, SQL inválido) continuam 5xx, sem mascaramento genérico.
    - O pool de conexões e o tempo de espera de lock são configuráveis por `.env` se o framework expuser essas chaves (`database.md`/`configuration.md`); nada fica fixo no código.
  - **Feature tests:**
    - `checkout_error_classification_maps_lock_errors_to_conflict` → a função de classificação mapeia erros com código MySQL 1213 e 1205 (e timeout de pool) para `Conflict`, unique para `AlreadyPurchased`, check para `SoldOut` e um erro genérico para pass-through.
    - `concurrent_checkouts_never_oversell` → com `remaining = 5`, disparar ~20 `POST /api/checkout` concorrentes (`futures::join_all`, e-mails distintos, `quantity = 1`): todas as respostas são 201/409, exatamente 5 são 201, `remaining == 0` e `orders_count == 5`. Se o harness (cada teste roda numa transação nunca commitada) impedir concorrência real, manter o teste validando o invariante, registrar a limitação no próprio teste e deixar a prova de lock para a Phase 8.
  - **Traces:** US-2.5, US-2.2

---

## Phase 6: Reset do benchmark

**Goal:** implementar `POST /api/admin/reset` para preparar cada rodada. · **Depends on:** Phases 2 e 4 · **Covers:** US-4.1; workflow 5

### Phase 6.1: Endpoint de reset

- [ ] **Task:** criar o handler de sub-recurso `src/http/handlers/resets.rs::store` (ou `admin/resets.rs`), registrar `route.post("/admin/reset", resets::store)` sem autenticação e validar o corpo opcional `{"total_tickets": N}` (inteiro ≥ 0).
  - **Acceptance criteria:**
    - Em **uma** transação: `DELETE FROM orders` (não `TRUNCATE`, que faz commit implícito no MySQL) e `UPDATE events SET total_tickets = N, remaining_tickets = N WHERE id = 1`.
    - Sem corpo, com `{}` ou com `total_tickets` ausente → `N = Event::DEFAULT_TOTAL_TICKETS` (100).
    - Resposta **200** com exatamente `{"event_id":1,"total_tickets":N,"remaining_tickets":N}`.
    - `total_tickets` negativo, decimal ou string → **422** `{"message":"Os dados informados são inválidos.","errors":{"total_tickets":["O total de ingressos deve ser um número inteiro maior ou igual a zero."]}}`, sem alterar nada.
    - `name` e `price_cents` não mudam.
  - **Feature tests:**
    - `reset_without_body_restores_seed_default` → com pedidos existentes e `remaining = 3`, o reset → 200 `{"event_id":1,"total_tickets":100,"remaining_tickets":100}` e `orders_count == 0`.
    - `reset_with_total_tickets_sets_both_fields` → `{"total_tickets":500}` → 200, stats `total = remaining = 500`, `sold = 0`.
    - `reset_accepts_zero` → `{"total_tickets":0}` → 200; um checkout seguinte → 409 `sold_out`.
    - `reset_rejects_negative_total` → `-1` → 422 com a mensagem fixa e o estado intacto.
    - `reset_rejects_non_integer_total` → `"abc"` e `10.5` → 422.
    - `reset_allows_same_email_to_buy_again` → compra (201) → reset → mesma compra → 201.
    - `reset_requires_no_authentication` → chamada sem sessão nem token → 200.
  - **Traces:** US-4.1, workflow 5

---

## Phase 7: Tela de checkout

**Goal:** montar a página Inertia em `GET /` com o contador ao vivo e o formulário de compra, fiel à base de design. · **Depends on:** Phases 3, 4, 5 e 6 · **Covers:** US-3.1, US-3.2; workflow 3

### Phase 7.1: Página e dados

- [ ] **Task:** criar o handler web `src/http/handlers/checkout_page.rs::show` (substitui o `welcome::show`) e registrar `route.get("/", checkout_page::show)` em `src/routes/web.rs`, renderizando `inertia::render("Checkout", props!{ event => {id, name, price_cents} })` com os dados do evento 1.
  - **Acceptance criteria:**
    - `GET /` → 200 e renderiza o componente Inertia `Checkout` com as props `event.id`, `event.name` e `event.price_cents`.
    - O fallback 404 da rota web continua ativo.
  - **Feature tests:**
    - `checkout_page_renders_with_event_props` → `GET /` → 200, componente `Checkout` e as props com o nome e preço do seed (usar as asserções Inertia de `testing.md`/`inertia.md`).
  - **Traces:** US-3.1, workflow 3

- [ ] **Task:** criar `resources/js/pages/Checkout.tsx` compondo `CheckoutLayout`: na coluna esquerda, o eyebrow "Venda relâmpago" (ponto pulsando na cor de destaque, uppercase, `letter-spacing .08em`), o `h1` com `event.name` e o `StockCounter` (a linha de data/local fica **removida**); no `aside`, "Garanta seu ingresso", "Preço unitário" + `formatBRL(price_cents)`, o formulário, "Total" com `{qty} × R$ 150,00` e o rodapé "Pagamento simulado · um pedido por e-mail".
  - **Acceptance criteria:**
    - Em 1280×800, a tela é visualmente fiel ao board "Checkout" (espaçamentos, raios, tamanhos e cores dos tokens), salvo a linha de data/local removida.
    - O preço aparece como `R$ 150,00`.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Checkout"
  - **Traces:** US-3.1, US-3.2

- [ ] **Task:** implementar o polling do contador: buscar `GET /api/events/1/stats` ao montar e depois a cada **1s** (`setTimeout` encadeado após cada resposta, sem requisições sobrepostas, com cleanup no unmount), alimentando `StockCounter` com `remaining_tickets`, `total_tickets` e `sold_tickets`. *Decisão do dev:* polling em `/stats` em vez de `/api/events/1`, porque o design exige total e vendidos e o contrato do `/api/events/1` não muda.
  - **Acceptance criteria:**
    - Depois de uma compra feita por outro cliente (por exemplo via curl), o contador atualiza em ≤ ~1s sem recarregar a página.
    - Depois de um `POST /api/admin/reset`, total e restantes refletem os novos valores no próximo ciclo.
    - Uma falha de rede no polling não quebra a tela (mantém o último valor e tenta de novo no próximo ciclo).
    - `remaining_tickets == 0` → `BuyButton` no estado **Esgotado** (desabilitado).
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Checkout" → card "Ingressos restantes" (indicador "ao vivo · atualiza a cada 1s")
  - **Traces:** US-3.1, US-4.2

### Phase 7.2: Formulário e retorno

- [ ] **Task:** implementar o submit: `fetch('/api/checkout', { method: 'POST', JSON {event_id, email, quantity} })` com `novalidate` (sem bloquear no cliente, para que o 422 venha do servidor), o botão no estado **Enviando** durante a requisição e então o tratamento da resposta.
  - **Acceptance criteria:**
    - **201** → `FeedbackMessage` de sucesso "Pedido #{id} · {quantity} ingresso(s) para {email}", e o contador é atualizado no próximo poll (ou imediatamente via refetch).
    - **409** `sold_out` → variante esgotado; `already_purchased` → variante já comprou; `conflict` → variante conflito com o `message` da API.
    - **422** → `errors.email[0]` sob o campo de e-mail com o badge `422` e `aria-invalid`; `errors.quantity[0]` sob o seletor. Editar o e-mail limpa o estado de erro.
    - Uma nova tentativa limpa a mensagem anterior. Erro de rede ou 5xx inesperado mostra uma mensagem genérica sem quebrar a tela.
    - Não há duplo submit enquanto o estado for Enviando.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → board "Checkout" (estados `enviando`, `sucesso`, `esgotado`, `ja-comprou`, `validacao`) e board "Componentes e estados" → Mensagens de retorno
  - **Traces:** US-3.2, US-2.1, US-2.2, US-2.3, US-2.4

- [ ] **Task:** fazer a verificação manual da tela no navegador (`npm run dev`).
  - **Acceptance criteria:**
    - Percorrer os 6 estados do design (disponível, enviando, sucesso, esgotado, já comprou, validação) com chamadas reais à API e conferir contra os boards.
    - `npm run types:check` e `npm run check` passam; o console do navegador fica sem erros.
  - **Design ref:** `.spec/init/design/Flash Sale de Ingressos · Base de Design.html` → boards "Checkout" e "Componentes e estados"
  - **Traces:** US-3.1, US-3.2

---

## Phase 8: Verificação final e critério de pronto

**Goal:** provar o MVP: suíte verde, lint limpo e o critério do k6 (externo) atendido. · **Depends on:** Phases 1–7 · **Covers:** US-2.5, US-4.3, todos os workflows

### Phase 8.1: Qualidade

- [ ] **Task:** rodar a suíte completa e o lint.
  - **Acceptance criteria:**
    - `cargo test` passa, cobrindo no mínimo compra bem-sucedida, esgotamento, e-mail repetido, validação e reset (exigência da descrição).
    - `cargo clippy --all-targets` sem warnings, `cargo fmt --check` limpo, e `npm run types:check`, `npm run check` e `npm run build` passam.
  - **Traces:** US-4.3, US-2.1, US-2.2, US-2.3, US-2.4, US-4.1

- [ ] **Task:** fazer o smoke do contrato via curl contra o app em `npm run dev` (dev mode padrão, sem Docker), conferindo os payloads byte a byte com os exemplos do `project-description.md`.
  - **Acceptance criteria:**
    - As 5 rotas respondem com os status e os JSON do contrato (incluindo 404 de evento inexistente, 409 com os três códigos e 422 com os textos fixos).
    - A porta vem do `SERVER_PORT` do `.env`.
  - **Traces:** US-1.1, US-4.2, US-4.1, US-2.4

### Phase 8.2: Critério de pronto (k6 externo)

- [ ] **Task:** validar o critério de pronto com o script k6 **mantido fora deste repo**: `POST /api/admin/reset {"total_tickets":100}` → 5.000 `POST /api/checkout` simultâneos (e-mails distintos, `PAYMENT_LATENCY_MS` padrão 50) → `GET /api/events/1/stats`.
  - **Acceptance criteria:**
    - Stats: `sold_tickets == 100`, `remaining_tickets == 0`, `total_tickets == 100` e `orders_count` coerente com a soma das quantidades.
    - **Zero respostas 5xx** no relatório do k6; todas as respostas do checkout são 201, 409 ou 422.
    - Nenhum estoque negativo (garantido também pelo `CHECK`/unsigned).
    - Repetir com `PAYMENT_LATENCY_MS=0`, obtendo o mesmo resultado.
    - Se aparecer 5xx, o log do servidor identifica a causa (pool, deadlock, timeout), e ela é mapeada na Phase 5.3 antes de declarar pronto.
  - **Traces:** US-2.5, US-2.2, US-2.3, US-4.1, US-4.2

## Open Questions

- **US-3.1 desatualizada:** o critério dela diz que o contador consulta `GET /api/events/1`, mas o dev decidiu fazer polling em `GET /api/events/1/stats` (o design exige total e vendidos). Recomenda-se rodar `/bc-harness:init:user-stories` para alinhar o texto (isso marcará este plano como stale e pedirá refresh do stamp). Vale também para as stacks PHP e Go.
- **Data/local removidos da tela:** a decisão precisa ser replicada nas implementações PHP e Go para manter a paridade visual.
- **Formato de `created_at`:** o contrato fixa `"YYYY-MM-DDTHH:MM:SSZ"`. O Laravel PHP serializa por padrão `"…T…:…:….000000Z"`; as outras stacks precisam formatar igual.
- **Corpo 404:** o status 404 está fixado, mas o corpo JSON (texto da `message`) não. Definir se precisa ser idêntico entre as stacks.
- **Strings numéricas em `quantity`/`event_id`/`total_tickets`** (por exemplo `"2"`): aceitar ou rejeitar com 422? O contrato fala em inteiros JSON; a decisão deve ser igual nas 3 stacks.
- **Ajuste de MySQL/pool para o benchmark** (`innodb_lock_wait_timeout`, `max_connections`, tamanho do pool): ainda não decidido se haverá ajuste padronizado via `.env` nas 3 stacks.
