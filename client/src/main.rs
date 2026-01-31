//! Minimal reproducible example for Engine.IO WebTransport issue
//! https://github.com/zishang520/socket.io/issues/133
//!
//! This client uses a proper Engine.IO implementation over WebTransport
//! to demonstrate that the Go server sends packets as HTTP/3 capsules
//! instead of on WebTransport bidirectional streams.

use rust_engineio::asynchronous::ClientBuilder;
use std::time::Duration;
use url::Url;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    println!("===========================================");
    println!("Engine.IO WebTransport Client Test");
    println!("===========================================");
    println!();
    println!("This test uses a proper Engine.IO client implementation");
    println!("(rust_engineio with WebTransport transport) to connect");
    println!("to a Go Socket.IO server.");
    println!();

    let url = Url::parse("https://localhost:4433/socket.io/")?;
    println!("Connecting to: {}", url);
    println!();

    // Build Engine.IO client with WebTransport transport
    // This will:
    // 1. Open a WebTransport session
    // 2. Open a bidirectional stream
    // 3. Wait for the Engine.IO open packet on that stream
    println!("Building Engine.IO client with WebTransport transport...");
    
    let result = tokio::time::timeout(
        Duration::from_secs(20),
        ClientBuilder::new(url).build_webtransport()
    ).await;

    match result {
        Ok(Ok(client)) => {
            println!();
            println!("SUCCESS: Connected via WebTransport!");
            println!("Client: {:?}", client);
            
            // Keep alive briefly
            tokio::time::sleep(Duration::from_secs(2)).await;
            println!("Test passed!");
        }
        Ok(Err(e)) => {
            println!();
            println!("FAILED: Engine.IO connection error");
            println!("Error: {:?}", e);
            println!();
            println!("This likely means the server is not sending the Engine.IO");
            println!("open packet on a WebTransport stream as expected.");
            println!();
            println!("The rust_engineio client opens a bidirectional stream and");
            println!("waits for data on that stream. If the server sends data as");
            println!("HTTP/3 capsules on the CONNECT stream instead, the client");
            println!("will timeout waiting for the handshake packet.");
        }
        Err(_) => {
            println!();
            println!("TIMEOUT: No response from server after 20 seconds");
            println!();
            println!("The Engine.IO client is waiting for the open packet on a");
            println!("WebTransport bidirectional stream, but the server appears");
            println!("to be sending data elsewhere (likely as HTTP/3 capsules on");
            println!("the CONNECT request stream).");
        }
    }

    println!();
    println!("===========================================");
    println!("Test complete.");
    println!("===========================================");

    Ok(())
}
