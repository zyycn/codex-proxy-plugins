mod support;

use gateway_plugin_sdk::Stage;
use serde_json::{Value, json};

fn account(id: &str, load: u32, weight: u16, pinned: bool) -> Value {
    json!({
        "account_id": id,
        "role": if pinned { "pinned" } else { "ordinary" },
        "session_bound": pinned,
        "available": load < 10,
        "maximum_concurrency": 10,
        "in_flight": load,
        "weight": weight,
    })
}

async fn schedule(accounts: &[Value]) -> Value {
    let params = json!({
        "request_id": "example",
        "attempt_index": 1,
        "provider": "openai",
        "model": "demo",
        "candidates": accounts,
    });
    let (decision, body) =
        support::invoke("policy.schedule_account", Stage::Scheduling, params, vec![]).await;
    assert!(body.is_empty());
    decision
}

#[tokio::test]
async fn replay() {
    let mut samples = json!({});
    for (id, loads, pinned, expected) in [
        ("load", [8, 2, 5], false, Some("Studio")),
        ("pinned", [8, 2, 5], true, Some("Atlas")),
        ("busy", [10, 2, 5], true, None),
        ("full", [10, 10, 10], false, None),
    ] {
        let accounts = [
            account("Atlas", loads[0], 100, pinned),
            account("Studio", loads[1], 100, false),
            account("Lab", loads[2], 200, false),
        ];
        let result = schedule(&accounts).await;
        match expected {
            Some(id) => assert_eq!(result, json!({"decision":"pick","account_id":id})),
            None => assert_eq!(result, json!({"decision":"delegate","rules":[]})),
        }
        let rows: Vec<_> = accounts
            .iter()
            .map(|item| {
                json!({
                    "name": item["account_id"],
                    "load": item["in_flight"],
                    "capacity": item["maximum_concurrency"],
                    "weight": item["weight"],
                    "available": item["available"],
                    "pinned": item["role"] == "pinned",
                })
            })
            .collect();
        let available = accounts.iter().filter(|a| a["available"] == true).count();
        samples[id] = json!({
            "rows": rows,
            "input": format!("{} 个候选", rows.len()),
            "output": result["account_id"].as_str().unwrap_or("交回宿主"),
            "status": result["decision"],
            "detail": format!("{available} 个可用"),
        });
    }
    support::export(samples);
}

#[tokio::test]
async fn empty_pool_and_ties_are_deterministic() {
    assert_eq!(
        schedule(&[]).await,
        json!({"decision":"delegate","rules":[]})
    );
    let mut pool = [
        account("c", 1, 100, false),
        account("b", 1, 200, false),
        account("a", 1, 200, false),
        account("busy", 10, 500, false),
    ];
    for _ in 0..pool.len() {
        pool.rotate_left(1);
        assert_eq!(schedule(&pool).await["account_id"], "a");
    }
    let mut paused = account("paused", 0, 300, false);
    paused["available"] = json!(false);
    assert_eq!(
        schedule(&[paused, account("free", 4, 100, false)]).await["account_id"],
        "free"
    );
}
