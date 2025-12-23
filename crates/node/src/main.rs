use clap::Parser;
use tracing::info;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    config: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

use sysinfo::System;

    let _args = Args::parse();
    info!("Starting Quazar Node...");

    // Hardware Detection
    let mut sys = System::new_all();
    sys.refresh_all();

    info!("System Name:      {:?}", System::name());
    info!("System Kernel:    {:?}", System::kernel_version());
    info!("System OS ver:    {:?}", System::os_version());
    info!("System Hostname:  {:?}", System::host_name());

    info!("NB CPUs: {}", sys.cpus().len());
    info!("Total RAM: {} MB", sys.total_memory() / 1024 / 1024);
    info!("Used RAM:  {} MB", sys.used_memory() / 1024 / 1024);

    // GPU Detection
    compute::log_gpu_info().await;

    // Database Integration
    let store = storage::Storage::new("./data/db")?;
    
    // P2P Network Integration
    let network = network::NetworkService::new().await?;
    tokio::spawn(async move {
        network.run().await;
    });

    // Consensus Engine
    let consensus = consensus::ConsensusService::new(store.clone()).await?;
    tokio::spawn(async move {
        consensus.run().await;
    });

    // Keep the node running
    info!("Node running... Press Ctrl+C to stop");
    tokio::signal::ctrl_c().await?;
    info!("Shutting down...");

    Ok(())
}
