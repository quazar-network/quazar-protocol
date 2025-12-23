use libp2p::{
    gossipsub,
    kad::{store::MemoryStore, Behaviour as KadBehaviour},
    swarm::NetworkBehaviour,
};
use libp2p::identity::Keypair;

#[derive(NetworkBehaviour)]
pub struct NodeBehaviour {
    pub gossipsub: gossipsub::Behaviour,
    pub kademlia: KadBehaviour<MemoryStore>,
}

impl NodeBehaviour {
    pub fn new(key: &Keypair, peer_id: libp2p::PeerId) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        // Gossipsub
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .heartbeat_interval(std::time::Duration::from_secs(1)) // Fast heartbeat for quicker propagation
            .validation_mode(gossipsub::ValidationMode::Strict)
            .build()
            .map_err(|msg| std::io::Error::new(std::io::ErrorKind::Other, msg))?;

        let gossipsub = gossipsub::Behaviour::new(
            gossipsub::MessageAuthenticity::Signed(key.clone()),
            gossipsub_config,
        )?;

        // Kademlia
        let store = MemoryStore::new(peer_id);
        let kademlia = KadBehaviour::new(peer_id, store);

        Ok(Self {
            gossipsub,
            kademlia,
        })
    }
}
