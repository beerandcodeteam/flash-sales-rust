# Flash Sale de Ingressos (Rust) — User Stories

<!-- inputs: project-description.md@sha256:bf3f3d600636 -->

## Overview

Flash Sale de Ingressos é um MVP de checkout para vender ingressos de um único evento com estoque limitado. Ele é implementado em Laravel for Rust, com o mesmo contrato externo das versões em PHP e Go, para um benchmark com k6. O valor central é **nunca vender além do estoque** e **nunca responder 5xx** sob milhares de compras simultâneas.

Não há autenticação. Os dois usuários são o visitante, que compra pela tela pública ou direto pela API, e o operador do benchmark, que prepara e confere cada rodada pelas rotas de reset e stats.

**User Types:**
- **Comprador** - visitante anônimo que vê o evento e compra de 1 a 4 ingressos com seu e-mail, pela tela `/` ou por `POST /api/checkout` (no benchmark, o comprador é simulado pelo k6).
- **Operador do benchmark** - pessoa que roda o vídeo e o k6, reseta o estoque antes de cada rodada e confere as estatísticas no fim.

---

## 1. Consulta do evento

### US-1.1: Ver dados públicos do evento
**As a** Comprador
**I want to** consultar nome, preço e ingressos restantes do evento
**So that** eu saiba o que estou comprando e se ainda há estoque

**Acceptance Criteria:**
- [ ] `GET /api/events/1` responde 200 com exatamente `{"id","name","price_cents","remaining_tickets"}`.
- [ ] `price_cents` é um inteiro em centavos (seed: `15000`).
- [ ] `remaining_tickets` reflete o estoque commitado e nunca é negativo.
- [ ] Um id de evento inexistente (por exemplo `GET /api/events/999`) responde 404.

**Expected Result:** qualquer cliente lê o estado público atual do evento com um contrato idêntico ao das outras stacks.

---

## 2. Compra (checkout)

### US-2.1: Comprar ingressos com sucesso
**As a** Comprador
**I want to** enviar meu e-mail e uma quantidade de 1 a 4
**So that** eu garanta meus ingressos antes de esgotar

**Acceptance Criteria:**
- [ ] `POST /api/checkout` com `{"event_id":1,"email":"a@b.com","quantity":2}` e estoque suficiente responde 201.
- [ ] O corpo é `{"id","event_id","email","quantity","total_cents","created_at"}`, com `total_cents = quantity × price_cents` (2 × 15000 = 30000) e `created_at` em ISO 8601 UTC.
- [ ] `remaining_tickets` do evento diminui exatamente `quantity`.
- [ ] Um pedido é persistido com os mesmos dados.
- [ ] O fluxo é: transação → `SELECT … FOR UPDATE` no evento → checar estoque → esperar `PAYMENT_LATENCY_MS` → decrementar → inserir pedido → commit.
- [ ] `PAYMENT_LATENCY_MS` vem do `.env`, com padrão 50; com `0`, não há espera.

**Expected Result:** pedido criado, estoque decrementado de forma atômica e 201 devolvido.

---

### US-2.2: Recusar compra sem estoque suficiente
**As a** Comprador
**I want to** receber uma resposta clara quando não houver ingressos suficientes
**So that** eu saiba que esgotou e o sistema não venda além do estoque

**Acceptance Criteria:**
- [ ] Se `remaining_tickets < quantity`, a transação sofre rollback e a resposta é 409 `{"message":"Ingressos esgotados.","error":"sold_out"}`.
- [ ] Com `remaining_tickets = 1` e `quantity = 2`, a resposta é 409 (não há venda parcial) e o estoque continua 1.
- [ ] Nenhum pedido é gravado e o estoque não muda.
- [ ] Com estoque 0, qualquer compra válida responde 409 `sold_out`.

**Expected Result:** não há venda acima do estoque; o comprador recebe 409 `sold_out`.

---

### US-2.3: Impedir segunda compra do mesmo e-mail
**As a** Comprador
**I want to** ser impedido de comprar duas vezes com o mesmo e-mail
**So that** os ingressos sejam distribuídos de forma justa (no máximo uma compra por e-mail por evento)

