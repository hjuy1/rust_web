pub mod handler;
pub mod router;
pub mod server;

use server::Server;

#[tokio::main]
async fn main() {
    let default_dir = env!("CARGO_MANIFEST_DIR");
    dbg!(&default_dir);
    let server = Server::new("localhost:8080");
    match server.run().await {
        Ok(_) => {}
        Err(e) => println!("Error: {e}"),
    };
}
