---
name: p2p-testing
description: Use before writing, porting, reviewing or debugging ANY test in freenet-libp2p-bevy-plugin (unit, real-swarm scenario, libp2p wire test, contract law, e2e local/mainnet). Says which tier a test belongs to, the helper to use, how to run it, and the principle — we test each stack the way the crate's authors (and the main projects built on it) test theirs; we never write a simulation of someone else's stack.
---

# p2p-testing

## 0. The principle (read this first)

**We follow how the crates we use test their software, and how the main projects built on them test theirs.**
We do not write simulations of libp2p, freenet or anything else we depend on. A hand-made network looks fast and
green but skips the real codecs, timers, routing and connection lifecycle — so it misses exactly the hard cases.
History: this repo had two hand-made networks (`testing::sim` and the e2e "fake" orchestrator with its own gossip /
history router and lobby merge, ~6,700 lines). Replacing them with the real stacks found **two production bugs and
two seam bugs on the first run** (spectators never seeded Kademlia; a stale UI cache hid the Enter button after
leave+rejoin; one dead peer froze the fake freenet; lobbies were not isolated per token). Branch history:
`feature/real-stack-tests`, plan in `docs/plan-real-stack-tests.md`.

Fakes are allowed **only at our own seams** (our traits / channels), and the fake runs the **real logic** behind the
seam (e.g. the real `LobbyContract` merge). If a fake would have to imitate another project's protocol, use that
project's real thing or its official test tooling instead.

## 1. Tiers — pick the lowest tier that can show the behaviour

| tier | what it tests | upstream way we copy | where / helper | run |
|---|---|---|---|---|
| 1 reducer | state machines, op_log, commit-reveal, merge functions | plain unit tests | colocated `#[cfg(test)]`, injected `Now` | `just tp <pkg> <name>` |
| 2a driver wire | our `#[derive(NetworkBehaviour)]` Behaviour, codecs, page sizes, Kademlia config | `libp2p-swarm-test` (libp2p's own crate) | tests in `crates/driver-libp2p/src/swarm/*.rs` | `just tp driver-libp2p <name>` |
| 2b engine scenario | N Bevy apps + real `P2PPlugin` talking: sync, partition/heal, spectators, convergence | none upstream (libp2p has no engine); built on libp2p `MemoryTransport` | `driver_libp2p::testing::Swarms`, `log_players`, `spectator_pair`… ; scenario = `pub fn x(mode) -> Result<(), String>` in `src/testing/__app__/`, 1-line tokio test in `src/plugin/p2p_plugin.rs` | `just tp driver-libp2p <name>` |
| 3 contract | `LobbyContract` CRDT laws | River `common/tests/*merge_law*` (native, no wasm) | `freenet-contract-harness` | `just freenet-harness` |
| 4 e2e `local` | real windows via BRP, real libp2p on loopback, freenet faked at OUR seam (`FakeFreenet` merges with the real `LobbyContract`) | River `no-sync` + `example-data` | `tests/{starboard,lobby-room}/*.rs`, `#[case::local(Network::Local)]` | `just e2e [pattern]` |
| 5 e2e testnet | real freenet 0.2.155 gateway on loopback (deploy/fetch, ring, subscribe lifecycle) | River `cli/tests` (real nodes) | `#[ignore = "testnet: real freenet on loopback"] #[case::testnet(Network::TestNet)]`, one gateway per test via `BrpNetwork` | raw nextest command below (`just e2e-testnet` pending user OK) |
| 6 e2e mainnet | public freenet; later cross-OS | River `cli/tests` (real nodes) | `#[ignore] #[case::mainnet(Network::Mainnet)]` | `just e2e-mainnet [pattern]` |

Accepted gap (same as River): in `local`, the lobby task's own freenet client code (`freenet::Client`,
`fetch_or_deploy`, resubscribe, reconnect) never runs; `mainnet` covers it on the public network and **testnet** covers
it on loopback in `freenet_ring` (ring join + lobby fetch), `boot_race_heals` (on-demand deploy + late joiner) and
`leave_rejoin` (PUT/GET/UPDATE, unsubscribe, resubscribe, canvas convergence).

TestNet logs: `.local-run/testnet/<pid>-<stamp>/logs/freenet.*.log` (`--log-dir`) and `gateway.log` in the same dir.
Run one case with (full command; `--ignore-default-filter` is required, `.config/nextest.toml` excludes e2e cases by default):

