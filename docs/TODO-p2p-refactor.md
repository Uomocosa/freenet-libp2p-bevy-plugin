# P2P refactor — todo plan

One item per sitting, top to bottom. Each item is one or a few commits, ends green (`just check`, full `just test` on push).
Orchestrator notes and earlier plans: `.local-run/orchestrator/2026-12-05-p2p-refactor/` (plan.md has every decision so far).

Done on 2026-12-05 (for context): vocabulary crate, SwarmDriver seam, `testing::sim::Net` (+ clock, spectator and
partition tests), no-UI builds (feature `ui`), `OpLog` + head hash, `Sealed<T>`, commit-reveal joint seed,
session header + version gate, libp2p 0.56 (js-sys pin), verdigris-p2p branch + `crates/p2p` scaffold.
Safety tag: `pre-p2p-refactor`.

Done on 2026-12-05/06: step 0 vocabulary layout + lele.toml (65bb46d), test_usage branching-only (0f95c45);
test tiers: `just test` skips `*_preview`, `just previews` renders 2 at a time, `just test-all` runs both (ef7b1ef).

## 1. Untangle the engine from libp2p/tokio (prerequisite for the crate split)
- [x] 1a. Read-only plan: list every libp2p/tokio type used outside `p2p/` (direct_dial, replica_sync, spectator, peers, presence,
      plugin config). Start from `.local-run/orchestrator/2026-12-05-p2p-refactor/plan-step2-result.md` section 2.
- [x] 1b. One driver inbox instead of `tokio::broadcast` taps: net-engine drains driver events once per frame and fans them out
      as Bevy `Message`s (libp2p-event broadcast tap, `DialEventTap`, spectator/replica taps go away).
      Progress: 1b-1 `Libp2pEvent` Message + `LocalPeer` + `P2PSet::Poll` (543def2), 1b-2 peers (6e9d30a),
      1b-3 direct_dial + `ObservedAddr` (750ef0d), 1b-4 replica_sync (5cbbf98), 1b-7 cleanup (deleted libp2p-event/ready/swarm broadcast channels; testing helpers + starboard/examples read messages/resources). 1b-5 spectator (1591a2b), 1b-6 lobby discovery (a1613ef). 1b done.
- [x] 1b+. `Link`: trait `p2p::traits::Link` (send/drain) + Resource `p2p::Link<Payload>`; `p2p::TokioLink` (libp2p driver,
      TCP fake), `testing::sim::Link` (Vec outbox/inbox, `drain()` = `mem::take`; old latency type renamed `NetworkLink`);
      one command channel (`Command::Net`); `SwarmDriver::start(game, app)`, each driver inserts its Link; `P2PSet::Send`.
      Done 2026-12-06: 4c84b5f, 5b2ce9f, 03f083d, cd7bf63, 67fbbb0, 171810f, 83d52ea, ea57365, 9fea9e9, ea03761.
- [x] 1c. `Libp2pCommand` -> `vocabulary::NetCommand` (protocol words; core re-exports `p2p::NetCommand`). Field types moved to
      vocabulary (2957bce, 8c13138, 65bdd51, 98813a6 `HistoryRecordKey` + driver-side `kad::RecordKey`, f51dd20 `ReplicaResponse`,
      `ReplicaRequest`), ef15df8 the switch: `AddKadPeer` -> `AddReachablePeer`, `FetchSnapshot` -> `FetchReplica { page }`,
      `RespondSnapshot` -> `RespondReplicaRequest { id, response }`; `ReserveRelay`/`SetMdns` deleted (no libp2p-only enum needed);
      sim router has no wildcard arm; `merge_and_write_history_records` -> `replica_sync::traits::HistoryRecordWrites`.
- [x] 1f. Driver owns replica paging: libp2p driver splits/reassembles the serialized replica, sim sends it whole, the
      replica_sync reducer drops page tracking; `FetchReplica { peer_id, zone }` and `ReplicaResponse::Replica` lose `page`/`total`.
      - [x] 1f-A. Engine + vocabulary handle a whole `Vec<u8>` replica; the libp2p driver sends it as one response (still wire-compatible with itself).
      - [x] 1f-B. Driver-side paging: the libp2p driver splits/reassembles the serialized replica on the wire (48 KiB pages; driver-private wire words).
- [ ] (parked) A full replica = all its slices (`Replica = [ReplicaSlice]`): joining fetches every slice listed by
      `slice_content_hashes()`; needs real slicing in every replica incl. test fakes.
      Data words move to vocabulary. Optional: drop `App` from `SwarmDriver::start` so the traits can live in vocabulary.
- [x] 1d. `SavedKeypair` and keypair building move to the libp2p side (`p2p::SavedKeypair` + `p2p::SavedKeypairError`, `or_generated`); `GameId::sync_protocol` already did.
- [x] 1e. `ReplicatedState` bounds on `bevy_ecs` Resource, not the bevy prelude.
- Done when: `grep -rn "libp2p::\|tokio::" <engine modules>` only hits `tokio::sync` channel types (allowed) or nothing.

## 2. Crate split (verdigris-style workspace)
**Superseded 2026-12-10** by `.local-run/orchestrator/2026-12-10-workspace-layout/plan.md` (workspace -> Leyline, jobs K0-K5).
Done: K0 sim deleted, K1 `crates/freenet` (leyline-freenet), K2 `crates/e2e-orchestrator`, K3 core `identity/` gone, K4a vocabulary/lobby renames. Next: K4b, K4c, K5.

