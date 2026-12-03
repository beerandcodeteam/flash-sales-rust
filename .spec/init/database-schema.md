# Flash Sale de Ingressos (Rust) — Database Schema

<!-- inputs: project-description.md@sha256:bf3f3d600636 user-stories.md@sha256:3401bde762e5 -->

## Overview

O modelo tem duas tabelas de domínio. **events** guarda o único evento (`id = 1`, criado por seed) e o estoque dele. **orders** guarda as compras concluídas. Um **event** tem muitos **orders**, e cada **order** pertence a um **event**. A linha de `events` é o **ponto de serialização** do checkout: ela é travada com `SELECT … FOR UPDATE` antes de checar e decrementar `remaining_tickets`. A regra "um e-mail por evento" é garantida no banco por um **índice único composto `(event_id, email)`**.

As convenções seguem o schema builder do Laravel for Rust (estilo Eloquent), como nas migrations do starter: tabelas no plural em snake_case, `table.id()` (`bigint` auto-increment), FKs `<singular>_id` e `table.timestamps()` (`created_at`/`updated_at`). Os valores monetários são **inteiros em centavos**. **Não há lookup tables**, porque o domínio não persiste nenhum campo categórico: os códigos `sold_out`, `already_purchased` e `conflict` existem só nas respostas HTTP. Não há soft deletes, já que o reset apaga os pedidos fisicamente. O banco é MySQL com InnoDB.

## Schema (DBML)

```dbml
// Sem lookup tables: o domínio não persiste nenhum campo categórico.

Table events {
  id bigint [pk, increment]
  name varchar(255) [not null]
  price_cents int [not null, note: 'unsigned; R$ 150,00 = 15000']
  total_tickets int [not null, note: 'unsigned; estoque configurado no seed/último reset']
  remaining_tickets int [not null, note: 'unsigned + CHECK (remaining_tickets >= 0); travado com FOR UPDATE no checkout']
  created_at timestamp
  updated_at timestamp
}

Table orders {
  id bigint [pk, increment]
  event_id bigint [ref: > events.id, not null]
  email varchar(255) [not null]
  quantity tinyint [not null, note: 'unsigned; 1..4, validado na aplicação + CHECK (quantity BETWEEN 1 AND 4)']
  total_cents int [not null, note: 'unsigned; quantity × price_cents no momento da compra']
  created_at timestamp
  updated_at timestamp

  indexes {
    (event_id, email) [unique, name: 'orders_event_id_email_unique']
  }
}
```

## Relationships

- Um **event** tem muitos **orders** (`orders.event_id → events.id`).
- Um **order** pertence a um **event**. A FK fica com `ON DELETE CASCADE` por higiene, mas o evento nunca é apagado no MVP.

## Lookup Table Seeds

Não há lookup tables. O único seed de dados é a linha do evento:

- **events** → `{ id: 1, name: "Beer and Code Conf 2027", price_cents: 15000, total_tickets: 100, remaining_tickets: 100 }`. Esses valores também são o padrão do `POST /api/admin/reset` sem corpo.

## Notes & Conventions

- **Índice único `orders_event_id_email_unique` (event_id, email):** garante a US-2.3 no banco. A violação (MySQL 1062) vira 409 `already_purchased`. O índice também serve à FK `event_id`, então não é preciso um índice separado.
- **Estoque não negativo:** `remaining_tickets` é unsigned e tem `CHECK (remaining_tickets >= 0)` (MySQL ≥ 8.0.16). É uma defesa em profundidade para a regra de nunca vender além do estoque (US-2.2, US-2.5). A garantia primária é o `FOR UPDATE` seguido da checagem na aplicação. Se o schema builder não expuser `unsigned`/`CHECK`, usar SQL bruto na migration.
- **Atualização do estoque:** o decremento acontece com a linha travada (`UPDATE events SET remaining_tickets = remaining_tickets - ? WHERE id = ?`), dentro da mesma transação do insert em `orders`.
- **`total_cents` desnormalizado** em `orders`: congela o preço da compra e permite montar o payload 201 (US-2.1) sem join.
- **Stats (US-4.2):** `sold_tickets = SUM(orders.quantity)` e `orders_count = COUNT(*)` sobre `orders` filtrado por `event_id`. Não há coluna `sold_tickets`; o invariante `sold + remaining = total` é verificável.
- **Reset (US-4.1):** em uma transação, `DELETE FROM orders` (não TRUNCATE, que faz commit implícito no MySQL) e `UPDATE events SET total_tickets = N, remaining_tickets = N`.
- **Sem soft deletes:** os pedidos são apagados fisicamente no reset, para que um e-mail possa comprar de novo.
- **Tabelas do starter** (`users`, `sessions`, `cache`, `jobs`): vêm do scaffold do framework, ficam fora do domínio e não são tocadas. `sessions` e `cache` continuam em uso pelo driver `database` do `.env`.
- **Conceitos não persistidos:**
  - *Pagamento falso*: é só uma espera em runtime, configurada por `PAYMENT_LATENCY_MS` no `.env`.
  - *Conflito (409)*: é um código de resposta HTTP, sem estado persistido.
  - *Reset*: é uma operação, não uma entidade.
  - *Paridade entre stacks*: é um requisito de contrato, não um dado.
  - *Ingressos vendidos*: são derivados de `orders`.

## Open Questions

- O schema builder do `laravel-rust` 0.1.4 suporta `unsigned` e `CHECK` de forma nativa, ou é preciso usar SQL bruto na migration? Isso deve ser verificado na doc do framework na fase de implementação.
