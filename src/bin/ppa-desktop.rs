#[cfg(target_os = "linux")]
#[path = "../desktop/mod.rs"]
mod desktop;

fn main() {
    #[cfg(target_os = "linux")]
    if let Err(error) = desktop::run() {
        eprintln!("Purchase Priority: {error}");
        std::process::exit(1);
    }
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("Purchase Priority desktop currently requires Linux.");
        std::process::exit(1);
    }
}
