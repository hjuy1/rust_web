use http::{http_request::HttpRequest, http_response::HttpResponse};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, env};
use tokio::fs;

pub trait Handler {
    #[allow(async_fn_in_trait)]
    async fn handle<'a>(req: &'a HttpRequest) -> HttpResponse<'a>;

    #[allow(async_fn_in_trait)]
    async fn load_file(file: &str) -> Option<String> {
        let default_dir = format!("{}/public", env!("CARGO_MANIFEST_DIR"));
        let public_dir = env::var("PUBLIC_PATH").unwrap_or(default_dir);
        let path = format!("{public_dir}/{file}");
        fs::read_to_string(path).await.ok()
    }
}

pub struct WebServiceHandler;
pub struct StaicPageHandler;
pub struct PageNotFoundHandler;

#[derive(Deserialize, Serialize)]
pub struct OrderStatus {
    id: i32,
    date: String,
    status: String,
}

impl WebServiceHandler {
    async fn load_json() -> Vec<OrderStatus> {
        let default_dir = format!("{}/data", env!("CARGO_MANIFEST_DIR"));
        let public_dir = env::var("DATA_PATH").unwrap_or(default_dir);
        let path = format!("{public_dir}/orders.json");
        let s = fs::read_to_string(path).await.unwrap();
        let orders: Vec<OrderStatus> = serde_json::from_str(&s).unwrap();
        orders
    }
}

impl Handler for WebServiceHandler {
    async fn handle<'a>(req: &'a HttpRequest) -> HttpResponse<'a> {
        let http::http_request::Resource::Path(p) = &req.resource;
        let route: Vec<_> = p.split('/').collect();
        if route.len() <= 2 {
            return HttpResponse::new("404", None, Self::load_file("404.html").await);
        }
        match route[2] {
            "shopping" if route.len() > 2 && route[3] == "orders" => {
                let body = serde_json::to_string(&Self::load_json().await).ok();
                let mut map = HashMap::new();
                map.insert("Content-type", "application/json");
                HttpResponse::new("200", Some(map), body)
            }
            _ => HttpResponse::new("404", None, Self::load_file("404.html").await),
        }
    }
}

impl Handler for PageNotFoundHandler {
    async fn handle<'a>(_: &'a HttpRequest) -> HttpResponse<'a> {
        HttpResponse::new("404", None, Self::load_file("404.html").await)
    }
}

