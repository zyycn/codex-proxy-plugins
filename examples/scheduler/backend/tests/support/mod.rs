//! 运行当前工程编译出的二进制，只模拟宿主一侧的协议。
use gateway_plugin_sdk::{
    CallContext, Frame, Handshake, Manifest, Message, PROTOCOL_VERSION, ResolvedCallBudgets, Stage,
    client::{read_frame, write_frame},
};
use serde_json::{Value, json};
use std::{process::Stdio, time::Duration};
use tokio::process::Command;

pub async fn invoke(
    method: &str,
    stage: Stage,
    params: Value,
    payload: Vec<u8>,
) -> (Value, Vec<u8>) {
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cpr-example-scheduler"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut tx = child.stdin.take().unwrap();
        let mut rx = child.stdout.take().unwrap();
        let manifest = Manifest::from_author_slice(include_bytes!("../../../plugin.json")).unwrap();
        let handshake = Handshake {
            protocol_version: PROTOCOL_VERSION,
            artifact_sha256: "a".repeat(64),
            plugin_id: manifest.plugin_id().unwrap(),
            instance_id: "test".into(),
            generation: 1,
            incarnation: "session".into(),
            configuration: json!({}),
            contributes: manifest.contributes,
        };
        write_frame(&mut tx, &Frame::control(Message::Hello { handshake }))
            .await
            .unwrap();
        let Message::Ready { call_budgets, .. } = read_frame(&mut rx).await.unwrap().message else {
            panic!("握手失败");
        };
        let budgets = ResolvedCallBudgets::resolve(&call_budgets).unwrap();
        let context = CallContext {
            request: None,
            call_id: 1,
            instance_id: "test".into(),
            generation: 1,
            incarnation: "session".into(),
            stage,
            timeout_ms: budgets.budget(stage).as_millis().try_into().unwrap(),
            resource_stream: false,
            resource_scope_id: "scope".into(),
            request_id: Some("example".into()),
            attempt_id: None,
            account_id: None,
            credential_revision: None,
        };
        write_frame(
            &mut tx,
            &Frame {
                message: Message::Call {
                    id: 1,
                    method: method.into(),
                    context,
                    params,
                },
                payload,
            },
        )
        .await
        .unwrap();
        let reply = read_frame(&mut rx).await.unwrap();
        let Message::Result { id: 1, result } = reply.message else {
            panic!("预期单次结果，不应有宿主回调");
        };
        (result, reply.payload)
    })
    .await
    .expect("插件会话超时")
}

// 仅由仓库工具指定导出位置，普通测试不写工作区。
pub fn export(samples: Value) {
    if let Some(path) = std::env::var_os("CPR_EXAMPLE_OUTPUT") {
        std::fs::write(path, serde_json::to_vec_pretty(&samples).unwrap()).unwrap();
    }
}
