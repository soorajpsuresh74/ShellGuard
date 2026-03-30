use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHasher};
use neo4rs::{query, Graph};

pub async fn init_schema(graph: &Graph) -> Result<(), Box<dyn std::error::Error>> {
    // Embed schema files into the binary
    let schemas = vec![
        include_str!("users/user_schema.cypher"),
        include_str!("roles/role_schema.cypher"),
        include_str!("permissions/permission_schema.cypher"),
        include_str!("tenants/tenant_schema.cypher"),
        include_str!("clients/clients_schema.cypher"),
    ];

    for schema in schemas {
        for statement in schema.split(';') {
            let stmt = statement.trim();
            if stmt.is_empty() {
                continue;
            }

            if stmt.starts_with("//") {
                continue;
            }

            graph.run(query(stmt)).await?;
        }
    }

    println!("Neo4j schema initialized");

    seed_initial_data(graph).await?;

    Ok(())
}

async fn seed_initial_data(graph: &Graph) -> Result<(), Box<dyn std::error::Error>> {
    // Check if any user exists
    let check_query = query("MATCH (u:User) RETURN count(u) as count");
    let mut result = graph.execute(check_query).await?;

    if let Some(row) = result.next().await? {
        let count: i64 = row.get("count").unwrap_or(0);

        if count == 0 {
            println!("No users found. Seeding initial users...");

            let admin_hash = hash_password("admin")?;
            let test_hash = hash_password("a")?;

            let seed_query = query(
                "
                CREATE (tenant:Tenant {
                    id: randomUUID(),
                    name: 'Administration',
                    description: 'Administration tenant for core users',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })

                CREATE (client:Client {
                    id: randomUUID(),
                    name: 'AdministrationClient',
                    description: 'Top-level administration client',
                    tenant_id: 'Administration',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (tenant)-[:HAS_CLIENT {created_at: toString(datetime())}]->(client)

                CREATE (r:Role {
                    id: randomUUID(),
                    name: 'Admin',
                    description: 'Super Administrator',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (tenant)-[:HAS_ROLE {created_at: toString(datetime())}]->(r)
                CREATE (client)-[:HAS_ROLE {created_at: toString(datetime())}]->(r)

                CREATE (p1:Permission {
                    id: randomUUID(),
                    name: 'DoAll',
                    description: 'Full access to administration operations',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (p2:Permission {
                    id: randomUUID(),
                    name: 'ManageUsers',
                    description: 'Can manage user accounts',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (p3:Permission {
                    id: randomUUID(),
                    name: 'ManagePolicies',
                    description: 'Can manage role policies and permissions',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (r)-[:HAS_PERMISSION {created_at: toString(datetime())}]->(p1)
                CREATE (r)-[:HAS_PERMISSION {created_at: toString(datetime())}]->(p2)
                CREATE (r)-[:HAS_PERMISSION {created_at: toString(datetime())}]->(p3)

                CREATE (admin:User {
                    id: randomUUID(),
                    username: 'admin',
                    password_hash: $admin_hash,
                    email: 'admin@shellguard.io',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (admin)-[:BELONGS_TO]->(tenant)
                CREATE (admin)-[:HAS_ROLE {created_at: toString(datetime())}]->(r)

                CREATE (test:User {
                    id: randomUUID(),
                    username: 'a',
                    password_hash: $test_hash,
                    email: 'a@test.com',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (test)-[:BELONGS_TO]->(tenant)
                CREATE (test)-[:HAS_ROLE {created_at: toString(datetime())}]->(r)
            "
            )
            .param("admin_hash", admin_hash)
            .param("test_hash", test_hash);

            graph.run(seed_query).await?;
        }
    }

    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, Box<dyn std::error::Error>> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| format!("Hashing error: {:?}", e))? 
        .to_string();

    Ok(hash)
}