**Acceptance Criteria:**
- [ ] Uma segunda compra com um e-mail que já tem pedido no evento responde 409 `{"message":"Este e-mail já comprou para este evento.","error":"already_purchased"}`.
- [ ] O banco tem um índice único `(event_id, email)`; a violação dele (1062) vira 409 `already_purchased`, nunca 5xx.
- [ ] A transação sofre rollback: o estoque não é decrementado e não surge um segundo pedido.
- [ ] Duas requisições simultâneas com o mesmo e-mail resultam em exatamente 1 pedido.

**Expected Result:** cada e-mail tem no máximo um pedido por evento, garantido pela aplicação e pelo banco.

---

### US-2.4: Validar entrada do checkout
**As a** Comprador
**I want to** ver erros de validação quando envio dados inválidos
**So that** eu corrija o e-mail ou a quantidade

**Acceptance Criteria:**
- [ ] Um e-mail ausente ou inválido responde 422 com `errors.email`.
- [ ] `quantity` ausente, não inteiro, `0` ou `5` responde 422 com `errors.quantity`.
- [ ] `event_id` ausente ou não inteiro responde 422 com `errors.event_id`.
- [ ] O corpo segue o formato `{"message":"...","errors":{"<campo>":["..."]}}`.
- [ ] A validação acontece antes da transação: não há lock, estoque nem pedido alterados.
- [ ] Um `event_id` válido, mas inexistente, responde 404.

**Expected Result:** uma entrada inválida nunca chega ao banco e devolve 422 no formato Laravel.

---

### US-2.5: Converter concorrência em 409, nunca 5xx
**As a** Operador do benchmark
**I want to** que deadlocks, lock wait timeouts e disputas de lock virem 409
**So that** o stress test mostre zero respostas 5xx

**Acceptance Criteria:**
- [ ] Deadlock (MySQL 1213) e lock wait timeout (1205) respondem 409 `{"message":"Muita concorrência, tente novamente.","error":"conflict"}`, com rollback.
- [ ] Depois de um reset com 100 ingressos e 5.000 compras simultâneas (e-mails distintos) pelo k6, `sold_tickets = 100`, `remaining_tickets = 0`, o estoque nunca fica negativo e há 0 respostas 5xx.
- [ ] Todas as respostas do checkout no teste de carga são 201, 409 ou 422.

**Expected Result:** o invariante de estoque se mantém sob carga extrema e as falhas de concorrência aparecem como 409.

---

## 3. Tela de checkout

### US-3.1: Ver evento e contador ao vivo
**As a** Comprador
**I want to** abrir `/` e ver nome, preço e restantes atualizando sozinhos
**So that** eu acompanhe o estoque acabando em tempo real

**Acceptance Criteria:**
- [ ] `GET /` responde 200 e renderiza a página Inertia React de checkout.
- [ ] A página mostra o nome do evento, o preço formatado em BRL (`R$ 150,00`) e os ingressos restantes.
- [ ] O contador consulta `GET /api/events/1` a cada 1 s e atualiza sem recarregar a página.
- [ ] Não há login, carrinho nem etapas extras.

**Expected Result:** uma tela pública e simples, com contador ao vivo.

---

### US-3.2: Comprar pela tela e ver o resultado
**As a** Comprador
**I want to** preencher e-mail, escolher de 1 a 4 e clicar em Comprar
**So that** eu finalize a compra e saiba o desfecho na hora

**Acceptance Criteria:**
- [ ] O formulário tem um campo de e-mail, um seletor de quantidade com as opções 1, 2, 3 e 4 e o botão **Comprar**.
- [ ] O envio faz `POST /api/checkout` com `event_id = 1`.
- [ ] Um 201 mostra a mensagem de sucesso.
- [ ] Um 409 `sold_out` mostra a mensagem de esgotado; `already_purchased` e `conflict` mostram o `message` da resposta.
- [ ] Um 422 mostra os erros de validação por campo.

