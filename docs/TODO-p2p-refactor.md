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
- [ ] 1f. Driver owns replica paging: libp2p driver splits/reassembles the serialized replica, sim sends it whole, the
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
- [ ] 2a. `crates/net-engine`: plugins, systems, reducers (dial, replica_sync, OpLog, spectator, presence), game_session,
      commit_reveal, sealing. Depends on bevy_ecs/bevy_app + vocabulary only.
- [ ] 2b. `crates/driver-libp2p`: swarm loop, behaviour, codec, transports, keypair.
- [ ] 2c. `crates/driver-freenet`: embedded node + websocket client (from core `freenet_node/` and lobby `freenet/`).
- [ ] 2d. `crates/sim`: `testing::sim::*` + its fixtures (no libp2p, no TCP).
- [ ] 2e. `crates/lobby` (ECS only) stays; facade `freenet-libp2p-bevy-plugin` re-exports by feature.
- [ ] 2f. Delete `freenet-libp2p-bevy-core` once empty. Update README crate list.
- Each new crate gets a `lele.toml` from the boundary templates (copy the vocabulary crate's layout, step 0).
- Done when: `cargo tree -p net-engine` has no libp2p/tokio runtime/freenet/bevy_render; `cargo nextest -p sim` builds without libp2p.

## 3. UI into its own crate
- [ ] 3a. `crates/bevy-ui` (core `ui/floating` + lobby `ui/**` + UI test helpers), replacing the `ui` cargo feature.
- [ ] 3b. Peek: ECS-only API to choose/stream a room (today selection is UI-only, `SelectedRoom`/`StreamedRoom`), UI calls it.
- [ ] 3c. Examples depend on `bevy-ui`; remove the `ui` features once nothing uses them.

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
