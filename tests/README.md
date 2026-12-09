# Tests

## Test tiers

Source of truth: [`.opencode/skills/p2p-testing/SKILL.md`](../.opencode/skills/p2p-testing/SKILL.md) (principle, tier rules, how to write each kind).

| tier | what it tests | upstream way we copy | where / helper | run |
|---|---|---|---|---|
| 1 reducer | state machines, op_log, commit-reveal, merge functions | plain unit tests | colocated `#[cfg(test)]`, injected `Now` | `just tp <pkg> <name>` |
| 2a driver wire | our `#[derive(NetworkBehaviour)]` Behaviour, codecs, page sizes, Kademlia config | `libp2p-swarm-test` (libp2p's own crate) | tests in `crates/driver-libp2p/src/swarm/*.rs` | `just tp driver-libp2p <name>` |
| 2b engine scenario | N Bevy apps + real `P2PPlugin` talking: sync, partition/heal, spectators, convergence | none upstream (libp2p has no engine); built on libp2p `MemoryTransport` | `driver_libp2p::testing::Swarms`, `log_players`, `spectator_pair`… ; scenario = `pub fn x(mode) -> Result<(), String>` in `src/testing/__app__/`, 1-line tokio test in `src/plugin/p2p_plugin.rs` | `just tp driver-libp2p <name>` |
| 3 contract | `LobbyContract` CRDT laws | River `common/tests/*merge_law*` (native, no wasm) | `freenet-contract-harness` | `just freenet-harness` |
| 4 e2e `local` | real windows via BRP, real libp2p on loopback, freenet faked at OUR seam (`FakeFreenet` merges with the real `LobbyContract`) | River `no-sync` + `example-data` | `tests/{starboard,lobby-room}/*.rs`, `#[case::local(Network::Local)]` | `just e2e [pattern]` |
| 5 e2e testnet | real freenet 0.2.155 gateway on loopback: contract deploy/fetch, ring join, subscribe and reconnect lifecycle, without mainnet | River `cli/tests` (real nodes) | `tests/{starboard,lobby-room}/*.rs`, `#[ignore = "testnet: real freenet on loopback"] #[case::testnet(Network::TestNet)]`; one gateway + 0 peers per test, owned by `BrpNetwork` | full nextest command below (`just e2e-testnet` pending the user's OK) |
| 6 e2e mainnet | public freenet; later cross-OS | River `cli/tests` (real nodes) | `#[ignore] #[case::mainnet(Network::Mainnet)]` | `just e2e-mainnet [pattern]` |

Accepted gap (same as River): in `local`, the lobby task's own freenet client code (`freenet::Client`, `fetch_or_deploy`,
resubscribe, reconnect) never runs. That path is now covered on **testnet** (real freenet on loopback) as well as on
mainnet: `freenet_ring` (ring join + lobby contract fetch), `boot_race_heals` (on-demand deploy when the lobby is absent
and a late joiner finding it), and `leave_rejoin` (room contract PUT/GET/UPDATE, unsubscribe on leave,
resubscribe/reconnect on rejoin, canvas convergence).

### Running the TestNet tier (tier 5)

A fresh gateway process is started by the harness for each test; its node log is written under
`.local-run/testnet/<pid>-<stamp>/logs/freenet.*.log` (`--log-dir`), and its stdout/stderr under
`gateway.log` in the same directory. `--ignore-default-filter` is required because `.config/nextest.toml`
excludes all e2e cases by default; `--run-ignored only` selects just the testnet case.

```bash
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= \
CARGO_TARGET_DIR=$HOME/.cache/cargo-target/freenet-libp2p-bevy-plugin \
cargo nextest run -p starboard_e2e --test e2e --all-features --ignore-default-filter \
  --run-ignored only -E 'test(/boot_race_heals/) & test(/testnet$/)' -- --nocapture
```

Change `-p starboard_e2e` to `-p lobby_room_e2e` and the `test(/.../)` pattern for the other stories.
A `just e2e-testnet [pattern]` recipe is pending the user's approval; until then use this command.

## The e2e suite: BRP tests

The e2e suite lives in two workspace packages: `tests/lobby-room/`
(`lobby_room_e2e`) and `tests/starboard/` (`starboard_e2e`). Each package has an
`e2e` test target whose test files each start real game windows and drive them
through the Bevy Remote Protocol (BRP), so the test sees what a player sees.
The lobby package also holds the `freenet_harness` and `contract_wire` targets.

Networks are selected by the rstest case, not an env var:

- **local** (`just e2e`, default): real libp2p peers plus the in-process
  `FakeFreenet` seam (lobby/rooms). Fast, for reviewing the UI and exercising the
  real stack without a real freenet node.
- **direct-dial** (`case::local(Network::DirectDial)`, also run by `just e2e`):
  real libp2p peers that dial known addresses on purpose and ignore the lobby
  network.
- **testnet** (`case::testnet(Network::TestNet)`, `#[ignore]`d): a per-test real
  freenet gateway on loopback; see "Running the TestNet tier" above.
- **mainnet** (`just e2e-mainnet`): the public Freenet network. This is the real
  proof. Run the tests one at a time with a 90 s gap between them: back-to-back
  runs leave the previous test's peers still exiting the ring, and the next test
  then joins slowly or not at all.

## Run commands

```bash
just e2e                    # all local e2e cases (including direct-dial), serially
just e2e direct_dial        # local cases whose name matches a pattern
just e2e-mainnet            # all mainnet cases, 90 s apart
just e2e-mainnet ring       # one mainnet-matching pattern
just e2e-mainnet direct_dial 90 5  # that mainnet run 5 times, 90 s between runs
```

The raw command behind `e2e`:

```bash
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  cargo nextest run -p lobby_room_e2e -p starboard_e2e --test e2e --ignore-default-filter -E 'test(/.*/) & test(/::case_[0-9]+_local$/)' --all-features -j 1
```

## Network cases (rstest)

E2e stories use rstest cases to select the network. Example pattern (see `tests/starboard/concurrent_strokes_converge.rs`):

```rust
#[rstest]
#[case::local(Network::Local)]
#[ignore = "mainnet: just e2e-mainnet"]
#[case::mainnet(Network::Mainnet)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn my_story(#[case] network: Network) -> Result<(), String> { /* ... */ }
```

- `just e2e <pattern>` runs `*_local` cases (local and direct-dial). Mainnet and testnet cases are `#[ignore]`d.
- `just e2e-mainnet <pattern>` runs `*_mainnet` cases with `--run-ignored only` (one at a time with the recipe’s pacing).
- Testnet cases run with the raw nextest command above (no `just` recipe yet).

## The display

On Linux the harness starts a private `Xvfb` for every run (`:90`..`:120`,
`1442x800x24`, `-nolisten tcp`) and gives the peer processes its `DISPLAY`; it kills
the server when the run ends. Your own `DISPLAY` is never used.

- `E2E_XVFB=/path/to/Xvfb` picks the binary; otherwise `Xvfb` must be on `PATH`.
- `E2E_DISPLAY=:99` reuses a server that is already running instead of starting one.

Tip for a machine with no X server and no root: download Xvfb without installing it
(`apt-get download xvfb`, then `dpkg -x` into a scratch directory) and point
`E2E_XVFB` at the extracted binary.

## Recording

Every e2e test can record its screen and post the video to Telegram:

```bash
just e2e-record              # local network, records and sends every test
just e2e-record two_peers    # one test
E2E_RECORD_DRY_RUN=1 just e2e-record   # encode, keep the file, do not send
just e2e-mainnet                # records by default (E2E_RECORD=0 turns it off)
```

A test opts in with two lines: `let mut recording = net.recording("<test name>");`
after the network is prepared, and `recording.mark_passed();` as the last statement
before `Ok(())`.

- One clip per test at `.local-run/brp-<stamp>/e2e-<test name>.mp4` (1442x800, 10
  fps, H.264). `.local-run/` is gitignored.
- The caption is `<test name> PASSED|FAILED — <duration>`. The verdict starts as
  `FAILED`; only `mark_passed()` turns it green, so an early `?`, a `return Err` or a
  panic produces a `FAILED` caption.
- `E2E_RECORD=1` starts the recorder; without it `net.recording` returns an inert
  guard and no ffmpeg process is spawned.
- `E2E_RECORD_DRY_RUN=1` prints the clip path and caption instead of sending.
  Telegram is silent when `TELEGRAM_BOT_TOKEN`/`TELEGRAM_CHAT_ID` are empty.
- `ffmpeg` (with libx264) comes from `E2E_FFMPEG` or `PATH`. A clip above 45 MiB is
  re-encoded once at a higher CRF; if it is still too large it is skipped with a
  message. Recording is Linux-only for now: Windows will capture the desktop with
  gdigrab later.

### Per-OS recipes

`e2e`, `e2e-record`, `e2e-mainnet`, `input-fidelity`, and the `*-demo` recipes
have per-OS variants (`[linux]` / `[windows]` / `[macos]` / `[unix]`), so
`just --list` shows one entry each. Linux keeps the current behaviour. Windows
`e2e` runs the same nextest selection without `VK_ICD_FILENAMES` and with
`E2E_WINDOW_MODE=on-top` (not read by the harness yet; windows stay on top and
gdigrab recording comes later). `input-fidelity` is Linux-only (XTest);
`e2e` on macOS is not supported yet.

Direct cargo needs `CARGO_TARGET_DIR=$HOME/.cache/cargo-target/freenet-libp2p-bevy-plugin`
(jemalloc rejects the space in the default path). `just` sets it for you.

Use `just --list`; raw cargo needs CARGO_TARGET_DIR (space in path), so prefer the recipes (`just t`, `just check-crate`).

## Other test targets

- `freenet_harness`: CRDT-law checks of the lobby contract (`just freenet-harness`).
- `contract_wire`: wire-format checks of the contract.
- `tests/lobby-room/{github,local}_checkpoint_board.rs`: checkpoint boards with
  their own unit tests.