**Expected Result:** o comprador conclui ou entende a falha da compra sem sair da tela.

---

## 4. Operação do benchmark

### US-4.1: Resetar a rodada do benchmark
**As a** Operador do benchmark
**I want to** chamar `POST /api/admin/reset`, opcionalmente com `total_tickets`
**So that** cada rodada do k6 comece de um estado limpo e conhecido

**Acceptance Criteria:**
- [ ] Sem corpo, apaga todos os pedidos e define `total_tickets = remaining_tickets = 100` (o padrão do seed).
- [ ] Com `{"total_tickets":500}`, apaga os pedidos e define os dois campos como 500.
- [ ] Responde 200 `{"event_id":1,"total_tickets":N,"remaining_tickets":N}`.
- [ ] Um `total_tickets` não inteiro ou negativo responde 422 no formato padrão.
- [ ] Não exige autenticação.
- [ ] Depois do reset, um e-mail que já tinha comprado consegue comprar de novo.

**Expected Result:** o evento volta ao estoque cheio e sem pedidos, pronto para a próxima rodada.

---

### US-4.2: Conferir estatísticas da rodada
**As a** Operador do benchmark
**I want to** consultar total, vendidos, número de pedidos e restantes
**So that** eu prove no vídeo que não houve overselling

**Acceptance Criteria:**
- [ ] `GET /api/events/1/stats` responde 200 com `{"event_id","total_tickets","sold_tickets","orders_count","remaining_tickets"}`.
- [ ] `sold_tickets` é a soma de `quantity` dos pedidos e `orders_count` é a contagem de pedidos.
- [ ] Vale sempre `sold_tickets + remaining_tickets = total_tickets`.
- [ ] Logo após o reset: `sold_tickets = 0` e `orders_count = 0`.

**Expected Result:** um número auditável que confirma a integridade do estoque.

---

### US-4.3: Seed e configuração por ambiente
**As a** Operador do benchmark
**I want to** criar o evento por seed e configurar tudo pelo `.env`
**So that** as três stacks rodem com os mesmos dados e parâmetros, sem valores fixos no código

**Acceptance Criteria:**
- [ ] O seed do framework cria o evento `id = 1`: `"Beer and Code Conf 2027"`, `price_cents = 15000`, `total_tickets = remaining_tickets = 100`.
- [ ] A conexão MySQL, a porta e URL da aplicação e `PAYMENT_LATENCY_MS` vêm do `.env`, e `.env.example` documenta as chaves.
- [ ] O projeto roda localmente no modo de desenvolvimento padrão (`npm run dev` / `cargo run`), sem Docker.
- [ ] Os feature tests (`cargo test`) cobrem: compra bem-sucedida, esgotamento, e-mail repetido, validação e reset.

**Expected Result:** ambiente reprodutível e configurado só pelo `.env`, com os testes verdes.

---

## Open Questions

- Os textos exatos das mensagens de 422 precisam ser iguais nas três stacks? (Herdado da descrição.)
- Haverá ajuste de `innodb_lock_wait_timeout` ou do pool de conexões via `.env`, igual nas três stacks? (Herdado da descrição.)

## Appendix: User Story Status

| ID | Story | Priority | Status |
|----|-------|----------|--------|
| US-2.1 | Comprar ingressos com sucesso | High | Pending |
| US-2.2 | Recusar compra sem estoque suficiente | High | Pending |
| US-2.3 | Impedir segunda compra do mesmo e-mail | High | Pending |
| US-2.5 | Converter concorrência em 409, nunca 5xx | High | Pending |
| US-2.4 | Validar entrada do checkout | High | Pending |
| US-4.1 | Resetar a rodada do benchmark | High | Pending |
| US-4.2 | Conferir estatísticas da rodada | High | Pending |
| US-1.1 | Ver dados públicos do evento | High | Pending |
| US-4.3 | Seed e configuração por ambiente | High | Pending |
| US-3.1 | Ver evento e contador ao vivo | Medium | Pending |
| US-3.2 | Comprar pela tela e ver o resultado | Medium | Pending |
