mod support;

use gateway_plugin_sdk::Stage;
use serde_json::{Value, json};

async fn post(data: Value) -> (u64, Value) {
    let params = json!({
        "method": "POST",
        "path": "api/echo",
        "query": "",
        "content_type": "application/json; charset=utf-8",
    });
    let (response, payload) = support::invoke(
        "management.handle",
        Stage::Management,
        params,
        serde_json::to_vec(&data).unwrap(),
    )
    .await;
    assert_eq!(response["content_type"], "application/json");
    (
        response["status"].as_u64().unwrap(),
        serde_json::from_slice(&payload).unwrap(),
    )
}

#[tokio::test]
async fn replay() {
    let mut samples = json!({});
    for (id, text, expected) in [
        ("hello", "你好，插件".to_owned(), 200),
        ("empty", String::new(), 400),
        ("limit", "你".repeat(1366), 400),
    ] {
        let (status, body) = post(json!({"message":text})).await;
        assert_eq!(status, expected);
        let output = if status == 200 {
            assert_eq!(body, json!({"message":text}));
            &body["message"]
        } else {
            assert!(body["error"]["message"].is_string());
            &body["error"]["message"]
        };
        let input = match id {
            "limit" => "「你」× 1,366",
            "empty" => "（空字符串）",
            _ => &text,
        };
        samples[id] = json!({
            "input": input,
            "output": output,
            "status": format!("HTTP {status}"),
            "detail": format!("{} B", text.len()),
        });
    }
    support::export(samples);
}

#[tokio::test]
async fn validates_the_encoded_size_and_preserves_spaces() {
    let limit = format!(" {}", "你".repeat(1365));
    let valid = json!({"message":limit});
    assert_eq!(post(valid.clone()).await, (200, valid));
    for data in [
        json!({"message":"a\nb"}),
        json!({"message":"ok","unknown":1}),
        json!(["ok"]),
        json!({"message":1}),
    ] {
        assert_eq!(post(data).await.0, 400);
    }
}

#[tokio::test]
#[ignore = "由 cpr-plugin dev 传入本地测试文本"]
async fn dev() {
    let text = std::env::var("CPR_PLUGIN_DEV_INPUT").unwrap();
    let input = json!({"message":text});
    let (status, body) = post(input.clone()).await;
    if text.chars().any(char::is_control) {
        assert_eq!(status, 400);
    } else {
        assert!(status == 200 && body == input);
    }
}
