CREATE TABLE api_keys (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id uuid NOT NULL REFERENCES users,
    key text NOT NULL UNIQUE
);

CREATE TABLE hosts (
    id uuid PRIMARY KEY DEFAULT uuidv7(),
    user_id uuid NOT NULL REFERENCES users,
    name text NOT NULL,
    hostname text NOT NULL,
    UNIQUE (user_id, name)
);
