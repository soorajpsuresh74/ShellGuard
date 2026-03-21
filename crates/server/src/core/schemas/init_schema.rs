use neo4rs::{Graph, query};

pub async fn init_schema(graph: &Graph) -> Result<(), Box<dyn std::error::Error>> {
    // Embed schema files into the binary to ensure they are available at runtime
    let schemas = vec![
        include_str!("users/user_schema.cypher"),
        include_str!("roles/role_schema.cypher"),
        include_str!("permissions/permission_schema.cypher"),
    ];

    for schema in schemas {
        // Split statements by semicolon as neo4rs runs one query at a time
        for statement in schema.split(';') {
            let stmt = statement.trim();
            if !stmt.is_empty() {
                graph.run(query(stmt)).await?;
            }
        }
    }
    
    println!("Neo4j schema initialized");

    seed_initial_data(graph).await?;
    
    Ok(())
}

async fn seed_initial_data(graph: &Graph) -> Result<(), Box<dyn std::error::Error>> {
    // Check if any user exists in the database
    let check_query = query("MATCH (u:User) RETURN count(u) as count");
    let mut result = graph.execute(check_query).await?;

    if let Some(row) = result.next().await? {
        let count: i64 = row.get("count").unwrap_or(0);
        if count == 0 {
            println!("No users found. Seeding initial admin user...");

            // Create admin user, admin role, and link them
            let seed_query = query("
                CREATE (u:User {
                    id: 1,
                    username: 'admin',
                    password_hash: '$argon2id$v=19$m=4096,t=3,p=1$dummy$dummy',
                    email: 'admin@shellguard.io',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (r:Role {
                    id: 1,
                    name: 'Admin',
                    description: 'Super Administrator',
                    version: 1,
                    created_at: toString(datetime()),
                    updated_at: toString(datetime())
                })
                CREATE (u)-[:HAS_ROLE {created_at: toString(datetime())}]->(r)
            ");
            
            graph.run(seed_query).await?;
            println!("Initial data seeded successfully.");
        }
    }

    Ok(())
}