plugin_toolkit::instrument::bootstrap!();

use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("agents", plugin_toolkit::plugin_version!())
        .agents(agents::registration::registration()?)
        .serve()
}