impl Handler for StaicPageHandler {
    async fn handle<'a>(req: &'a HttpRequest) -> HttpResponse<'a> {
        let http::http_request::Resource::Path(p) = &req.resource;
        let route: Vec<_> = p.split('/').collect();
        match route[1] {
            "" => HttpResponse::new("200", None, Self::load_file("index.html").await),
            "health" => HttpResponse::new("200", None, Self::load_file("index.html").await),
            path => match Self::load_file(path).await {
                Some(contents) => {
                    let mut map = HashMap::new();
                    if path.ends_with("css") {
                        map.insert("Content-Type", "text/css");
                    } else if path.ends_with("js") {
                        map.insert("Content-Type", "text/javascript");
                    } else {
                        map.insert("Content-Type", "text/html");
                    }
                    HttpResponse::new("200", Some(map), Some(contents))
                }
                None => HttpResponse::new("404", None, Self::load_file("404.html").await),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::http_request::{Method, Resource, Version};
    use std::path::PathBuf;
    use tokio::fs;

    // 创建临时目录和文件的辅助函数
    async fn create_test_files() -> (PathBuf, PathBuf) {
        let public_dir = PathBuf::from("public");
        let data_dir = PathBuf::from("data");
        let _ = fs::create_dir(&public_dir).await;
        let _ = fs::create_dir(&data_dir).await;

        // 创建测试用的HTML文件
        let index_path: PathBuf = public_dir.as_path().join("index.html");
        if !index_path.exists() {
            fs::write(&index_path, r#"<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>Index</title></head><body>This a Index page</body></html>"#)
            .await
            .unwrap();
        }

        let not_found_path: PathBuf = public_dir.as_path().join("404.html");
        if !not_found_path.exists() {
            fs::write(&not_found_path, r#"<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0"><title>404</title></head><body>Not Found</body></html>"#)
            .await
            .unwrap();
        }

        let css_path: PathBuf = public_dir.as_path().join("style.css");
        if !css_path.exists() {
            fs::write(&css_path, "body { color: red; }").await.unwrap();
        }

        let js_path: PathBuf = public_dir.as_path().join("script.js");
        if !js_path.exists() {
            fs::write(&js_path, "console.log('test');").await.unwrap();
        }

        // 创建测试用的JSON数据
        let orders_path: PathBuf = data_dir.as_path().join("orders.json");
        if !orders_path.exists() {
            let json_content = r#"[{"id": 1, "date": "2024-01-08", "status": "shipped"},{"id": 2, "date": "2021-04-23", "status": "shipped"},{"id": 4, "date": "2025-03-12", "status": "shipped"},{"id": 5, "date": "2020-11-05", "status": "shipped"}]"#;
            fs::write(&orders_path, json_content).await.unwrap();
        }

        (public_dir, data_dir)
    }

    // 创建HTTP请求的辅助函数
    fn create_http_request(path: &str) -> HttpRequest {
        HttpRequest {
            method: Method::Get,
            resource: Resource::Path(path.to_string()),
            version: Version::V1_1,
            headers: HashMap::new(),
            msg_body: String::new(),
        }
    }

    #[tokio::test]
    async fn test_web_service_handler() {
        let (public_dir, data_dir): (PathBuf, PathBuf) = create_test_files().await;

        // 设置环境变量
        unsafe {
            std::env::set_var("PUBLIC_PATH", public_dir.as_path().to_str().unwrap());
            std::env::set_var("DATA_PATH", data_dir.as_path().to_str().unwrap());
        }

        // 测试有效路由
        let req = create_http_request("/api/shopping/orders");
        let response = WebServiceHandler::handle(&req).await;

        assert_eq!(response.status_code(), "200");
        assert!(response.body().len() != 0);
        assert!(response.headers_string().len() != 0);

        let headers = response.headers().as_ref().unwrap();
        assert_eq!(headers.get("Content-type"), Some(&"application/json"));

        // 测试路由长度不足的情况
        let req = create_http_request("/api");
        let response = WebServiceHandler::handle(&req).await;

        assert_eq!(response.status_code(), "404");
        assert!(response.body().len() != 0);
        assert!(response.body().contains("Not Found"));

        // 测试错误路径
        let req = create_http_request("/api/wrong/path");
        let response = WebServiceHandler::handle(&req).await;

        assert_eq!(response.status_code(), "404");
        assert!(response.body().len() != 0);

        // 恢复环境变量
        unsafe {
            std::env::remove_var("PUBLIC_PATH");
            std::env::remove_var("DATA_PATH");
        }
    }

    #[tokio::test]
    async fn test_static_page_handler() {
        let (public_dir, _data_dir): (PathBuf, PathBuf) = create_test_files().await;

        // 设置环境变量
        unsafe {
            std::env::set_var("PUBLIC_PATH", public_dir.as_path().to_str().unwrap());
        }

        // 测试根路径
        let req = create_http_request("/");
        let response = StaicPageHandler::handle(&req).await; // 注意拼写应为 StaticPageHandler

        assert_eq!(response.status_code(), "200");
        assert!(response.body().len() != 0);
        assert!(response.body().contains("Index"));

        // 测试健康检查路径
        let req = create_http_request("/health");
        let response = StaicPageHandler::handle(&req).await;

        assert_eq!(response.status_code(), "200");
        assert!(response.body().len() != 0);
        assert!(response.body().contains("Index"));

        // 测试CSS文件
        let req = create_http_request("/style.css");
        let response = StaicPageHandler::handle(&req).await;

        assert_eq!(response.status_code(), "200");
        assert!(response.body().len() != 0);
        assert!(response.headers().is_some());

        let headers = response.headers().as_ref().unwrap();
        assert_eq!(headers.get("Content-Type"), Some(&"text/css"));

        // 测试JS文件
        let req = create_http_request("/script.js");
        let response = StaicPageHandler::handle(&req).await;

        assert_eq!(response.status_code(), "200");
        assert!(response.body().len() != 0);
        assert!(response.headers().is_some());

        let headers = response.headers().as_ref().unwrap();
        assert_eq!(headers.get("Content-Type"), Some(&"text/javascript"));

        // 测试不存在的文件
        let req = create_http_request("/nonexistent.html");
        let response = StaicPageHandler::handle(&req).await;

        assert_eq!(response.status_code(), "404");
        assert!(response.body().len() != 0);
        assert!(response.body().contains("Not Found"));

        // 恢复环境变量
        unsafe {
            std::env::remove_var("PUBLIC_PATH");
        }
    }

    #[tokio::test]
    async fn test_page_not_found_handler() {
        let (public_dir, _data_dir): (PathBuf, PathBuf) = create_test_files().await;

        // 设置环境变量
        unsafe {
            std::env::set_var("PUBLIC_PATH", public_dir.as_path().to_str().unwrap());
        }

        // 测试PageNotFoundHandler总是返回404
        let req = create_http_request("/any/path");
        let response = PageNotFoundHandler::handle(&req).await;

        assert_eq!(response.status_code(), "404");
        assert!(response.body().len() != 0);
        assert!(response.body().contains("Not Found"));

        // 恢复环境变量
        unsafe {
            std::env::remove_var("PUBLIC_PATH");
        }
    }

    #[tokio::test]
    async fn test_load_file() {
        let (public_dir, _data_dir): (PathBuf, PathBuf) = create_test_files().await;

        // 设置环境变量
        unsafe {
            std::env::set_var("PUBLIC_PATH", public_dir.as_path().to_str().unwrap());
        }

        // 测试成功加载文件
        let content = StaicPageHandler::load_file("index.html").await; // 使用实现trait的结构体调用

        assert!(content.is_some());
        assert!(content.unwrap().contains("Index"));

        // 测试加载不存在的文件
        let content = StaicPageHandler::load_file("missing.html").await;

        assert!(content.is_none());

        // 恢复环境变量
        unsafe {
            std::env::remove_var("PUBLIC_PATH");
        }
    }

    #[tokio::test]
    async fn test_load_json() {
        let (_public_dir, data_dir): (PathBuf, PathBuf) = create_test_files().await;

        // 设置环境变量
        unsafe {
            std::env::set_var("DATA_PATH", data_dir.as_path().to_str().unwrap());
        }

        // 测试加载JSON数据
        let orders = WebServiceHandler::load_json().await;

        assert_eq!(orders.len(), 4);
        assert_eq!(orders[0].id, 1);
        assert_eq!(orders[1].date, "2021-04-23");
        assert_eq!(orders[3].status, "shipped");

        // 恢复环境变量
        unsafe {
            std::env::remove_var("DATA_PATH");
        }
    }
}
