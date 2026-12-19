#[path = "alpha/adapter.rs"]
mod adapter;
#[path = "alpha/transport.rs"]
mod transport;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = std::env::var("PPA_PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse()?;
    if port == 0 {
        return Err("PPA_PORT must be nonzero".into());
    }
    transport::serve(port)
}
