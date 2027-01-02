use std::cmp::Reverse;

use gateway_plugin_sdk::{
    PluginFault,
    call::policy::{AccountScheduleDecision, AccountScheduleRequest, AccountScheduleRole},
    client::{TypedCall, TypedReply},
};

pub async fn handle(
    call: TypedCall<AccountScheduleRequest>,
) -> Result<TypedReply<AccountScheduleDecision>, PluginFault> {
    let candidates = &call.request.candidates;
    // 续接等请求可能已经固定账号。必须先确定归属，再过滤即时可用性。
    let selected = match candidates
        .iter()
        .find(|item| item.role == AccountScheduleRole::Pinned)
    {
        Some(owner) => owner.available.then_some(owner),
        None => candidates
            .iter()
            .filter(|item| item.available)
            .min_by_key(|item| (item.in_flight, Reverse(item.weight), &item.account_id)),
    };
    let decision = match selected {
        Some(item) => AccountScheduleDecision::Pick {
            account_id: item.account_id.clone(),
        },
        None => AccountScheduleDecision::Delegate { rules: vec![] },
    };
    Ok(TypedReply::new(decision))
}
