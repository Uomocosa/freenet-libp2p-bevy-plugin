# Plan: replace our sim with the real stacks (branch `feature/real-stack-tests`)

Status: **done** (2026-12-08, branch `feature/real-stack-tests`).

## Goal
Remove hand-made network simulations and test the way libp2p and freenet test themselves: real-stack tests over
`MemoryTransport` for in-process scenarios, real `LobbyContract` merge for the freenet seam, and real windows via BRP for e2e.
Principle and tiers live in `.opencode/skills/p2p-testing/SKILL.md`.

## What was deleted
- `testing::sim` (hand-made `Net`/`Router`/`Link`/`Driver` and helpers), ~1.7k lines.
- The e2e "fake" orchestrator network (its own gossip/history router and lobby merge, `FakeNetworkServer`/`FakeWire`/`TaskOverride`), ~5k lines.
- Replaced by real libp2p swarms (`driver_libp2p::testing::Swarms`, `MemoryTransport`) and the in-process `FakeFreenet` seam that merges with the real `LobbyContract`.

## Tiers

| tier | what it tests | upstream way we copy | where / helper | run |
|---|---|---|---|---|
| 1 reducer | state machines, op_log, commit-reveal, merge functions | plain unit tests | colocated `#[cfg(test)]`, injected `Now` | `just tp <pkg> <name>` |
| 2a driver wire | our `#[derive(NetworkBehaviour)]` Behaviour, codecs, page sizes, Kademlia config | `libp2p-swarm-test` (libp2p's own crate) | tests in `crates/driver-libp2p/src/swarm/*.rs` | `just tp driver-libp2p <name>` |
| 2b engine scenario | N Bevy apps + real `P2PPlugin` talking: sync, partition/heal, spectators, convergence | none upstream (libp2p has no engine); built on libp2p `MemoryTransport` | `driver_libp2p::testing::Swarms`, `log_players`, `spectator_pair`… ; scenario = `pub fn x(mode) -> Result<(), String>` in `src/testing/__app__/`, 1-line tokio test in `src/plugin/p2p_plugin.rs` | `just tp driver-libp2p <name>` |
| 3 contract | `LobbyContract` CRDT laws | River `common/tests/*merge_law*` (native, no wasm) | `freenet-contract-harness` | `just freenet-harness` |
| 4 e2e `local` | real windows via BRP, real libp2p on loopback, freenet faked at OUR seam (`FakeFreenet` merges with the real `LobbyContract`) | River `no-sync` + `example-data` | `tests/{starboard,lobby-room}/*.rs`, `#[case::local(Network::Local)]` | `just e2e [pattern]` |
| 5 e2e real | public freenet; later cross-OS and `freenet-test-network` | River `cli/tests` (real nodes) | `#[ignore] #[case::mainnet(Network::Mainnet)]` | `just e2e-mainnet [pattern]` |

Accepted gap (same as River): in `local`, the lobby task's own freenet client code (`freenet::Client`, `fetch_or_deploy`,
resubscribe, reconnect) never runs; only `mainnet` covers it.

## Bugs the real stacks found (first runs)
- `63ad9d2` fix(lobby): spectators never registered the dialed member as reachable in Kademlia, so history GETs could not reach it.
- `995f72d` fix(lobby-ui): a stale room-action slot hid the Enter button after leave+rejoin.
- `4046d1f` / `4cfb2f3` test(e2e) seam: fake freenet stopped serving when a peer died, and lobbies were not isolated per token (fixed by keeping one lobby per token and serving through dead peers).
- `3601fc2` test(driver-libp2p): flaky cursor in the stream+preview scenario (waited on per-player history one at a time; fixed by waiting for all players' history at once).

## Open items
- Cross-OS e2e case (`e2e-cross.yml` is disabled until rebuilt on the BRP harness).
- `crates/driver-libp2p/src/swarm/message_codec.rs:28-39` (`MessageCodec::read_request`/`read_response`) reads to EOF with no message size limit.
- `room_auto_deletion` remains mainnet-only (needs real contract expiry).
- 4 e2e local stories take > 60 s (track; keep under the stress/log discipline).
- **TestNet tier done (2026-12-09):** we wrote our own launcher (`testing::harness::TestNet` in `crates/lobby-room/bevy_plugin`), which spawns one real `freenet network` gateway on loopback per test (`--log-dir` points its node log into the run's data dir). `freenet-test-network` was rejected: it pulls `freenet-stdlib 0.1.x` while our pin uses `0.12.1`, and both export the same `#[no_mangle] __frnt_set_id`, so the binary fails to link with a duplicate symbol (`report-S.md`). `freenet_ring`, `boot_race_heals` and `leave_rejoin` carry an ignored `#[case::testnet(Network::TestNet)]`; run them with the raw nextest command in `tests/README.md` (a `just e2e-testnet` recipe awaits the user's OK).