Target (decided 2026-12-07; map + blockers: `.local-run/orchestrator/2026-12-05-p2p-refactor/plan-2-result.md`):
```
crates/
  vocabulary/        words (+ lobby-room/shared_types folded in, ConnectionKind, bin new_game_id)
  net-engine/        ECS engine, bevy_ecs/bevy_app only, no tokio (not even in tests)
  driver-libp2p/     swarm loop, behaviour, codec + replica wire paging, TokioLink, keys, P2PPlugin/Config;
                     `testing` feature: SwarmTaskOverride + driver fixtures
  driver-freenet/    embedded node + websocket client
  sim/               in-memory sim, TestApp, fixtures (no tokio/sockets/processes)
  e2e-harness/       peer launcher, BRP, screen capture, recording, boards, TCP fake (may depend on sim)
  bevy-ui/           step 3
  lobby-room/{bevy_plugin (ECS only), freenet_contract, ui}
  freenet-libp2p-bevy-plugin/  facade: features libp2p, freenet, ui, lobby-ui
```
Names: `Libp2pEvent` -> `NetEvent`, `Event::Libp2p` -> `Event::Net` (the engine never says libp2p). Core `identity/` deleted
(callers use `vocabulary::`). Harness `Peer` -> `LaunchedPeer`.
- [x] J1. Move the driver out of core into `driver-libp2p` (core then IS the engine).
- [x] J2. Split the rest of `p2p/` and `testing/`; NetEvent rename; ConnectionKind -> vocabulary; 2 `#[tokio::test]` -> `#[test]` or driver.
- [ ] J3. Extract `sim` and `e2e-harness`.
- [ ] J4. Extract `driver-freenet`.
- [ ] J5. Rename core -> `net-engine`; README crate list.
- [ ] J6. `shared_types` -> vocabulary; delete `identity/`.
- Each new crate gets its own `lele.toml` (rules opt-in per crate).
- Done when: `cargo tree -p net-engine` has no libp2p/tokio runtime/freenet/bevy_render; `cargo nextest -p sim` builds without libp2p.

## 3. UI: `bevy-ui` + `lobby-room/ui`
Map + adapters + peek API previews: `.local-run/orchestrator/2026-12-05-p2p-refactor/plan-3-result.md`.
- `bevy-ui`: widgets reading engine/vocabulary words only, never lobby words. `lobby-room/ui`: composition, re-exports,
  lobby -> widget adapters. `lobby-room/bevy_plugin` never depends on `bevy-ui`. UI tests/previews move with the UI.
- [ ] 3b. Peek: ECS-only API to choose/stream a room (today `SelectedRoom`/`StreamedRoom` are UI-only). FIRST.
- [ ] 3a. Move to `bevy-ui`: theme (generic constants), floating, roll, direct_dial (friends), roster widget, esc_menu, leave_prompt.
      `discovery/` stays in `lobby-room/ui` until a second default (mmo/, lobby-group/) shows what is shared.
- [ ] 3c. Examples depend on `bevy-ui`/`lobby-room/ui`; remove the `ui` cargo features.

## 4. Test tiers
- [ ] 4a. Vocabulary phrases for sim scenarios (`ALICE.joins(zone)`, `partition([A],[B])`, `net.run_until(..)`), applied by
      rewriting the existing sim tests (they are verbose: see `src/testing/__fakes__/sim/net.rs` tests).
- [ ] 4b. Port more fake-network tests to the sim (lobby discovery/peek scenarios first).
- [x] 4c. **Investigate `FakeNetworkServer` / `SwarmTaskOverride` (TCP fake):** decision (2026-12-06): KEEP the TCP fake for
      the e2e/BRP/UI tier (`starboard_e2e` / `lobby_room_e2e` / input-fidelity). The in-process sim is decoupled from
      `SwarmTaskOverride` (maps moved to `testing::FakeWire`); full removal only once the e2e fake tier is retired (step 8).
- [ ] 4d. Run the real-network e2e tier (mainnet, Windows runner) after the big moves (first run on libp2p 0.56).
- [x] 4f. TCP tests -> sim now that 1b+ landed. 10 tests ported to the sim, 1 duplicate deleted, 2 real transport/kad tests
      kept in the fast suite, 29 e2e stay `#[ignore]`; commits 169e762, 8c2e47f, 0d38827, 2c642cc, b78ca92, 2539adf, 859d14a, this one.
- [ ] 4e. Look at the 5 slow starboard preview tests (60-185 s each, pre-existing): options to speed them up.

## 5. Verdigris p2p (branch `verdigris-p2p`), not blocked by engine work
- [ ] 5a. `P2pGamePlugin`: adds `SyncPlugin<OpLog<SessionEntry<GameAction>>>` to the game App; writes the session header
      (`session_version()`, participants) at game start; `SessionGate` refuses mismatches (stop + reason).
- [ ] 5b. Local action -> author into the OpLog only when legal; OpLog revision change -> feed new entries in order to the rule engine.
      Start with `PassPriority`/`Concede` only (no card references, so no stable-id problem).
- [ ] 5c. Out-of-order insert -> rebuild by replaying the whole log into a fresh game.
- [ ] 5d. Disconnect -> no new actions; persist the op log locally; resume when all players are back (union + replay).
- [ ] 5e. MockGame + sim::Net scenarios: 2 and 4 players, disconnect/resume, version mismatch refused, invalid op flagged.

## 6. Deferred until the rule engine supports it (do not start before)
- [ ] 6a. Stable card ids + serde for `actions::Action` (today it carries `Entity`).
- [ ] 6b. Seeded `GameRng` + shuffle hook; wire `commit_reveal::JointSeed` into it.
- [ ] 6c. Hidden information: unknown/face-down card objects; private draws via `Sealed<T>`; spectators public-only.
- [ ] 6d. Canonical game-state hash after each op (desync check), independent of entity ids.
- Findings: `verdigris-p2p/docs/branch-notes/verdigris-p2p.md` (2026-12-05).
