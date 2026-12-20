CREATE TABLE IF NOT EXISTS daily_games (
    account TEXT NOT NULL, queue INTEGER NOT NULL, game INTEGER NOT NULL,
    ended INTEGER NOT NULL, day TEXT NOT NULL, win INTEGER NOT NULL,
    PRIMARY KEY(account, queue, game)
);
CREATE INDEX IF NOT EXISTS daily_by_date ON daily_games(account,queue,day);
CREATE TABLE IF NOT EXISTS daily_rank (
    account TEXT NOT NULL, queue INTEGER NOT NULL, day TEXT NOT NULL,
    opening INTEGER NOT NULL, started INTEGER NOT NULL,
    closing INTEGER NOT NULL, observed INTEGER NOT NULL,
    PRIMARY KEY(account,queue,day)
);
CREATE TABLE IF NOT EXISTS account_profiles (
    id INTEGER PRIMARY KEY, account TEXT NOT NULL UNIQUE, data TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS rank_steps (
    id INTEGER PRIMARY KEY, account TEXT NOT NULL, queue INTEGER NOT NULL,
    observed INTEGER NOT NULL, grade INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS steps_by_queue ON rank_steps(account,queue,id);
