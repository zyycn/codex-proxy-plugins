mod scheduler;

use gateway_plugin_sdk::{
    Manifest,
    client::{PluginBuilder, PluginSession, SessionConfig, SessionError},
};

const MANIFEST: &[u8] = include_bytes!("../../plugin.json");

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = Manifest::from_author_slice(MANIFEST)?;
    let plugin = PluginBuilder::from_json(MANIFEST)?
        .on(
            gateway_plugin_sdk::client::methods::SCHEDULE_ACCOUNT,
            scheduler::handle,
        )?
        .build()?;
    let session = PluginSession::accept(
        tokio::io::stdin(),
        tokio::io::stdout(),
        SessionConfig::default(),
    )
    .await?;
    let handshake = session.handshake();
    if handshake.plugin_id != manifest.plugin_id()?
        || handshake.contributes != manifest.contributes
        || !handshake
            .configuration
            .as_object()
            .is_some_and(serde_json::Map::is_empty)
    {
        return Err(SessionError::Handshake.into());
    }
    session.run(plugin).await?;
    Ok(())
}
