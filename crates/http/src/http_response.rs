use std::{
    collections::HashMap,
    io::{Result, Write},
    sync::LazyLock,
};
use tokio::io::{AsyncWrite, AsyncWriteExt};

const STATUS: LazyLock<HashMap<&str, (&str, &str)>> = LazyLock::new(|| {
    HashMap::from_iter([
        ("100", ("Continue", "继续。客户端应继续其请求")),
        (
            "101",
            (
                "Switching Protocols",
                "切换协议。服务器根据客户端的请求切换协议。只能切换到更高级的协议，例如，切换到HTTP的新版本协议",
            ),
        ),
        ("200", ("OK", "请求成功。一般用于GET与POST请求")),
        ("201", ("Created", "已创建。成功请求并创建了新的资源")),
        ("202", ("Accepted", "已接受。已经接受请求，但未处理完成")),
        (
            "203",
            (
                "Non-Authoritative Information",
                "非授权信息。请求成功。但返回的meta信息不在原始的服务器，而是一个副本",
            ),
        ),
        (
            "204",
            (
                "No Content",
                "无内容。服务器成功处理，但未返回内容。在未更新网页的情况下，可确保浏览器继续显示当前文档",
            ),
        ),
        (
            "205",
            (
                "Reset Content",
                "重置内容。服务器处理成功，用户终端（例如：浏览器）应重置文档视图。可通过此返回码清除浏览器的表单域",
            ),
        ),
        (
            "206",
            ("Partial Content", "部分内容。服务器成功处理了部分GET请求"),
        ),
        (
            "300",
            (
                "Multiple Choices",
                "多种选择。请求的资源可包括多个位置，相应可返回一个资源特征与地址的列表用于用户终端（例如：浏览器）选择",
            ),
        ),
        (
            "301",
            (
                "Moved Permanently",
                "永久移动。请求的资源已被永久的移动到新URI，返回信息会包括新的URI，浏览器会自动定向到新URI。今后任何新的请求都应使用新的URI代替",
            ),
        ),
        (
            "302",
            (
                "Found",
                "临时移动。与301类似。但资源只是临时被移动。客户端应继续使用原有URI",
            ),
        ),
        (
            "303",
            (
                "See Other",
                "查看其它地址。与301类似。使用GET和POST请求查看",
            ),
        ),
        (
            "304",
            (
                "Not Modified",
                "未修改。所请求的资源未修改，服务器返回此状态码时，不会返回任何资源。客户端通常会缓存访问过的资源，通过提供一个头信息指出客户端希望只返回在指定日期之后修改的资源",
            ),
        ),
        (
            "305",
            ("Use Proxy", "使用代理。所请求的资源必须通过代理访问"),
        ),
        ("306", ("Unused", "已经被废弃的HTTP状态码")),
        (
            "307",
            (
                "Temporary Redirect",
                "临时重定向。与302类似。使用GET请求重定向",
            ),
        ),
        (
            "400",
            ("Bad Request", "客户端请求的语法错误，服务器无法理解"),
        ),
        ("401", ("Unauthorized", "请求要求用户的身份认证")),
        ("402", ("Payment Required", "保留，将来使用")),
        (
            "403",
            (
                "Forbidden",
                "服务器理解请求客户端的请求，但是拒绝执行此请求",
            ),
        ),
        (
            "404",
            (
                "Not Found",
                "服务器无法根据客户端的请求找到资源（网页）。通过此代码，网站设计人员可设置'您所请求的资源无法找到'的个性页面",
            ),
        ),
        ("405", ("Method Not Allowed", "客户端请求中的方法被禁止")),
        (
            "406",
            (
                "Not Acceptable",
                "服务器无法根据客户端请求的内容特性完成请求",
            ),
        ),
        (
            "407",
            (
                "Proxy Authentication Required",
                "请求要求代理的身份认证，与401类似，但请求者应当使用代理进行授权",
            ),
        ),
        (
            "408",
            (
                "Request Time-out",
                "服务器等待客户端发送的请求时间过长，超时",
            ),
        ),
        (
            "409",
            (
                "Conflict",
                "服务器完成客户端的PUT请求是可能返回此代码，服务器处理请求时发生了冲突",
            ),
        ),
        (
            "410",
            (
                "Gone",
                "客户端请求的资源已经不存在。410不同于404，如果资源以前有现在被永久删除了可使用410代码，网站设计人员可通过301代码指定资源的新位置",
            ),
        ),
        (
            "411",
            (
                "Length Required",
                "服务器无法处理客户端发送的不带Content-Length的请求信息",
            ),
        ),
        (
            "412",
            ("Precondition Failed", "客户端请求信息的先决条件错误"),
        ),
        (
            "413",
            (
                "Request Entity Too Large",
                "由于请求的实体过大，服务器无法处理，因此拒绝请求。为防止客户端的连续请求，服务器可能会关闭连接。如果只是服务器暂时无法处理，则会包含一个Retry-After的响应信息",
            ),
        ),
        (
            "414",
            (
                "Request-URI Too Large",
                "请求的URI过长（URI通常为网址），服务器无法处理",
            ),
        ),
        (
            "415",
            ("Unsupported Media Type", "服务器无法处理请求附带的媒体格式"),
        ),
        (
            "416",
            ("Requested range not satisfiable", "客户端请求的范围无效"),
        ),
        (
            "417",
            ("Expectation Failed", "服务器无法满足Expect的请求头信息"),
        ),
        (
            "500",
            ("Internal Server Error", "服务器内部错误，无法完成请求"),
        ),
        (
            "501",
            ("Not Implemented", "服务器不支持请求的功能，无法完成请求"),
        ),
        (
            "502",
            (
                "Bad Gateway",
                "充当网关或代理的服务器，从远端服务器接收到了一个无效的请求",
            ),
        ),
        (
            "503",
            (
                "Service Unavailable",
                "由于超载或系统维护，服务器暂时的无法处理客户端的请求。延时的长度可包含在服务器的Retry-After头信息中",
            ),
        ),
        (
            "504",
            (
                "Gateway Time-out",
                "充当网关或代理的服务器，未及时从远端服务器获取请求",
            ),
        ),
        (
            "505",
            (
                "HTTP Version not supported",
                "服务器不支持请求的HTTP协议的版本，无法完成处理",
            ),
        ),
    ])
});

