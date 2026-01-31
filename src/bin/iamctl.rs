use shellguard::tui;

fn main() -> std::io::Result<()> {
    println!("Starting ShellGuard Console...");
    tui::run_tui()
}