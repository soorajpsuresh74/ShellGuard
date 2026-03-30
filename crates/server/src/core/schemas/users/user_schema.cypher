CREATE CONSTRAINT user_username_unique IF NOT EXISTS FOR (u:User) REQUIRE u.username IS UNIQUE;

CREATE CONSTRAINT user_email_unique IF NOT EXISTS FOR (u:User) REQUIRE u.email IS UNIQUE;

CREATE INDEX user_username_index IF NOT EXISTS FOR (u:User) ON (u.username);

// RefreshToken schema
CREATE CONSTRAINT refresh_token_id_unique IF NOT EXISTS FOR (r:RefreshToken) REQUIRE r.id IS UNIQUE;
CREATE CONSTRAINT refresh_token_token_unique IF NOT EXISTS FOR (r:RefreshToken) REQUIRE r.token IS UNIQUE;
CREATE INDEX refresh_token_user_id_index IF NOT EXISTS FOR (r:RefreshToken) ON (r.user_id);