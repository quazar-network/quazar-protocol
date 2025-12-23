use libp2p::{
    noise, yamux,
    SwarmBuilder,
    Swarm,
    PeerId, Transport,
};
use libp2p::futures::StreamExt;
use libp2p::identity::Keypair;
// use std::time::Duration; // Unused for now
use anyhow::Result;
use tracing::{info, debug};
// use tokio::sync::mpsc; // Unused for now

pub mod behaviour;
use behaviour::NodeBehaviour;

pub struct NetworkService {
    swarm: Swarm<NodeBehaviour>,
}

impl NetworkService {
    pub async fn new() -> Result<Self> {
        let local_key = Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(local_key.public());
        info!("Local Peer ID: {}", local_peer_id);

        let behaviour = NodeBehaviour::new(&local_key, local_peer_id)
            .map_err(|e| anyhow::anyhow!(e))?;

        // Standard TCP transport with Noise encryption and Yamux multiplexing
        let transport = libp2p::tcp::tokio::Transport::new(libp2p::tcp::Config::default().nodelay(true))
            .upgrade(libp2p::core::upgrade::Version::V1)
            .authenticate(noise::Config::new(&local_key)?)
            .multiplex(yamux::Config::default())
            .boxed();

        let swarm = SwarmBuilder::with_existing_identity(local_key.clone())
            .with_tokio()
            .with_other_transport(|_| transport)
            .expect("Valid transport")
            .with_behaviour(|_| behaviour)
            .expect("Valid behaviour")
            .build();

        Ok(Self { swarm })
    }

    pub async fn run(mut self) {
        info!("Network Service Started");
        loop {
            tokio::select! {
                event = self.swarm.select_next_some() => {
                    debug!("Swarm event: {:?}", event);
                }
            }
        }
    }
}
