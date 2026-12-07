"""A local server that logs every connection and every request, and answers with a 1x1 PNG.

RFC-064 §9e.7: the proof that nothing reaches the network is that this log stays empty. It listens
on 127.0.0.1 only. Every accepted connection is logged, because an `https:` image sends a TLS hello
this server cannot read: that is still a request that left the page, and an HTTP-only log would
miss it.

    python3 log_server.py PORT_FILE LOG_FILE

It writes its port to PORT_FILE once it listens, and appends one line per connection to LOG_FILE:
`connection first-bytes=<what arrived>`.
"""
import socketserver
import sys

PNG = bytes.fromhex(
    "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489"
    "0000000d49444154789c6360f8cf00000301010018dd8db00000000049454e44ae426082"
)


class Handler(socketserver.BaseRequestHandler):
    def handle(self):
        self.request.settimeout(2)
        try:
            first = self.request.recv(512)
        except OSError:
            first = b""
        with open(LOG, "a", encoding="utf-8") as log:
            line = first.split(b"\r\n", 1)[0][:120]
            log.write(f"connection first-bytes={line!r}\n")
        if first.startswith(b"GET "):
            self.request.sendall(
                b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: %d\r\n"
                b"Connection: close\r\n\r\n" % len(PNG) + PNG
            )


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


if __name__ == "__main__":
    port_file, LOG = sys.argv[1], sys.argv[2]
    open(LOG, "w").close()
    with Server(("127.0.0.1", 0), Handler) as server:
        with open(port_file, "w") as f:
            f.write(str(server.server_address[1]))
        server.serve_forever()
