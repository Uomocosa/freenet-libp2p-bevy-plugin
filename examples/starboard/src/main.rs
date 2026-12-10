mod args;

use clap::Parser;
use freenet_libp2p_bevy_plugin::freenet_node;
use freenet_libp2p_bevy_plugin::vocabulary;

#[tokio::main]
async fn main() -> bevy::app::AppExit {
    let args = args::Args::parse();
    args::Args::init_tracing();
    let node = match freenet_node::EmbeddedNode::try_from_node_dir_and_gateway(
        args.freenet_node_dir.clone(),
        None,
    )
    .await
    {
        Ok(node) => node,
        Err(error) => {
            tracing::error!(target: "freenet", error = %error, "failed to start embedded freenet node");
            return bevy::app::AppExit::error();
        }
    };
    let ws_port = node.websocket_port;
    let game = args.token.clone().map_or_else(
        || freenet_libp2p_bevy_plugin::game_id!(),
        vocabulary::GameId::from,
    );
    args.run_starboard(ws_port, &game)
}
