ALTER TABLE users ADD CHECK (username ~ '^[a-z0-9]{1,25}$');