```bash
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= \
CARGO_TARGET_DIR=$HOME/.cache/cargo-target/freenet-libp2p-bevy-plugin \
cargo nextest run -p starboard_e2e --test e2e --all-features --ignore-default-filter \
  --run-ignored only -E 'test(/boot_race_heals/) & test(/testnet$/)' -- --nocapture
```

## 2. Writing each kind

**Tier 2b scenario** (real swarms, one process):
```rust
pub fn three_peers_converge(mode: plugin::TransportMode) -> Result<(), String> {
    let mut swarms = testing::log_players::<Action>(3, mode)?;      // ready + full mesh + joined + synced
    swarms.app_mut(0)?.world_mut() /* author ops */;
    swarms.run_until("15-entry logs identical", 1600, |s| /* condition */)?;  // Err names the stage
    Ok(())
}
```
- `Swarms::new(game, n, mode, |index, app| extra plugins)`, `.ready()`, `.dial(a,b)`, `.full_mesh()`, `.join_all(zone)`,
  `.run_until(stage, rounds, ..)`, `.block(a,b)` / `.heal(a,b)`, `.keypair(i)`.
- Wait on EVENTS, not time. Create every `MessageCursor` BEFORE the updates that can emit the event (Bevy keeps
  messages ~2 updates; a cursor made later misses one-shot events — J2b flake).
- Negative checks ("nothing arrives after Stop"): first wait for an observable signal that the cause happened
  (e.g. `spectator_count == 0`), then a SHORT window (a few gossipsub heartbeats). Never a blind multi-second sleep.
- Helpers are `pub` in `src/testing` (feature `testing`), never inside `#[cfg(test)]` (LELETEST005).

**Tier 4/5 e2e story** — one story, network as rstest cases (attributes BEFORE a `#[case]` apply to that case only):
```rust
#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_strokes_converge(#[case] network: Network) -> Result<(), String> {
    let net = BrpNetwork::prepare_for(network).await?;
    // ... story ...
}
```
- Every story has a `local` case unless it tests freenet itself (`freenet_ring`, `freenet_relaunch`) or needs real
  contract expiry (`room_auto_deletion`) — those have no `local` case, with the reason in the file. `freenet_ring`,
  `boot_race_heals` and `leave_rejoin` also carry an ignored `#[case::testnet(Network::TestNet)]`.
- Direct-dial stories: one `#[case::local(Network::DirectDial)]`.
- Hard cases are scripted through `net.freenet` (`Option<FakeFreenet>`, set for `Network::Local`): async `pause()`,
  `resume()`, `drop_room(&room)`, `forget_member(&room, &peer)`.
- A story that fails on `local` is NOT made mainnet-only until the cause is known (log line + file:line). So far every
  such failure was a real bug.

## 3. Rules

- **20/20 before deleting an old test**: `just tp <pkg> <name> --stress-count 20`. Real swarms are not bit-reproducible;
  stress runs are the evidence.
- **Logs are the replay** (load `definition-logging`): on a red test, trace the suspect modules
  (`RUST_LOG=driver_libp2p=trace,...`; e2e peer processes read `E2E_RUST_LOG`), ONE run saved to a file, read it, then fix.
  `Swarms` logs every stage and every NetEvent (`trace`). Comments are banned; logs explain the code.
- A test that needs fast-forwarded time (lease expiry, timeouts) is a tier-1 reducer test with injected `Now` — not a
  scenario. Don't rely on tokio paused time (libp2p timers ignore it).
- `just test` never launches windows: `.config/nextest.toml` default-filter excludes e2e story functions/cases
  (unit tests inside e2e binaries still run).
- Production behaviour never changes to make a test pass without a log line that names the cause.

## 4. Commands

```bash
just tp driver-libp2p <pattern>                 # tier 1/2 for one package while iterating
just tp driver-libp2p <name> --stress-count 20  # flake check
just test                                       # whole fast suite (no windows)
just e2e [pattern]                              # all local e2e cases (~11 min), real windows on a private Xvfb
just e2e-mainnet [pattern] [pause] [runs]       # public freenet, one test at a time, 90 s apart
just freenet-harness                            # contract CRDT laws
```
