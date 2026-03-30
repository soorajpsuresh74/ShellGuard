// Tenant schema
CREATE CONSTRAINT tenant_id_unique IF NOT EXISTS FOR (t:Tenant) REQUIRE t.id IS UNIQUE;
CREATE CONSTRAINT tenant_name_unique IF NOT EXISTS FOR (t:Tenant) REQUIRE t.name IS UNIQUE;

CREATE INDEX tenant_name_index IF NOT EXISTS FOR (t:Tenant) ON (t.name);
CREATE INDEX tenant_domain_index IF NOT EXISTS FOR (t:Tenant) ON (t.domain);

// Optionally, a relationship from user to tenant may be used for multi-tenancy
// (uncomment and use as required). 
// CREATE INDEX tenant_owner_index IF NOT EXISTS FOR (t:Tenant) ON (t.owner_id);
