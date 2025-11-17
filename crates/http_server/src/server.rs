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

    pub async fn run(&self) {
        let listener = TcpListener::bind(self.socket_addr).await.unwrap();
        println!("Running on {}", self.socket_addr);
        loop {
            if let Ok((mut socket, _)) = listener.accept().await {
                println!("Connection established");
                let mut buffer = [0; 1024];
                socket.read(&mut buffer).await.unwrap();
                let req = HttpRequest::from(String::from_utf8_lossy(&buffer).as_ref());
                Router::router(req, &mut socket).await;
            }
        }
    }
}
