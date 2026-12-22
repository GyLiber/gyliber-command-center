CREATE TABLE IF NOT EXISTS gyliber_ai_intake_records (
    owner TEXT NOT NULL,
    record_id TEXT NOT NULL,
    batch_id TEXT NOT NULL,
    title TEXT NOT NULL,
    document TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (owner, record_id)
);
CREATE INDEX IF NOT EXISTS gyliber_ai_intake_owner_created
    ON gyliber_ai_intake_records (owner, created_at DESC);
CREATE TABLE IF NOT EXISTS gyliber_ai_intake_imports (
    owner TEXT NOT NULL,
    batch_id TEXT NOT NULL,
    digest TEXT NOT NULL,
    record_count INTEGER NOT NULL CHECK (record_count BETWEEN 1 AND 100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (owner, batch_id)
);
