CREATE TABLE IF NOT EXISTS credit_lines (
    borrower VARCHAR(56) PRIMARY KEY,
    credit_limit BIGINT NOT NULL DEFAULT 0,
    utilized_amount BIGINT NOT NULL DEFAULT 0,
    interest_rate_bps INTEGER NOT NULL DEFAULT 500,
    last_update_timestamp BIGINT NOT NULL,
    risk_score INTEGER NOT NULL DEFAULT 500,
    status VARCHAR(20) NOT NULL DEFAULT 'Active',
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS transaction_history (
    id SERIAL PRIMARY KEY,
    account VARCHAR(56) NOT NULL,
    tx_hash VARCHAR(64) NOT NULL,
    amount BIGINT,
    tx_type VARCHAR(20),
    timestamp BIGINT NOT NULL,
    metadata JSONB
);

CREATE TABLE IF NOT EXISTS revenue_attestations (
    id SERIAL PRIMARY KEY,
    account VARCHAR(56) NOT NULL,
    source VARCHAR(50),
    period_start TIMESTAMP,
    period_end TIMESTAMP,
    verified_amount BIGINT,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS identity_bonds (
    account VARCHAR(56) PRIMARY KEY,
    identity_token VARCHAR(255),
    bond_score INTEGER,
    verified BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS risk_score_history (
    id SERIAL PRIMARY KEY,
    account VARCHAR(56) NOT NULL,
    score INTEGER NOT NULL,
    confidence INTEGER,
    timestamp BIGINT NOT NULL,
    factors JSONB
);

CREATE INDEX IF NOT EXISTS idx_transaction_history_account ON transaction_history(account);
CREATE INDEX IF NOT EXISTS idx_risk_score_history_account ON risk_score_history(account);