mod support;

use gateway_plugin_sdk::{ErrorCode, Message, PluginFault, Stage};
use serde_json::{Value, json};

async fn send(endpoint: &str, body: &[u8], expected: Option<Value>, status: u16) -> String {
    let mut output = String::new();
    let params = json!({
        "request_id": "example",
        "settings_sources": null,
        "client_key_id": "demo",
        "account_group_ids": [],
        "mount": "request",
        "operation": "generate",
        "protocol": "openai",
        "endpoint": endpoint,
        "transport": "http_sse",
        "account_relation": "unknown",
        "headers": [],
    });
    let frame = support::invoke(
        "middleware.handle",
        Stage::Request,
        params,
        body.to_vec(),
        |params, payload| {
            let downstream = if let Some(document) = &expected {
                assert_eq!(params["body"], "replace");
                let next: Value = serde_json::from_slice(&payload).unwrap();
                assert_eq!(&next, document);
                next
            } else {
                assert_eq!(params["body"], "preserve");
                assert!(payload.is_empty());
                serde_json::from_slice(body).unwrap_or_default()
            };
            output = downstream["input"].as_str().unwrap_or_default().to_owned();
            if status == 0 {
                return Err(PluginFault::new(ErrorCode::Cancelled, "cancelled"));
            }
            Ok(json!({
                "response": "downstream",
                "protocol": "openai",
                "status": status,
                "headers": [],
            }))
        },
    )
    .await;
    if status == 0 {
        assert!(
            matches!(frame.message,Message::Error{error,..} if error.code==ErrorCode::Cancelled)
        );
    } else {
        let Message::Result { result, .. } = frame.message else {
            panic!("应返回下游响应")
        };
        // SDK 用响应句柄加增量表示透传，未发送 status 即保留下游状态。
        assert_eq!(result["response"], "downstream");
        assert!(result.get("status").is_none());
    }
    output
}

#[tokio::test]
async fn replay() {
    let mut samples = json!({});
    for (id, marked, status) in [
        ("marked", true, 200),
        ("pass", false, 200),
        ("error", true, 503),
    ] {
        let input = "hello 插件";
        let mut body = json!({"input":input,"metadata":{"project":"demo"},"extra":{"number":42}});
        if marked {
            body["metadata"]["example_uppercase"] = json!("true");
        }
        let expected = marked.then(
            || json!({"input":"HELLO 插件","metadata":{"project":"demo"},"extra":{"number":42}}),
        );
        let output = send(
            "responses",
            &serde_json::to_vec_pretty(&body).unwrap(),
            expected,
            status,
        )
        .await;
        assert_eq!(output, if marked { "HELLO 插件" } else { input });
        samples[id] = json!({
            "input": input,
            "output": output,
            "status": format!("HTTP {status}"),
            "detail": "1 次 next",
        });
    }
    support::export(samples);
}

#[tokio::test]
async fn unrelated_bodies_are_preserved() {
    for (endpoint, body) in [
        (
            "responses",
            r#" { "input": "hello", "metadata":{"example_uppercase":true} } "#,
        ),
        (
            "responses",
            r#"{"input":[],"metadata":{"example_uppercase":"true"}}"#,
        ),
        ("responses", "non-json"),
        (
            "chat_completions",
            r#"{"input":"hello","metadata":{"example_uppercase":"true"}}"#,
        ),
    ] {
        send(endpoint, body.as_bytes(), None, 200).await;
    }
}

#[tokio::test]
async fn cancellation_propagates_without_retry() {
    send(
        "responses",
        br#"{"input":"hi","metadata":{"example_uppercase":"true"}}"#,
        Some(json!({"input":"HI"})),
        0,
    )
    .await;
}
