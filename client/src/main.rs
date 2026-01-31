//! Minimal reproducible example for Engine.IO WebTransport issue
//! https://github.com/zishang520/socket.io/issues/133
//!
//! This client connects to a Socket.IO server's WebTransport endpoint and
//! demonstrates that Engine.IO packets are sent as HTTP/3 capsules instead
//! of on proper WebTransport bidirectional streams.

use std::time::Duration;
use wtransport::{ClientConfig, Endpoint};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    println!("===========================================");
    println!("Socket.IO WebTransport Client Test");
    println!("===========================================");

    let config = ClientConfig::builder()
        .with_bind_default()
        .with_no_cert_validation() // Accept self-signed certs
        .build();

    let endpoint = Endpoint::client(config)?;

    println!("Connecting to https://localhost:4433/socket.io/ ...");

    let connection = match tokio::time::timeout(
        Duration::from_secs(10),
        endpoint.connect("https://localhost:4433/socket.io/"),
    )
    .await
    {
        Ok(Ok(conn)) => {
            println!("Connected! WebTransport session established.");
            conn
        }
        Ok(Err(e)) => {
            println!("Connection failed: {}", e);
            return Err(e.into());
        }
        Err(_) => {
            println!("Connection timed out (10s)");
            return Ok(());
        }
    };

    println!();
    println!("--- Testing Stream Reception ---");
    println!("Waiting for server to open a bidirectional stream...");
    println!("(Engine.IO should send open packet on a WebTransport stream)");
    println!();

    // Try to accept a stream from the server
    // Per WebTransport spec, application data should come on streams, not capsules
    match tokio::time::timeout(Duration::from_secs(15), connection.accept_bi()).await {
        Ok(Ok((mut send, mut recv))) => {
            println!("Stream accepted from server!");

            let mut buf = vec![0u8; 4096];
            match tokio::time::timeout(Duration::from_secs(5), recv.read(&mut buf)).await {
                Ok(Ok(Some(n))) => {
                    let data = &buf[..n];
                    println!("Received {} bytes on stream:", n);
                    println!("  Hex: {:02x?}", data);
                    if let Ok(s) = std::str::from_utf8(data) {
                        println!("  UTF-8: {}", s);
                    }

                    // Send pong if it's a ping
                    if data.starts_with(b"2") {
                        println!("Responding to ping with pong...");
                        send.write_all(b"3").await?;
                    }
                }
                Ok(Ok(None)) => println!("Stream closed by server (no data)"),
                Ok(Err(e)) => println!("Read error: {}", e),
                Err(_) => println!("Read timed out (5s)"),
            }
        }
        Ok(Err(e)) => {
            println!("Failed to accept stream: {}", e);
        }
        Err(_) => {
            println!("TIMEOUT: No stream received from server after 15 seconds.");
            println!();
            println!("This indicates the server is NOT opening WebTransport streams.");
            println!("Check server logs - Engine.IO packets are likely being sent as");
            println!("HTTP/3 DATA capsules on the CONNECT request stream instead.");
        }
    }

    println!();
    println!("--- Testing Client-Initiated Stream ---");
    println!("Opening a bidirectional stream from client...");

    match tokio::time::timeout(Duration::from_secs(5), connection.open_bi()).await {
        Ok(Ok(opening)) => match tokio::time::timeout(Duration::from_secs(5), opening).await {
            Ok(Ok((mut send, mut recv))) => {
                println!("Stream opened! Sending Engine.IO ping...");

                // Send Engine.IO ping packet
                send.write_all(b"2probe").await?;
                println!("Sent: 2probe");

                let mut buf = vec![0u8; 1024];
                match tokio::time::timeout(Duration::from_secs(5), recv.read(&mut buf)).await {
                    Ok(Ok(Some(n))) => {
                        let response = &buf[..n];
                        println!("Received {} bytes:", n);
                        println!("  Hex: {:02x?}", response);
                        if let Ok(s) = std::str::from_utf8(response) {
                            println!("  UTF-8: {}", s);
                        }
                    }
                    Ok(Ok(None)) => println!("Stream closed by server"),
                    Ok(Err(e)) => println!("Read error: {}", e),
                    Err(_) => println!("Read timed out (5s) - server may not be reading streams"),
                }
            }
            Ok(Err(e)) => println!("Stream open error: {}", e),
            Err(_) => println!("Stream open timed out"),
        },
        Ok(Err(e)) => println!("Failed to initiate stream: {}", e),
        Err(_) => println!("Stream opening timed out"),
    }

    // Keep connection alive briefly to see any late responses
    println!();
    println!("Waiting 5 more seconds for any late responses...");
    tokio::time::sleep(Duration::from_secs(5)).await;

    println!();
    println!("===========================================");
    println!("Test complete.");
    println!("===========================================");

    Ok(())
}
