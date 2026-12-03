# MVP acceptance run — external k6 script

The k6 script lives outside this repo. The one used here is the shared contract script
versioned in the sibling Go implementation: `flash-sales-go/tests/load/checkout.js`
(commit `4eb0a37`, sha256 `c9bff02c4722eae11e16bdc6a4c403bfb93eed48eb0123ce2b2e76f5c9eba357`).
It resets to 100 tickets in `setup()`, fires 5,000 `POST /api/checkout` with distinct e-mails
(`load-<n>@example.com`, quantity 1–4), and asserts the stats in `teardown()`.

It runs with `VUS=5000`, so all 5,000 checkouts are in flight at once (`vus_max = 5000`), not the
script's default of 1,000 VUs.

Local run in dev mode (`npm run dev`, no Docker for the app), MySQL 8.4, k6 v2.4.0.
Port 8011 was used through `SERVER_PORT` because another process held 8000.

```bash
SERVER_PORT=8011 npm run dev                     # PAYMENT_LATENCY_MS=50 from .env
BASE_URL=http://127.0.0.1:8011 VUS=5000 k6 run ../flash-sales-go/tests/load/checkout.js
# stop the server, restart with PAYMENT_LATENCY_MS=0, run k6 again
```

## Results (2026-12-02)

| `PAYMENT_LATENCY_MS` | k6 exit | VUs | Iterations | 201 | 409 | 5xx | Thresholds | Stats after run | `SUM(quantity)` / orders | Negative stock |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 50 | 0 | 5000 | 5000/5000, 0 interrupted | 41 | 4959 | 0 | all green | sold 100, remaining 0, total 100, orders 41 | 100 / 41 | 0 rows |
| 0  | 0 | 5000 | 5000/5000, 0 interrupted | 41 | 4959 | 0 | all green | sold 100, remaining 0, total 100, orders 41 | 100 / 41 | 0 rows |

Thresholds checked: `server_errors count==0`, `unexpected_statuses count==0`,
`http_req_failed{name:checkout} rate==0`, `checks{name:checkout} rate==1`; the `teardown()` stats
assertions passed. The 201/409 counts come from the server request log; it has no 5xx and no
deadlock, pool or timeout errors.

Latency (`http_req_duration`): p95 6.52s at 50 ms, 2.91s at 0 ms.

These queries were run against the database after each round. The `remaining_tickets` column is
`int unsigned` and has `CHECK (remaining_tickets >= 0)`.

```sql
SELECT SUM(quantity), COUNT(*) FROM orders;
SELECT COUNT(*) FROM events WHERE remaining_tickets < 0;
```
