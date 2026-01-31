// Minimal reproducible example for Engine.IO WebTransport issue
// https://github.com/zishang520/socket.io/issues/133
package main

import (
	"crypto/tls"
	"log"
	"net/http"
	"time"

	"github.com/quic-go/quic-go"
	"github.com/quic-go/quic-go/http3"
	"github.com/quic-go/webtransport-go"
	"github.com/zishang520/socket.io/servers/engine/v3"
	"github.com/zishang520/socket.io/servers/socket/v3"
	"github.com/zishang520/socket.io/v3/pkg/types"
)

func main() {
	// Create Socket.IO server with WebTransport enabled
	opts := socket.DefaultServerOptions()
	opts.SetTransports(types.NewSet(engine.Polling, engine.WebSocket, engine.WebTransport))
	opts.SetPingInterval(10 * time.Second)
	opts.SetPingTimeout(5 * time.Second)
	io := socket.NewServer(nil, opts)

	io.On("connection", func(clients ...any) {
		client := clients[0].(*socket.Socket)
		log.Printf("Client connected: %s", client.Id())

		client.On("disconnect", func(args ...any) {
			log.Printf("Client disconnected: %s", client.Id())
		})
	})

	// Get the HTTP handler (this initializes the engine)
	socketHandler := io.ServeHandler(nil)

	// Load TLS certificates
	cert, err := tls.LoadX509KeyPair("certs/cert.pem", "certs/key.pem")
	if err != nil {
		log.Fatalf("Failed to load TLS certs: %v", err)
	}
	tlsConfig := &tls.Config{
		Certificates: []tls.Certificate{cert},
		NextProtos:   []string{"h3"}, // HTTP/3 for WebTransport
	}

	// Create WebTransport server
	wtServer := &webtransport.Server{
		CheckOrigin: func(r *http.Request) bool { return true },
	}

	// HTTP handler that routes WebTransport CONNECT requests
	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		log.Printf("Request: %s %s (Proto: %s)", r.Method, r.URL.Path, r.Proto)

		if r.Method == http.MethodConnect && r.Proto == "webtransport" {
			log.Printf("WebTransport CONNECT request for: %s", r.URL.Path)
			ctx := types.NewHttpContext(w, r)
			if engServer, ok := io.Engine().(engine.Server); ok {
				engServer.OnWebTransportSession(ctx, wtServer)
			} else {
				log.Printf("Failed to get engine.Server")
				http.Error(w, "WebTransport not available", http.StatusInternalServerError)
			}
			return
		}

		// Fall back to Socket.IO HTTP handler for polling/websocket
		socketHandler.ServeHTTP(w, r)
	})

	wtServer.H3 = &http3.Server{
		Addr:      ":4433",
		TLSConfig: tlsConfig,
		Handler:   handler,
		QUICConfig: &quic.Config{
			MaxIdleTimeout:        30 * time.Second,
			MaxIncomingStreams:    100,
			MaxIncomingUniStreams: 100,
			EnableDatagrams:       true,
		},
	}
	webtransport.ConfigureHTTP3Server(wtServer.H3)

	log.Println("===========================================")
	log.Println("Socket.IO WebTransport Server")
	log.Println("===========================================")
	log.Println("Listening on https://localhost:4433")
	log.Println("WebTransport endpoint: /socket.io/")
	log.Println("===========================================")

	if err := wtServer.ListenAndServeTLS("certs/cert.pem", "certs/key.pem"); err != nil {
		log.Fatalf("Server error: %v", err)
	}
}
