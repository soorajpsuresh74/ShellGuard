// Unique constraints
CREATE CONSTRAINT role_id_unique IF NOT EXISTS
FOR (r:Role)
REQUIRE r.id IS UNIQUE;

CREATE CONSTRAINT role_name_unique IF NOT EXISTS
FOR (r:Role)
REQUIRE r.name IS UNIQUE;

// Index for faster lookups
CREATE INDEX role_name_index IF NOT EXISTS
FOR (r:Role)
ON (r.name);