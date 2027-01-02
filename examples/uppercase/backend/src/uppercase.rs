use gateway_plugin_sdk::{
    PluginFault,
    client::{MiddlewareResponse, RequestCall},
};
use serde_json::Value;

const MARKER: &str = "example_uppercase";

pub async fn handle(mut call: RequestCall) -> Result<MiddlewareResponse, PluginFault> {
    let request = &mut call.request;
    if request.head.protocol == "openai"
        && request.head.endpoint == "responses"
        && let Some(body) = rewrite(&request.body)
    {
        request.replace_body(body);
    }
    // 未调用 replace_body 时，next 让宿主继续使用原始字节。
    call.next.run(call.request).await
}

fn rewrite(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut document = serde_json::from_slice::<Value>(bytes).ok()?;
    let metadata = document.get_mut("metadata")?.as_object_mut()?;
    if metadata.get(MARKER)?.as_str()? != "true" {
        return None;
    }
    metadata.remove(MARKER);
    if metadata.is_empty() {
        document.as_object_mut()?.remove("metadata");
    }
    let input = document.get_mut("input")?;
    *input = Value::String(input.as_str()?.to_uppercase());
    serde_json::to_vec(&document).ok()
}
