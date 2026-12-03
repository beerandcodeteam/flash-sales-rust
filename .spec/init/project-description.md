# Flash Sale de Ingressos (Rust) — Project Description

## Overview

**Flash Sale de Ingressos** é um MVP de checkout para vender ingressos de **um único evento com estoque limitado**. Ele foi feito para um vídeo de benchmark da Beer and Code. O mesmo projeto existe em três stacks: Laravel em PHP (`flash-sales-php`), um framework inspirado no Laravel em Go (`flash-sales-go`) e **esta implementação em Laravel for Rust**. As três passam por um stress test com **k6**.

Cada implementação segue o **jeito idiomático do próprio framework**: estrutura de pastas, ORM, migrations, validação, templates e convenções. Nenhuma tenta imitar as outras. O que precisa ser **idêntico entre as três é o comportamento externo**: rotas, payloads JSON, códigos de status e regras de negócio. Este documento fixa esse contrato.

O fluxo principal é simples. Um visitante abre a tela pública em `/`, vê o nome do evento, o preço e os ingressos restantes (o contador é atualizado a cada 1 s), informa um e-mail, escolhe de 1 a 4 ingressos e clica em **Comprar**. A regra central é que **o sistema nunca vende mais ingressos do que o estoque**, mesmo com milhares de compras simultâneas. **Nenhuma requisição de compra pode virar 5xx** por causa de concorrência.

O **limite do MVP** é este: um evento criado por seed, cinco rotas (quatro de API e a tela), pagamento falso e uma rota de reset sem autenticação para preparar cada rodada do benchmark. Ficam **fora do escopo**: autenticação, painel administrativo, mais de um evento, carrinho, pagamento real, filas, envio de e-mail, containers, configuração de produção e qualquer funcionalidade além da descrita aqui. O projeto está **pronto** quando, depois de um reset com 100 ingressos e 5.000 compras simultâneas vindas do k6, `GET /api/events/1/stats` mostrar `sold_tickets = 100`, `remaining_tickets = 0`, nenhum estoque negativo e nenhuma resposta 5xx.

### Key Concepts

- **Evento (Event):** é o único evento do sistema, com `id = 1` e criado por seed. Tem `name`, `price_cents` (preço em centavos, inteiro), `total_tickets` (estoque configurado na última carga ou reset) e `remaining_tickets` (estoque disponível, sempre `>= 0`). O seed padrão é `"Beer and Code Conf 2027"`, `price_cents = 15000` (R$ 150,00) e `total_tickets = 100`.
- **Pedido (Order):** é uma compra concluída. Tem `event_id`, `email`, `quantity` (de 1 a 4), `total_cents` (`quantity × price_cents`) e `created_at`. Só existe depois do commit.
- **Estoque (remaining_tickets):** é a quantidade ainda vendível. Só é decrementado dentro da transação de checkout, com a linha do evento travada. Nunca pode ficar negativo.
- **Unicidade por e-mail:** cada e-mail compra **no máximo uma vez por evento**. Isso é garantido também no banco por um índice único `(event_id, email)`.
- **Ingressos vendidos (sold_tickets):** é a soma de `quantity` dos pedidos do evento. O invariante é `sold_tickets + remaining_tickets = total_tickets`.
- **Pagamento falso:** é só uma espera de `PAYMENT_LATENCY_MS` milissegundos, com padrão `50`. O valor `0` desativa a espera. A espera acontece **dentro da transação, com o lock mantido**.
- **Conflito (409):** é a resposta para tudo que impede a compra por estado ou concorrência: estoque insuficiente (`sold_out`), e-mail repetido (`already_purchased`) e disputa de lock, deadlock ou lock wait timeout (`conflict`).
- **Reset:** é a operação de benchmark que apaga todos os pedidos e restaura o estoque do evento para `total_tickets` (o valor informado ou, se não houver, o padrão do seed, 100).
- **Paridade entre stacks:** rotas, nomes de campos, formatos, status e mensagens são iguais nas três implementações. A estrutura interna é livre e idiomática.

## Tech Stack

| Layer | Technology |
|---|---|
| Linguagem | Rust 1.100.1 (edition 2024, `rust-version = "1.99"`) |
| Backend | Laravel for Rust (`laravel-rust` 0.1.4, features `database-mysql`, `redis`, `sqs`) sobre tokio; alocador `mimalloc` |
| ORM / Migrations / Seed | ORM e migrations do Laravel for Rust (`database/migrations/*.rs`, `database/schema`), com seeder do framework para o evento |
| Validação | Corpo tipado `Valid<T>` do framework; erros 422 no formato Laravel (`message` + `errors`) |
| Banco | MySQL com InnoDB, via `DATABASE_URL=mysql://…/flashsalesrust` no `.env` |
| Frontend | Inertia v3 (`@inertiajs/react` ^3.8) + React 19 + TypeScript 5.9 + Tailwind CSS 4; build com Vite Plus (`vp`) |
| Testes | `cargo test` com feature tests `#[laravel::test]` (`app.get`, `app.post`) contra MySQL |
| Lint / formatação | `cargo clippy --all-targets`, `cargo fmt`, `npm run types:check`, `npm run check` |
| Dev env | Local, sem Docker: `npm run dev` (servidor via `cargo run` com nodemon, mais `vp dev`). Node detectado: v20.19.6 (o `engines` pede ^22.18) |
| Configuração | Tudo vem do `.env` (`DATABASE_URL`, `APP_URL`/porta, `PAYMENT_LATENCY_MS`), sem valores fixos no código |
| Benchmark | k6 (externo ao projeto) |

