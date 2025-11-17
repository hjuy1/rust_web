use super::handler::{Handler, PageNotFoundHandler, StaicPageHandler, WebServiceHandler};
use http::{
    http_request::{self, HttpRequest},
    http_response::HttpResponse,
};
use tokio::net::TcpStream;

pub struct Router;

impl Router {
    pub async fn router(req: HttpRequest, stream: &mut TcpStream) {
        match req.method {
            http_request::Method::Get => match &req.resource {
                http_request::Resource::Path(path) => {
                    let route: Vec<_> = path.split('/').collect();
                    match route[1] {
                        "api" => {
                            let resp: HttpResponse = WebServiceHandler::handle(&req).await;
                            resp.send_async(stream).await.unwrap();
                        }
                        _ => {
                            let resp: HttpResponse = StaicPageHandler::handle(&req).await;
                            resp.send_async(stream).await.unwrap();
                        }
                    }
                }
            },
            http_request::Method::Post => todo!(),
            http_request::Method::Delete => todo!(),
            http_request::Method::Option => todo!(),
            http_request::Method::Uninitialized => {
                PageNotFoundHandler::handle(&req).await;
            }
        }
    }
}
