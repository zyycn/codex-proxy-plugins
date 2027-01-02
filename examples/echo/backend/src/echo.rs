use gateway_plugin_sdk::{
    ErrorCode, PluginFault,
    call::management::{
        ManagementPage, ManagementRegistration, ManagementRequest, ManagementResource,
        ManagementResponse, ManagementRoute,
    },
    client::{TypedCall, TypedReply},
};
use serde::{Deserialize, Serialize};
use serde_json::json;

const PATH: &str = "api/echo";
const JSON: &str = "application/json";

pub fn registration() -> ManagementRegistration {
    ManagementRegistration {
        pages: vec![ManagementPage {
            id: "echo".to_owned(),
            title: "管理页回显".to_owned(),
            description: Some("通过宿主桥发送文本，查看管理接口的回复".to_owned()),
            entry: "web/index.html".to_owned(),
            icon: None,
        }],
        resources: ["web/index.html", "web/app.js", "web/app.css"]
            .into_iter()
            .map(|path| ManagementResource {
                path: path.to_owned(),
                public: path == "web/app.css",
            })
            .collect(),
        routes: vec![ManagementRoute {
            method: "POST".to_owned(),
            path: PATH.to_owned(),
            request_content_types: vec![JSON.to_owned()],
            response_content_types: vec![JSON.to_owned()],
        }],
        callbacks: Vec::new(),
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Echo {
    message: String,
}

pub async fn handle(
    call: TypedCall<ManagementRequest>,
) -> Result<TypedReply<ManagementResponse>, PluginFault> {
    match decode(&call.request, &call.payload) {
        Ok(echo) => reply(200, &echo),
        Err(message) => reply(400, &json!({ "error": { "message": message } })),
    }
}

fn decode(request: &ManagementRequest, payload: &[u8]) -> Result<Echo, &'static str> {
    if request.method != "POST" || request.path != PATH || !request.query.is_empty() {
        return Err("仅支持不带查询参数的 POST api/echo");
    }
    let is_json = request
        .content_type
        .as_deref()
        .and_then(|value| value.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case(JSON));
    if !is_json {
        return Err("此接口需要 application/json 内容类型");
    }

    // Serde 也能按字段顺序从数组解码结构体，此接口只接受对象。
    if !payload.trim_ascii_start().starts_with(b"{") {
        return Err("请求正文须为 JSON 对象");
    }
    let echo: Echo =
        serde_json::from_slice(payload).map_err(|_| "请提交仅含 message 字符串的 JSON 对象")?;
    if !(1..=4096).contains(&echo.message.len()) || echo.message.chars().any(char::is_control) {
        return Err("文本须为 1–4096 个 UTF-8 字节，且不含控制字符");
    }
    Ok(echo)
}

fn reply(
    status: u16,
    body: &impl Serialize,
) -> Result<TypedReply<ManagementResponse>, PluginFault> {
    let payload = serde_json::to_vec(body)
        .map_err(|_| PluginFault::new(ErrorCode::Fault, "管理接口响应编码失败"))?;
    Ok(TypedReply::new(ManagementResponse {
        status,
        content_type: JSON.to_owned(),
        headers: Vec::new(),
    })
    .with_payload(payload))
}
