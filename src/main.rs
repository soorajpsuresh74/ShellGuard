mod backend;
mod tui;
mod utils;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("Starting ShellGuard IAM...");

    let (tx, rx) = std::sync::mpsc::channel();
    let tx1 = tx.clone();
    
    std::thread::spawn(move || {
        let result = tui::run_tui();
        let _ = tx1.send(result);
    });

    let backend_result = backend::run_backend().await;
    
    let _ = rx.recv();
    
    if let Err(e) = backend_result {
        eprintln!("Backend error: {}", e);
    }

    println!("ShellGuard exited.");
    Ok(())
}

