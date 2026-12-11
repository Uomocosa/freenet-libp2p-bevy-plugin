# leyline

A generic Bevy P2P plugin: Freenet-backed room discovery plus libp2p Kademlia
peer history, with an optional built-in lobby UI.

## Using the plugin

Add it to your game's `Cargo.toml`. The plugin itself needs **no system
packages** — it pulls only the Bevy subcrates it uses:

```toml
[dependencies]
lobby-room-plugin = { git = "https://github.com/Uomocosa/freenet-libp2p-bevy-plugin" }
```

- **Linux**: nothing for a networking-only build. If your game enables Bevy
  windowing/audio, install Bevy's standard deps
  (`libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libx11-dev`).
- **macOS**: nothing beyond rustup (Metal/Cocoa/CoreAudio are native).
- **Windows**: nothing beyond rustup (DX12/Vulkan/WASAPI are native).
- GPU: uses the OS driver; headless falls back to WARP (Windows) / Metal
  (macOS) / lavapipe (Linux).

### Rooms

One room channel: gossipsub, one topic per room. Joining a room (through the
lobby-room `discovery`) auto-subscribes the plugin to that room's topic.

- `p2p::Command::PublishInJoinedZone { payload }` publishes to the room you have joined.
- `p2p::Command::PublishToSpecificZone { room, payload }` publishes to a named room.
- Inbound payloads arrive as `p2p::Event::ZoneMessage { zone, from, payload }`.
- A payload larger than `p2p::GossipsubConfig::max_transmit_size` (64 KiB)
  is rejected with `p2p::Event::Error`, not silently dropped.
- `replica_sync::SyncPlugin<Replica>` replicates a `ReplicatedState` per room. Its
  `anti_entropy: Option<replica_sync::AntiEntropyConfig>` (default on: 2 s interval, at
  most 8 slice fetches per peer; `with_anti_entropy_config(None)` turns it off) repairs ops
  lost on gossip: peers announce one content hash per replica slice and fetch the
  slices whose hash differs. Optional Kademlia room history is configured via
  `with_history_config(Some(replica_sync::HistoryConfig::default()))`.

Defaults are tuned for small rooms (≤8 peers): 100 ms heartbeat, `mesh_n_low`
2, `flood_publish` enabled.

## Examples

- `examples/lobby_room/` — the smallest discovery + room-messaging app.
- `examples/starboard/` — the reference game: a shared 1024×1024 canvas over the
  room API, with a daily shape and colour per peer, presence cursors and
  anti-entropy repair. Run it with `just starboard-demo --username <name>`; see
  [`examples/starboard/README.md`](examples/starboard/README.md).

## Workspace layout

The local checkout is `leyline/`; the GitHub repository is still
`Uomocosa/freenet-libp2p-bevy-plugin` and is renamed later.

- `crates/vocabulary/` (`leyline-vocabulary`) — shared domain vocabulary: wire types, session words, and the `new-game-id` bin.
- `crates/protocols/` (`leyline-protocols`) — transport-agnostic engine: p2p, replica sync, peers, presence, spectator, direct dial, the UI seam and the testing harness (no discovery, no libp2p driver).
- `crates/libp2p/` (`leyline-libp2p`) — the libp2p driver: swarm loop, behaviour, codec + replica wire paging, `TokioLink`, keys, `P2PPlugin`/`Config`; feature `testing` = in-memory swarms.
- `crates/freenet/` (`leyline-freenet`) — the Freenet WebSocket client plus `testing` fakes; feature `embedded-node` adds the embedded node, gateway and node dir.
- `crates/lobby-room/`:
  - `shared/` (`lobby-room-shared`) — lobby wire types kept out of the engine vocabulary.
  - `contract/` (`lobby-room-contract`) — the Freenet lobby contract (wasm via `just contract`).
  - `plugin/` (`lobby-room-plugin`) — the batteries-included crate: Freenet lobby discovery, the default lobby UI (`LobbyRoomPlugins`, `ui::LobbyRoomUiPlugin`, `discovery::...`), and re-exports of `leyline-protocols`, the libp2p `plugin`, `vocabulary`, `game_id` and the Freenet node (`freenet_node`). Features `testing`, `e2e-harness`, `embedded-node`, `ui` (default: `embedded-node`, `ui`).
- `crates/e2e-orchestrator/` (`leyline-e2e-orchestrator`) — e2e process launcher, BRP client, screen capture/recording, Telegram and boards.
- `examples/*/` — runnable apps (`lobby_room`, `starboard`).
- `tests/{input-fidelity,lobby-room,starboard}/` — the e2e suites (`input_fidelity_e2e`, `lobby_room_e2e`, `starboard_e2e`), incl. the `contract_wire` and `freenet_harness` targets.

