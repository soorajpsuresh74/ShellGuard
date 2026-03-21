// Unique constraints
CREATE CONSTRAINT permission_id_unique IF NOT EXISTS
FOR (p:Permission)
REQUIRE p.id IS UNIQUE;

CREATE CONSTRAINT permission_name_unique IF NOT EXISTS
FOR (p:Permission)
REQUIRE p.name IS UNIQUE;

// Index for faster lookups
CREATE INDEX permission_name_index IF NOT EXISTS
FOR (p:Permission)
ON (p.name);