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
    mut next: impl FnMut(Value, Vec<u8>) -> Result<Value, gateway_plugin_sdk::PluginFault>,
) -> Frame {
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cpr-example-uppercase"))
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
        write_frame(
            &mut tx,
            &Frame::control(Message::Credit {
                id: 1,
                bytes: 1024 * 1024,
                frames: 16,
            }),
        )
        .await
        .unwrap();
        let mut calls = 0;
        loop {
            let frame = read_frame(&mut rx).await.unwrap();
            match frame.message {
                Message::Callback {
                    id,
                    parent_id: 1,
                    method,
                    params,
                } => {
                    assert_eq!(method, "host.middleware.next");
                    calls += 1;
                    assert_eq!(calls, 1);
                    let reply = match next(params, frame.payload) {
                        Ok(result) => Message::Result { id, result },
                        Err(error) => Message::Error { id, error },
                    };
                    write_frame(&mut tx, &Frame::control(reply)).await.unwrap();
                }
                Message::Suspend { id: 1, .. } | Message::CallbackConsumed { parent_id: 1, .. } => {
                }
                Message::Resume { id: 1, epoch } => {
                    write_frame(&mut tx, &Frame::control(Message::Resumed { id: 1, epoch }))
                        .await
                        .unwrap()
                }
                Message::Result { id: 1, .. } | Message::Error { id: 1, .. } => {
                    assert_eq!(calls, 1);
                    if matches!(frame.message, Message::Result { .. }) {
                        assert!(matches!(
                            read_frame(&mut rx).await.unwrap().message,
                            Message::End { id: 1, .. }
                        ));
                    }
                    break frame;
                }
                _ => panic!("非预期的中间件响应"),
            }
        }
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
