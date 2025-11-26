use super::router::Router;
use http::http_request::HttpRequest;
use std::str;
use tokio::{io::AsyncReadExt, net::TcpListener};

pub struct Server<'a> {
    socket_addr: &'a str,
}

impl<'a> Server<'a> {
    pub fn new(socket_addr: &'a str) -> Self {
        Self { socket_addr }
    }

    pub async fn run(&self) -> std::io::Result<()> {
        let listener = TcpListener::bind(self.socket_addr).await?;
        println!("Running on {}", self.socket_addr);
        loop {
            if let Ok((mut socket, addr)) = listener.accept().await {
                println!("Connection established: {addr}");
                let mut buffer = [0; 1024];
                let n = socket.read(&mut buffer).await?;
                let req = HttpRequest::from(String::from_utf8_lossy(&buffer[..n]).as_ref());
                Router::router(req, &mut socket).await;
            }
        }
    }
}
