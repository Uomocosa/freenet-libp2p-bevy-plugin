# P2P refactor — todo plan

One item per sitting, top to bottom. Each item is one or a few commits, ends green (`just check`, full `just test` on push).
Orchestrator notes and earlier plans: `.local-run/orchestrator/2026-12-05-p2p-refactor/` (plan.md has every decision so far).

Done on 2026-12-05 (for context): vocabulary crate, SwarmDriver seam, `testing::sim::Net` (+ clock, spectator and
partition tests), no-UI builds (feature `ui`), `OpLog` + head hash, `Sealed<T>`, commit-reveal joint seed,
session header + version gate, libp2p 0.56 (js-sys pin), verdigris-p2p branch + `crates/p2p` scaffold.
Safety tag: `pre-p2p-refactor`.

## 1. Untangle the engine from libp2p/tokio (prerequisite for the crate split)
- [ ] 1a. Read-only plan: list every libp2p/tokio type used outside `p2p/` (direct_dial, replica_sync, spectator, peers, presence,
      plugin config). Start from `.local-run/orchestrator/2026-12-05-p2p-refactor/plan-step2-result.md` section 2.
- [ ] 1b. One driver inbox instead of `tokio::broadcast` taps: net-engine drains driver events once per frame and fans them out
      as Bevy `Message`s (`Libp2pEventChannel`, `DialEventTap`, spectator/replica taps go away).
- [ ] 1c. Split `Libp2pCommand` into protocol words (vocabulary) and libp2p-only commands (driver).
- [ ] 1d. `SavedKeypair` and keypair building move to the libp2p side; `GameId::sync_protocol` already did.
- [ ] 1e. `ReplicatedState` bounds on `bevy_ecs` Resource, not the bevy prelude.
- Done when: `grep -rn "libp2p::\|tokio::" <engine modules>` only hits `tokio::sync` channel types (allowed) or nothing.

## 2. Crate split (verdigris-style workspace)
- [ ] 2a. `crates/net-engine`: plugins, systems, reducers (dial, replica_sync, OpLog, spectator, presence), game_session,
      commit_reveal, sealing. Depends on bevy_ecs/bevy_app + vocabulary only.
- [ ] 2b. `crates/driver-libp2p`: swarm loop, behaviour, codec, transports, keypair.
- [ ] 2c. `crates/driver-freenet`: embedded node + websocket client (from core `freenet_node/` and lobby `freenet/`).
- [ ] 2d. `crates/sim`: `testing::sim::*` + its fixtures (no libp2p, no TCP).
- [ ] 2e. `crates/lobby` (ECS only) stays; facade `freenet-libp2p-bevy-plugin` re-exports by feature.
- [ ] 2f. Delete `freenet-libp2p-bevy-core` once empty. Update README crate list.
- Done when: `cargo tree -p net-engine` has no libp2p/tokio runtime/freenet/bevy_render; `cargo nextest -p sim` builds without libp2p.

## 3. UI into its own crate
- [ ] 3a. `crates/bevy-ui` (core `ui/floating` + lobby `ui/**` + UI test helpers), replacing the `ui` cargo feature.
- [ ] 3b. Peek: ECS-only API to choose/stream a room (today selection is UI-only, `SelectedRoom`/`StreamedRoom`), UI calls it.
- [ ] 3c. Examples depend on `bevy-ui`; remove the `ui` features once nothing uses them.

## 4. Test tiers
- [ ] 4a. Vocabulary phrases for sim scenarios (`ALICE.joins(zone)`, `partition([A],[B])`, `net.run_until(..)`), applied by
      rewriting the existing sim tests (they are verbose: see `src/testing/__fakes__/sim/net.rs` tests).
- [ ] 4b. Port more fake-network tests to the sim (lobby discovery/peek scenarios first).
- [ ] 4c. **Investigate `FakeNetworkServer` / `SwarmTaskOverride` (TCP fake):** list what still uses it (lobby e2e, BRP tests),
      whether the sim covers each case, and decide: remove it, or keep it as the slow tier. Write the decision here.
- [ ] 4d. Run the real-network e2e tier (mainnet, Windows runner) after the big moves (first run on libp2p 0.56).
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
