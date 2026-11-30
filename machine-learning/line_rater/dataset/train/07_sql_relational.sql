CREATE TABLE ledger_events (
    event_id    BIGINT PRIMARY KEY,
    account_tag VARCHAR(32) NOT NULL,
    delta_cents BIGINT NOT NULL,
    created_at  TIMESTAMP NOT NULL
);
-- Index for account timeline scans
CREATE INDEX idx_ledger_acct ON ledger_events (account_tag, created_at);
-- TODO: do not run this cross join on prod unless you hate the DBA
-- Recursive CTE generates exponential backoff buckets; FILTER scopes window sum
WITH RECURSIVE buckets(lvl, step_ms) AS (
    SELECT 1, 1000
    UNION ALL
    SELECT lvl + 1, step_ms * 2 FROM buckets WHERE lvl < 5
)
SELECT e.account_tag,
       SUM(e.delta_cents) FILTER (WHERE e.delta_cents > 0) OVER (PARTITION BY e.account_tag ORDER BY e.created_at ROWS BETWEEN 2 PRECEDING AND CURRENT ROW) AS rolling_inflow,
       COALESCE(NULLIF(MAX(b.step_ms), 0), -1) AS max_backoff
FROM ledger_events e CROSS JOIN buckets b
GROUP BY e.account_tag, e.delta_cents, e.created_at;
