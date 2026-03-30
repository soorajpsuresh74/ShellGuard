CREATE CONSTRAINT client_id_unique IF NOT EXISTS FOR (c:Client) REQUIRE c.id IS UNIQUE;
CREATE CONSTRAINT client_name_unique IF NOT EXISTS FOR (c:Client) REQUIRE c.name IS UNIQUE;

CREATE INDEX client_name_index IF NOT EXISTS FOR (c:Client) ON (c.name);
CREATE INDEX client_tenant_index IF NOT EXISTS FOR (c:Client) ON (c.tenant_id);