#[derive(Debug, PartialEq, Clone)]
pub struct HttpResponse<'a> {
    version: &'a str,
    status_code: &'a str,
    status_text: &'a str,
    headers: Option<HashMap<&'a str, &'a str>>,
    body: Option<String>,
}

impl Default for HttpResponse<'_> {
    fn default() -> Self {
        Self {
            version: "HTTP/1.1",
            status_code: "200",
            status_text: "OK",
            headers: None,
            body: None,
        }
    }
}

impl<'a> HttpResponse<'a> {
    pub fn new(
        status_code: &'a str,
        headers: Option<HashMap<&'a str, &'a str>>,
        msg_body: Option<String>,
    ) -> Self {
        let mut responce = HttpResponse::default();
        if status_code != "200" {
            responce.status_code = status_code;
        }
        responce.headers = match headers {
            Some(_) => headers,
            None => Some(HashMap::from([("Content-type", "text/html")])),
        };
        responce.status_text = match STATUS.get(responce.status_code) {
            Some((en, _)) => en,
            None => "Not Found",
        };
        responce.body = msg_body;
        responce
    }

    pub fn send(&self, writer: &mut impl Write) -> Result<()> {
        write!(writer, "{}", String::from(self.clone()))
    }

    pub async fn send_async(
        &self,
        writer: &mut (impl AsyncWrite + std::marker::Unpin),
    ) -> Result<usize> {
        writer.write(String::from(self.clone()).as_bytes()).await
    }

    pub fn version(&self) -> &str {
        self.version
    }

    pub fn status_code(&self) -> &str {
        self.status_code
    }

    pub fn status_text(&self) -> &str {
        self.status_text
    }

    pub fn headers(&self) -> &Option<HashMap<&'a str, &'a str>> {
        &self.headers
    }

    pub fn headers_string(&self) -> String {
        let mut string_map = "".to_string();
        if let Some(map) = &self.headers {
            for (k, v) in map {
                string_map.push_str(&format!("{k}: {v}\n"));
            }
        };
        string_map
    }

    pub fn body(&self) -> &str {
        match &self.body {
            Some(body) => body,
            None => "",
        }
    }
}

impl From<HttpResponse<'_>> for String {
    fn from(res: HttpResponse) -> Self {
        format!(
            "{} {} {}\r\n{}Content-Length: {}\r\n\r\n{}",
            res.version,
            res.status_code,
            res.status_text,
            res.headers_string(),
            res.body().len(),
            res.body()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_default_response() {
        // TC01: 默认构造
        let response = HttpResponse::new("200", None, None);
        assert_eq!(response.version(), "HTTP/1.1");
        assert_eq!(response.status_code(), "200");
        assert_eq!(response.status_text(), "OK");
        assert_eq!(response.headers_string(), "Content-type: text/html\n");
        assert_eq!(response.body(), "");
    }

    #[test]
    fn test_new_custom_status_code_and_headers() {
        // TC02: 自定义状态码和 headers
        let mut custom_headers = HashMap::new();
        custom_headers.insert("Server", "TestServer");

        let response = HttpResponse::new(
            "404",
            Some(custom_headers),
            Some("Page not found".to_string()),
        );

        assert_eq!(response.status_code(), "404");
        assert_eq!(response.status_text(), "Not Found"); // 注意这里应该是 "Not Found"
        assert_eq!(response.headers_string(), "Server: TestServer\n");
        assert_eq!(response.body(), "Page not found");
    }

    #[test]
    fn test_invalid_status_code_defaults_to_not_found() {
        // TC03: 非法状态码
        let response = HttpResponse::new("999", None, None);
        assert_eq!(response.status_text(), "Not Found");
    }

    #[test]
    fn test_default_content_type_header_when_none_provided() {
        // TC04: headers 为 None 应该自动加上 Content-Type
        let response = HttpResponse::new("500", None, None);
        assert_eq!(response.headers_string(), "Content-type: text/html\n");
    }

    #[test]
    fn test_preserve_user_defined_headers() {
        // TC05: 用户提供 headers 则不应覆盖
        let mut user_headers = HashMap::new();
        user_headers.insert("X-Custom", "value");

        let response = HttpResponse::new("201", Some(user_headers), None);
        assert_eq!(response.headers_string(), "X-Custom: value\n");
    }

    #[test]
    fn test_body_set_correctly() {
        // TC06: 设置 body 成功
        let response = HttpResponse::new("200", None, Some("Hello World!".to_string()));
        assert_eq!(response.body(), "Hello World!");
    }

    #[test]
    fn test_empty_body_returns_empty_string() {
        // TC07: body 为空时返回 ""
        let response = HttpResponse::new("200", None, None);
        assert_eq!(response.body(), "");
    }

    #[test]
    fn test_send_writes_formatted_response() {
        // 测试 send 方法是否能正确写入 writer
        let mut buffer: Vec<u8> = Vec::new();
        let response = HttpResponse::new("200", None, Some("OK Body".to_string()));

        let result = response.send(&mut buffer);
        assert!(result.is_ok());

        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("HTTP/1.1 200 OK"));
        assert!(output.contains("Content-type: text/html"));
        assert!(output.contains("OK Body"));
    }
}
