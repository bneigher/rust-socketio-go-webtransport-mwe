# Socket.IO WebTransport Issue #133 - Minimal Reproduction

This repository contains a minimal reproducible example for [zishang520/socket.io#133](https://github.com/zishang520/socket.io/issues/133).

## Issue Summary

When using WebTransport as an Engine.IO transport, the Go library sends Engine.IO packets as HTTP/3 DATA capsules on the CONNECT request stream, rather than on WebTransport bidirectional streams. This breaks interoperability with Engine.IO clients that follow the WebTransport specification.

## What This Tests

This MWE uses a **proper Engine.IO client implementation** ([rust_engineio](https://github.com/bneigher/rust-socketio) with WebTransport support) - not just a raw WebTransport client. The client:

1. Opens a WebTransport session to the server
2. Opens a bidirectional stream (as expected by WebTransport spec)
3. Waits for the Engine.IO open packet on that stream
4. Would then speak the full Engine.IO protocol (ping/pong, messages, etc.)

## Prerequisites

- **Go 1.22+** - For the server
- **Rust 1.70+** - For the client
- **OpenSSL** - For generating certificates

## Quick Start

### 1. Generate TLS Certificates

```bash
make certs
```

### 2. Start the Server (Terminal 1)

```bash
make server
```

You should see:
```
Socket.IO WebTransport Server
Listening on https://localhost:4433
WebTransport endpoint: /socket.io/
```

### 3. Run the Client (Terminal 2)

```bash
make client
```

## Expected Behavior

The server should:
1. Accept the WebTransport CONNECT request
2. Open (or accept) a bidirectional stream
3. Send the Engine.IO open packet (`0{"sid":"...","upgrades":[],...}`) on that stream

The client should successfully connect and receive the handshake.

## Actual Behavior

The client times out or fails because the server sends the Engine.IO open packet as HTTP/3 DATA capsules on the CONNECT request stream, not on a WebTransport bidirectional stream.

```
TIMEOUT: No response from server after 20 seconds

The Engine.IO client is waiting for the open packet on a
WebTransport bidirectional stream, but the server appears
to be sending data elsewhere (likely as HTTP/3 capsules on
the CONNECT request stream).
```

## Environment

- `github.com/zishang520/socket.io/servers/engine/v3 v3.0.0-rc.11`
- `github.com/quic-go/webtransport-go v0.8.1`
- `github.com/quic-go/quic-go v0.48.2`
- Go 1.22+
- Rust client using [rust_engineio](https://github.com/bneigher/rust-socketio) with WebTransport transport

## Files

```
minimal-repro/
├── README.md
├── Makefile
├── generate-certs.sh
├── server/
│   ├── go.mod
│   ├── go.sum
│   └── main.go
└── client/
    ├── Cargo.toml          # Uses rust_engineio from git
    └── src/
        └── main.rs         # Proper Engine.IO client test
```

## References

- [WebTransport over HTTP/3 (RFC draft)](https://datatracker.ietf.org/doc/html/draft-ietf-webtrans-http3)
- [Capsule Protocol (RFC 9297)](https://datatracker.ietf.org/doc/html/rfc9297)
- [rust_engineio with WebTransport](https://github.com/bneigher/rust-socketio)
- [quic-go/webtransport-go](https://github.com/quic-go/webtransport-go)
