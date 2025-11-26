use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Method {
    Get,
    Post,
    Delete,
    Option,
    Uninitialized,
}

impl From<&str> for Method {
    fn from(s: &str) -> Self {
        match s {
            "GET" => Method::Get,
            "POST" => Method::Post,
            "DELETE" => Method::Delete,
            "OPTION" => Method::Option,
            _ => Method::Uninitialized,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Resource {
    Path(String),
}

#[derive(Debug, PartialEq)]
pub enum Version {
    V1_1,
    V2_0,
    Uninitialized,
}

impl From<&str> for Version {
    fn from(s: &str) -> Self {
        match s {
            "HTTP/1.1" => Version::V1_1,
            "Http/2.0" => Version::V2_0,
            _ => Version::Uninitialized,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct HttpRequest {
    pub method: Method,
    pub resource: Resource,
    pub version: Version,
    pub headers: HashMap<String, String>,
    pub msg_body: String,
}

impl From<&str> for HttpRequest {
    fn from(s: &str) -> Self {
        let (mut method, mut resource, mut version, mut headers, mut msg_body) = (
            Method::Uninitialized,
            Resource::Path(String::new()),
            Version::Uninitialized,
            HashMap::with_capacity(10),
            String::new(),
        );
        for line in s.lines() {
            if line.contains("HTTP") {
                (method, resource, version) = parse_req_line(line);
            } else if line.contains(':') {
                let (k, v) = parse_header_line(line);
                headers.insert(k, v);
            } else if !line.is_empty() {
                msg_body = line.to_string();
            }
        }
        Self {
            method,
            version,
            resource,
            headers,
            msg_body,
        }
    }
}

fn parse_header_line(line: &str) -> (String, String) {
    if let Some((k, v)) = line.split_once(':') {
        (k.trim().to_string(), v.trim().to_string())
    } else {
        (String::new(), String::new())
    }
}

fn parse_req_line(req: &str) -> (Method, Resource, Version) {
    let (mut method, mut resource, mut version) =
        (Method::Uninitialized, String::new(), Version::Uninitialized);
    let mut word = req.split_ascii_whitespace();
    if let Some(s) = word.next() {
        method = s.into();
    }
    if let Some(s) = word.next() {
        resource = s.to_string();
    }
    if let Some(s) = word.next() {
        version = s.into();
    }
    (method, Resource::Path(resource), version)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Method 枚举 From trait 测试
    #[test]
    fn test_method_from_str() {
        // 测试 GET 方法转换
        assert_eq!(Method::from("GET"), Method::Get);

        // 测试 POST 方法转换
        assert_eq!(Method::from("POST"), Method::Post);

        // 测试 DELETE 方法转换
        assert_eq!(Method::from("DELETE"), Method::Delete);

        // 测试 OPTION 方法转换
        assert_eq!(Method::from("OPTION"), Method::Option);

        // 测试未知方法转换为 Uninitialized
        assert_eq!(Method::from("PUT"), Method::Uninitialized);
        assert_eq!(Method::from("UNKNOWN"), Method::Uninitialized);
    }

    // Version 枚举 From trait 测试
    #[test]
    fn test_version_from_str() {
        // 测试 HTTP/1.1 版本转换
        assert_eq!(Version::from("HTTP/1.1"), Version::V1_1);

        // 测试 Http/2.0 版本转换
        assert_eq!(Version::from("Http/2.0"), Version::V2_0);

        // 测试未知版本转换为 Uninitialized
        assert_eq!(Version::from("HTTP/1.0"), Version::Uninitialized);
        assert_eq!(Version::from("UNKNOWN"), Version::Uninitialized);
    }

    // parse_header_line 函数测试
    #[test]
    fn test_parse_header_line() {
        // 测试正常头部解析
        let (key, value) = parse_header_line("Content-Type: application/json");
        assert_eq!(key, "Content-Type");
        assert_eq!(value, "application/json");

        // 测试无冒号的行解析
        let (key, value) = parse_header_line("invalid header");
        assert_eq!(key, "");
        assert_eq!(value, "");

        // 测试空字符串
        let (key, value) = parse_header_line("");
        assert_eq!(key, "");
        assert_eq!(value, "");
    }

    // parse_req_line 函数测试
    #[test]
    fn test_parse_req_line() {
        // 测试完整请求行解析
        let (method, resource, version) = parse_req_line("GET /index.html HTTP/1.1");
        assert_eq!(method, Method::Get);
        assert_eq!(resource, Resource::Path("/index.html".to_string()));
        assert_eq!(version, Version::V1_1);

        // 测试只有方法的不完整请求行
        let (method, resource, version) = parse_req_line("POST");
        assert_eq!(method, Method::Post);
        assert_eq!(resource, Resource::Path("".to_string()));
        assert_eq!(version, Version::Uninitialized);

        // 测试方法和路径的请求行
        let (method, resource, version) = parse_req_line("DELETE /api/users");
        assert_eq!(method, Method::Delete);
        assert_eq!(resource, Resource::Path("/api/users".to_string()));
        assert_eq!(version, Version::Uninitialized);
    }

    // HttpRequest 结构体 From trait 测试
    #[test]
    fn test_http_request_from_str_complete() {
        // 测试完整 HTTP 请求解析
        let http_request_str = "GET /index.html HTTP/1.1\r\n\
                                Host: localhost:8080\r\n\
                                Content-Type: application/json\r\n\
                                \r\n\
                                {\"key\": \"value\"}";

        let request: HttpRequest = http_request_str.into();

        // 验证请求行解析
        assert_eq!(request.method, Method::Get);
        assert_eq!(request.resource, Resource::Path("/index.html".to_string()));
        assert_eq!(request.version, Version::V1_1);

        // 验证头部解析
        println!("{:#?}", request.headers);
        assert_eq!(request.headers.len(), 2);
        assert_eq!(
            request.headers.get("Host"),
            Some(&"localhost:8080".to_string())
        );
        assert_eq!(
            request.headers.get("Content-Type"),
            Some(&"application/json".to_string())
        );

        // 验证消息体解析
        assert_eq!(request.msg_body, "{\"key\": \"value\"}");
    }

    #[test]
    fn test_http_request_from_str_only_request_line() {
        // 测试只有请求行的解析
        let http_request_str = "POST /api/data HTTP/1.1";
        let request: HttpRequest = http_request_str.into();

        assert_eq!(request.method, Method::Post);
        assert_eq!(request.resource, Resource::Path("/api/data".to_string()));
        assert_eq!(request.version, Version::V1_1);
        assert!(request.headers.is_empty());
        assert_eq!(request.msg_body, "");
    }

    #[test]
    fn test_http_request_from_str_with_headers() {
        // 测试带头部的请求解析
        let http_request_str = "DELETE /users/123 HTTP/1.1\r\n\
                                Authorization: Bearer token123\r\n\
                                User-Agent: RustClient/1.0";

        let request: HttpRequest = http_request_str.into();

        assert_eq!(request.method, Method::Delete);
        assert_eq!(request.resource, Resource::Path("/users/123".to_string()));
        assert_eq!(request.version, Version::V1_1);
        assert_eq!(request.headers.len(), 2);
        assert_eq!(
            request.headers.get("Authorization"),
            Some(&"Bearer token123".to_string())
        );
        assert_eq!(
            request.headers.get("User-Agent"),
            Some(&"RustClient/1.0".to_string())
        );
        assert_eq!(request.msg_body, "");
    }

    #[test]
    fn test_http_request_from_str_empty() {
        // 测试空字符串解析
        let http_request_str = "";
        let request: HttpRequest = http_request_str.into();

        assert_eq!(request.method, Method::Uninitialized);
        assert_eq!(request.resource, Resource::Path("".to_string()));
        assert_eq!(request.version, Version::Uninitialized);
        assert!(request.headers.is_empty());
        assert_eq!(request.msg_body, "");
    }
}
