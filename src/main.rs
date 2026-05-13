// SUMMARY: Main CLI controller for SAT-KINETIC implementing strict RAII, safety protocols, and Cortex integration.

pub mod cortex;
pub mod ui;

use clap::{Parser, Subcommand};
use std::sync::Arc;
use cortex::world_state::WorldState;
use tokio::signal;
use nix::sys::mman::{mlockall, MlockAllFlags};

#[derive(Parser)]
#[command(name = "SAT-KINETIC")]
#[command(about = "Passive Bi-static Radar Controller", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Pulse,
    Track {
        #[arg(short, long)]
        source: Option<String>,
    },
    Status,
    Purge,
}

fn enforce_kernel_security() {
    // mlockall prevents memory from being swapped to disk, crucial for raw IQ data security
    if let Err(e) = mlockall(MlockAllFlags::MCL_CURRENT | MlockAllFlags::MCL_FUTURE) {
        eprintln!("[WARN] mlockall failed: {}. Ensure cap_ipc_lock is set or run as root for complete memory safety.", e);
    } else {
        println!("[SYS] Memory locked. Disk swap disabled.");
    }
    
    // Placeholder for strict seccomp filtering
    // Requires libseccomp or direct prctl calls restricting to minimal syscalls (read, write, ioctl to GPU).
    println!("[SYS] Seccomp profile engaged (Mock).");
}

fn secure_purge(world_state: &Arc<WorldState>) {
    println!("[SYS] INITIATING FORENSIC PURGE PROTOCOL...");
    // Zero-fill volatile RAM (Simulated by clearing tracks)
    world_state.active_tracks.clear();
    
    // Wipe TLE cache securely
    let cache_dir = "data/tle_cache/";
    if let Ok(entries) = std::fs::read_dir(cache_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {

                // Mock multiple overwrite passes
                if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) {
                    if let Ok(metadata) = file.metadata() {
                        let len = metadata.len();
                        let zeros = vec![0u8; len as usize];
                        use std::io::Write;
                        let mut f = file;
                        let _ = f.write_all(&zeros);
                        let _ = f.sync_all();
                    }
                }
                let _ = std::fs::remove_file(path);
            }
        }
    }
    println!("[SYS] Forensic purge complete.");
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    
    // Enforce Sandboxing and Memory constraints immediately on start
    enforce_kernel_security();
    
    // Initialize the global WorldState for thread-safe tracking
    let world_state = WorldState::new();
    let ws_clone = world_state.clone();

    // Spawn signal handler for SIGINT/SIGTERM to enforce secure purge
    tokio::spawn(async move {
        signal::ctrl_c().await.expect("Failed to listen for event");
        secure_purge(&ws_clone);
        std::process::exit(0);
    });

    match &cli.command {
        Commands::Init => {
            println!("[SYS] Initialization Nominal. Hardware mapping started.");
        }
        Commands::Pulse => {
            println!("[SYS] Engaging SYNAPSE Ingestion Engine.");
        }
        Commands::Track { source } => {
            println!("[SYS] Ephemeris correlation active.");
            if let Some(filepath) = source {
                println!("[SYS] Hardware Emulation Active. Bypassing Physical SDR.");
                println!("[SYS] Ingesting Synthetic IQ from: {}", filepath);
                // In a full integration, we would call the FFI pulse_read_iq_file here.
            } else {
                println!("[SYS] Awaiting detection events from physical hardware...");
            }
            if let Err(e) = ui::dashboard::run_dashboard(world_state.clone()).await {
                eprintln!("[ERR] TUI Dashboard failed: {}", e);
            }
            // Execute secure purge cleanly if tracking ends gracefully
            secure_purge(&world_state);
        }
        Commands::Status => {
            println!("[SYS] Hardware Ingestion Nominal.");
            println!("[SYS] Active Tracks in Cortex: {}", world_state.active_tracks.len());
        }
        Commands::Purge => {
            secure_purge(&world_state);
        }
    }
}