Depend on just `leyline-vocabulary` (imported as `vocabulary`) for the shared domain words and wire types, or on `lobby-room-plugin` for the whole batteries-included plugin.

### Workspace dependency tree

Internal edges only (external crates omitted):

```
leyline-vocabulary
lobby-room-shared          -> leyline-vocabulary
lobby-room-contract        -> leyline-vocabulary, lobby-room-shared
leyline-protocols          -> leyline-vocabulary
leyline-freenet
leyline-libp2p             -> leyline-protocols, leyline-vocabulary
leyline-e2e-orchestrator   -> leyline-protocols, leyline-vocabulary
lobby-room-plugin          -> leyline-libp2p, leyline-protocols, leyline-freenet, leyline-vocabulary, lobby-room-shared
                              (+ optional lobby-room-contract, leyline-e2e-orchestrator with e2e-harness)
examples/lobby_room        -> lobby-room-plugin, leyline-freenet
examples/starboard         -> lobby-room-plugin, leyline-freenet, leyline-libp2p
tests/input-fidelity       -> leyline-protocols, leyline-e2e-orchestrator
tests/lobby-room           -> lobby-room-plugin, leyline-protocols, leyline-libp2p, leyline-e2e-orchestrator
tests/starboard            -> lobby-room-plugin, leyline-protocols, leyline-libp2p, leyline-e2e-orchestrator
```

## Testing

Test tiers (reducer -> real-swarm scenario -> contract harness -> e2e local/mainnet) are documented in [`tests/README.md`](tests/README.md) and the [`p2p-testing` skill](.opencode/skills/p2p-testing/SKILL.md). Use `just test` for the fast suite and `just e2e` / `just e2e-mainnet` for BRP stories.

## Dependencies and releases

This crate depends on three sibling repositories at release tags
(`atomic-delegate-macros` from `lele-rust-linter`; `telegram-bot-helper` and
`lele-bevy-preview` from `telegram-bot-helper`; `freenet-contract-harness`):

    lele-bevy-preview = { git = "https://github.com/Uomocosa/telegram-bot-helper", tag = "v0.0.8" }

A git content filter (`lele-pins`) rewrites those pins to sibling `path =`
dependencies in your working tree, so an edit in a dependency is picked up by the
next `cargo build` here with no release and no command. Install it once per
machine:

    cd ../lele-release && just setup

Never hand-edit a pin. From the fleet root, `just release <patch|minor|major>`
bumps every changed repo, re-pins its dependents, tags `vX.Y.Z` and pushes; see
`lele-release/README.md` for `status`, `--only`/`--exclude` and `--dry-run`. A
plain clone without the filter resolves the committed tags, which is exactly what
CI sees.

## Developing this crate (examples, previews, e2e)

```sh
rustup toolchain install nightly        # rust-toolchain.toml pins channel + wasm target
cargo install cargo-nextest just
cargo install --git https://github.com/Uomocosa/lele-rust-linter lele-lint lele-bevy-lint
cargo binstall prek                     # hook runner (`prek install` via `just setup`)
```

System libraries for Bevy + headless previews + MP4 recording:

| OS | Install |
|---|---|
| Linux | `sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev mesa-vulkan-drivers ffmpeg` |
| macOS | `brew install ffmpeg` |
| Windows | `winget install Gyan.FFmpeg` |

`CARGO_TARGET_DIR` is set in the `justfile` to `~/.cache/cargo-target/leyline`
(the space-in-path `tikv-jemalloc-sys` workaround), with `jobs = 1` in
`.cargo/config.toml`.

## Tasks

```sh
just build | just clippy | just fmt | just test | just test-all | just lint | just bevy-lint
just lobby-room-demo    # detached; defaults --username lele --ui default (args pass through)
just starboard-demo --username <name>   # detached
just e2e | just e2e-mainnet | just e2e-record
just previews [--resend]   # render all UI previews (2 at a time; `just test` skips them); --resend re-sends all to Telegram
just slow                  # every *_slow test (over 30 s; not in just test)
just contract   # build the lobby contract wasm
just freenet-harness   # freenet contract harness (CRDT laws) against the lobby contract
just setup      # one-time per clone: install the prek git hooks
just check      # run the full gate (same as CI)
just ci
```

Use `just --list`; raw cargo needs CARGO_TARGET_DIR (space in path), so prefer the recipes (`just t`, `just check-crate`).
