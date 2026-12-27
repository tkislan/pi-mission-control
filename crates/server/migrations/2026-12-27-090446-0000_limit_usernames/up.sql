ALTER TABLE users ADD CHECK (char_length(username) <= 25);
