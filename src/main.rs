use shellguard::backend;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("Starting ShellGuard IAM Backend...");
    if let Err(e) = backend::run_backend().await {
        eprintln!("Backend error: {}", e);
    }

    println!("ShellGuard Backend exited.");
    Ok(())
}