## Core Workflows

### 1. Consultar evento (contador da tela)

`GET /api/events/1` devolve os dados públicos do evento. A tela chama essa rota a cada 1 s para atualizar o contador de restantes.

```http
GET /api/events/1
200 OK
{"id":1,"name":"Beer and Code Conf 2027","price_cents":15000,"remaining_tickets":100}
```

Um evento inexistente devolve `404`.

### 2. Checkout (compra)

`POST /api/checkout` recebe JSON com `event_id`, `email` e `quantity`.

1. **Validação** (antes de qualquer acesso transacional): `event_id` é obrigatório e inteiro; `email` é obrigatório e precisa ser um e-mail válido; `quantity` é obrigatório, inteiro e entre 1 e 4. Se falhar, a resposta é **422**:
   ```json
   {"message":"...","errors":{"email":["..."],"quantity":["..."]}}
   ```
2. Abre a transação.
3. Trava a linha do evento com `SELECT … FOR UPDATE` (ou o equivalente do ORM). Se o evento não existir, a resposta é `404`.
4. Verifica se `remaining_tickets >= quantity`. Se não houver estoque suficiente, faz **rollback** e responde **409** com `sold_out`.
5. Simula o pagamento com uma espera de `PAYMENT_LATENCY_MS` (padrão 50; com 0 não espera).
6. Decrementa `remaining_tickets` em `quantity`.
7. Insere o pedido. Se o índice único `(event_id, email)` for violado, faz rollback e responde **409** com `already_purchased`.
8. Faz commit e responde **201**:
   ```json
   {"id":42,"event_id":1,"email":"a@b.com","quantity":2,"total_cents":30000,"created_at":"2026-12-02T12:00:00Z"}
   ```

Respostas de conflito (todas com rollback e nunca 5xx):

```json
409 {"message":"Ingressos esgotados.","error":"sold_out"}
409 {"message":"Este e-mail já comprou para este evento.","error":"already_purchased"}
409 {"message":"Muita concorrência, tente novamente.","error":"conflict"}
```

`conflict` cobre deadlock (MySQL 1213), lock wait timeout (1205) e qualquer outra disputa de lock vinda do banco. Sob concorrência, o sistema nunca vende além do estoque e `remaining_tickets` nunca fica negativo.

### 3. Tela de checkout

`GET /` renderiza a página Inertia React de checkout. A página mostra o nome do evento, o preço formatado (R$ 150,00) e os ingressos restantes, com polling de 1 s em `GET /api/events/1`. O formulário tem um campo de e-mail, um seletor de quantidade de 1 a 4 e o botão **Comprar**, e envia para `POST /api/checkout`. Depois da tentativa, a página mostra uma mensagem de:

- **sucesso** (201);
- **esgotado** ou **e-mail já usado** (409, conforme o `error`);
- **erro de validação** (422, com as mensagens por campo).

Não há login, carrinho nem etapas extras.

### 4. Estatísticas

`GET /api/events/1/stats` serve para verificar o resultado do benchmark.

```http
GET /api/events/1/stats
200 OK
{"event_id":1,"total_tickets":100,"sold_tickets":100,"orders_count":37,"remaining_tickets":0}
```

`sold_tickets` é a soma de `quantity` dos pedidos, e `orders_count` é a quantidade de pedidos.

### 5. Reset do benchmark

`POST /api/admin/reset` não tem autenticação e serve só para preparar cada rodada. O corpo é opcional: `{"total_tickets":100}`.

1. Valida `total_tickets`, se vier: precisa ser inteiro `>= 0`. Se falhar, responde 422 no mesmo formato do checkout.
2. Em uma transação, apaga todos os pedidos e define `total_tickets` e `remaining_tickets` com o valor informado (ou com o padrão do seed, 100).
3. Responde **200**:
   ```json
   {"event_id":1,"total_tickets":100,"remaining_tickets":100}
   ```

### 6. Seed e configuração

- O seed cria o evento `id = 1` (`"Beer and Code Conf 2027"`, `15000` centavos, 100 ingressos) pelo mecanismo de seed do framework.
- Toda a configuração vem do `.env`: conexão MySQL, porta e URL da aplicação, `PAYMENT_LATENCY_MS`.
- Os feature tests cobrem: compra bem-sucedida (201 e estoque decrementado), esgotamento (409 `sold_out`), e-mail repetido (409 `already_purchased`), validação (422 para e-mail inválido e para `quantity` 0 e 5) e reset (pedidos apagados e estoque restaurado, com e sem `total_tickets`).

## Open Questions

- `PAYMENT_LATENCY_MS` e uma porta explícita da aplicação **ainda não estão no `.env`** (só existe `APP_URL=http://localhost:8000`). Precisam ser adicionados ao `.env` e ao `.env.example`, e o nome da variável de porta tem que seguir a convenção do Laravel for Rust.
- Os textos exatos das mensagens de 422 (`message` e `errors.*`) precisam ser iguais nas três stacks? Hoje só os campos com erro e o status estão fixados.
- O `innodb_lock_wait_timeout` padrão (50 s) e o tamanho do pool de conexões vão afetar a latência sob 5.000 requisições concorrentes. Vale definir se haverá ajuste (via `.env`) igual nas três stacks.
