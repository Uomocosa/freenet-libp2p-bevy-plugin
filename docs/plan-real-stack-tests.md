# Plan: replace our sim with the real stacks (branch `feature/real-stack-tests`)

Status: experiment, opened 2026-12-07 from `main @ e157b23`. Research notes:
`.local-run/orchestrator/2026-12-05-p2p-refactor/plan-J3-research.md` (local only).

## Goal
Remove (almost) all of our hand-made network simulation (`testing::sim`: `Net`, `Router`, `Link`, `Driver`, …) and test the way
libp2p and freenet test themselves — IF the real-stack tests prove reliable and fast (Phase 0). `e2e-harness` keeps real
multi-process tests (reviewed later). Docker/podman: not now.

## Target test tiers
1. Pure reducer unit tests (replica_sync, spectator, direct_dial, commit_reveal, op_log hashing): keep. (= libp2p behaviour unit tests)
2. Engine scenarios on REAL swarms in one process over `MemoryTransport` (= `libp2p-swarm-test`), living in `driver-libp2p`
   (core cannot depend on the driver; core keeps tier 1 and no tokio).
3. Lobby/contract on freenet's `SimNetwork` (real node code, in-memory network, seeded RNG) if usable from our crates;
   otherwise a tiny channel `Link` (one link, no network model) is the one accepted leftover.
4. e2e: real network, several app processes (unchanged here).

Real swarms run on real time, so they are not bit-deterministic; the bar is 20/20 passes, not identical runs.

## Sim inventory -> replacement
| sim piece | replacement |
|---|---|
| `testing/__fakes__/sim/*` (~800 lines) + `mtds/net`, `link`, `peer_endpoint`, `router`, … | deleted |
| `sim_spectator_pair/trio`, `sim_player_pair`, `sim_stream_and_preview`, `sim_log_players`, `wait_for_sim_history` | memory-transport helpers in `driver-libp2p::testing` |
| 4 spectator `…_on_the_sim` tests, sync_plugin partition/heal | memory-transport twins |
| `op_log.rs` 3-peer, partition/catch-up, 8-peer convergence | memory-transport twins (8-peer = stress row) |
| lobby discovery tests on `sim::Link` | `SimNetwork`, else tiny channel `Link` |
| TCP fakes (`FakeNetworkServer`, `FakeWire`, `TaskOverride`) | out of scope (e2e only) |

## Phase 0 — measure (no sim deleted until the numbers are in)
- J0a: `#[cfg(feature = "testing")] TransportMode::Memory` (MemoryTransport + noise + yamux; app CLI may go away, never in release),
  `network_node_with(game, mode)`, zone-message room test as helper(mode) + tcp/memory tests.
- J0b: spectator live ops + count on memory (Bevy Apps + P2PPlugin); TCP twin revived from `169e762^` for comparison.
- J0c: test-only link cut (`allow_block_list` + disconnect); partition/heal and 8-peer convergence on memory.
- J0d: freenet probe: is `SimNetwork` public at `=0.2.155` (looks yes), can its nodes take a WebSocket client, does it run on plain
  tokio real time; then one lobby scenario if possible.
- J0e: freenet + libp2p memory swarms in one process (lobby discovery, then a zone message).
- Report (orchestrator measures, not workers): per scenario sim | TCP | memory | fixed waits in the test | memory with tuned waits;
  5 runs median/max after a warm build, 20 runs pass count, CPU and max RSS, freenet dev-dep compile cost.

## Decision gate
Delete the sim only if every scenario passes 20/20, median <= ~1 s (8-peer <= ~3 s), full fast suite <= ~2x today, CPU fine at
nextest default threads. Otherwise keep the sim and use memory transport for driver integration tests; write down why.

## Phase 1 — if the gate passes
P1a remaining spectator twins; P1b op_log twins; P1c lobby on SimNetwork (or channel Link); P1d delete sim + helpers + exports;
P1e docs, then one fleet lint.
