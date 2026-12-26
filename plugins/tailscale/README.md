**English** · [Français](README.fr.md)

# Roselet Tailscale plugin

Official Roselet plugin, **read only**: the machines of your tailnet as Roselet hosts.
Tailscale runs on this computer; Roselet itself runs `tailscale status --json` and gives the
plugin only names, MagicDNS names, addresses, OS, online state, ACL tags and last seen, never a key.

- Table of the machines with their status, OS, address, IP, tags and last seen; filter; offline machines on demand.
- "Add to Roselet": the machines shown (not this computer, not those already in your hosts), or one machine by clicking its row. Roselet asks you in its own window, then adds them to the "Tailscale" folder (ACL tags become tags, port 22, host key confirmed at the first connection).
- Sidebar badge: "N online", "stopped", "error" or "missing".
- Nothing changes on the tailnet (no `tailscale up`, exit node or Taildrop in this version).

Permissions: `tailscale.read`, `hosts.propose`, `hosts.read` (to mark the machines already added; never a secret).

Build: `cargo build -p roselet-plugin-tailscale --release --target wasm32-unknown-unknown`.
Tests: `cargo test -p roselet-plugin-tailscale` (logic), and
`cargo test -p roselet-plugin --test example -- --ignored` (built module loaded in the sandbox).

Developed in the Roselet repository, published in its own repository at Roselet v0.4.0.
