[unix]
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

[windows]
set shell := ["powershell.exe", "-NoLogo", "-Command"]

# Build outside `[R] Rust` (jemalloc's configure rejects spaces); persistent, portable.
export CARGO_TARGET_DIR := env("HOME") / ".cache/cargo-target/leyline"

# `just features` checks each package's feature sets in isolation ("selected"
# unification). Every set is its own copy of the dependency tree, so those checks go in
# a separate target dir with no incremental data; wipe it freely.
_isolated_check := "--target-dir " + quote(env("HOME") / ".cache/cargo-target/leyline-features") + " --config build.incremental=false --config 'resolver.feature-unification=\"selected\"'"

# `just wasm` checks each package's own wasm32 features, so it opts out of the
# workspace unification too. Its own target dir keeps those artifacts out of the
# main and features trees.
_wasm_check := "--target-dir " + quote(env("HOME") / ".cache/cargo-target/leyline-wasm") + " --config 'resolver.feature-unification=\"selected\"'"

# Toolchain: rust-toolchain.toml (nightly + wasm32-unknown-unknown).
# Extra tools: cargo-nextest, just, lele-lint / lele-bevy-lint.

# Headless Bevy previews use the software Vulkan driver for deterministic, clean teardown.
# Linux-only path: just evaluates only the taken branch's backtick, so non-Linux
# shells never run the `ls` (verified on 1.58: untaken `exit 1` backtick is skipped).
_lavapipe := if os() == "linux" { `ls /usr/share/vulkan/icd.d/lvp_icd*.json 2>/dev/null | head -n1` } else { "" }

# Log filter for e2e-mainnet: lobby_room=info keeps the tick markers the BRP
# checks read from the logs; freenet::config=info keeps the mainnet caption
# detection truthful.
e2e_log_filter := "warn,starboard=info,discovery=info,lobby_room=info,replica_sync=info,leyline_freenet::mtds::embedded_node=info,lobby_room_plugin::testing::bevy_systems=info,freenet::config=info,freenet::operations::connect=debug,freenet::ring=debug,freenet::operations::get=debug,freenet::operations::put=debug,polling=info,p2p=info,recording=info,testnet=info"

[doc('Show this recipe list.')]
default:
    @just --list --unsorted

[group('dev')]
[doc('Build the whole workspace (all targets, all features).')]
build:
    cargo build --workspace --all-targets --all-features

# PATTERN filters on the full test path; empty matches everything.
[group('dev')]
[doc('Run workspace tests matching PATTERN (nextest; empty matches all).')]
t PATTERN="" *FLAGS:
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --all-targets --all-features -E 'test(/{{ PATTERN }}/)' {{ FLAGS }}

# Builds only PACKAGE's test binaries: a workspace-wide `t` re-links every test binary
# (GBs of linker RAM) even for a one-test filter. Default while iterating.
[group('dev')]
[doc('Run tests of ONE package matching PATTERN (builds only that package).')]
tp PACKAGE PATTERN="" *FLAGS:
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run -p {{ PACKAGE }} --all-targets --all-features -E 'test(/{{ PATTERN }}/)' {{ FLAGS }}

# The worker profile hides the `*_plugin::tests` suites, which assemble whole apps, and the
# `*_preview` encode tests (the orchestrator's full `just test` covers them); the rest of a
# crate's rdeps still runs. rdeps(CRATE) includes CRATE itself.
[group('dev')]
[doc('Run the tests of CRATE and its reverse dependencies (no plugin/preview suites).')]
[unix]
t-worker CRATE:
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --profile worker --workspace --all-targets --all-features --no-tests=pass -E 'rdeps({{ CRATE }})'

# scripts/touched-filter.sh maps each changed src file to its module's tests; pass FILES to override.
[group('dev')]
[doc('Run the tests of the modules touched by the current git diff.')]
[unix]
t-touched:
    #!/usr/bin/env bash
    set -euo pipefail
    filter="$(scripts/touched-filter.sh)"
    packages=$(grep -oE 'package\([^)]*\)' <<<"$filter" | sed -E 's/package\((.*)\)/-p \1/' | sort -u | tr '\n' ' ')
    if [ -z "$packages" ]; then echo "t-touched: nothing touched"; exit 0; fi
    TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run $packages --lib --bins --all-features --no-tests=pass -E "$filter"

[group('dev')]
[doc('Clippy plus lele-lint for one package (e.g. just check-crate starboard).')]
check-crate CRATE:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{ CRATE }}" in
        leyline-vocabulary) dir=crates/vocabulary ;;
        lobby-room-contract) dir=crates/lobby-room/contract ;;
        leyline-protocols) dir=crates/protocols ;;
        leyline-freenet) dir=crates/freenet ;;
        leyline-e2e-orchestrator) dir=crates/e2e-orchestrator ;;
        leyline-libp2p) dir=crates/libp2p ;;
        lobby-room-plugin) dir=crates/lobby-room/plugin ;;
        lobby-room-shared) dir=crates/lobby-room/shared ;;
        lobby_room) dir=examples/lobby_room ;;
        starboard) dir=examples/starboard ;;
        input_fidelity_e2e) dir=tests/input-fidelity ;;
        lobby_room_e2e) dir=tests/lobby-room ;;
        starboard_e2e) dir=tests/starboard ;;
        *)
            echo "check-crate: unknown crate '{{ CRATE }}'; known: leyline-vocabulary lobby-room-contract leyline-protocols leyline-freenet leyline-e2e-orchestrator leyline-libp2p lobby-room-plugin lobby-room-shared lobby_room starboard input_fidelity_e2e lobby_room_e2e starboard_e2e" >&2
            exit 1
            ;;
    esac
    cargo clippy -p {{ CRATE }} --all-targets --all-features -- -D warnings
    lele-lint "$dir"

[group('dev')]
[doc('Check formatting (cargo fmt -- --check).')]
fmt:
    cargo fmt -- --check

[group('dev')]
[doc('Lint the whole workspace; warnings deny the gate.')]
clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

[group('dev')]
[doc('Run lele-lint over every workspace crate dir.')]
lint:
    lele-lint --config lele.toml --check crates/protocols
    lele-lint --config lele.toml --check crates/freenet
    lele-lint --config lele.toml --check crates/e2e-orchestrator
    lele-lint --config lele.toml --check crates/libp2p
    lele-lint --config lele.toml --check crates/lobby-room/plugin
    lele-lint --config lele.toml --check crates/lobby-room/contract
    lele-lint --config lele.toml --check crates/lobby-room/shared
    lele-lint --config lele.toml --check crates/vocabulary
    lele-lint crates/protocols
    lele-lint crates/freenet
    lele-lint crates/e2e-orchestrator
    lele-lint crates/libp2p
    lele-lint crates/lobby-room/plugin
    lele-lint crates/lobby-room/contract
    lele-lint crates/lobby-room/shared
    lele-lint crates/vocabulary

[group('dev')]
[doc('Run lele-bevy-lint over the Bevy crates.')]
bevy-lint:
    lele-bevy-lint --config lele.toml --check crates/protocols
    lele-bevy-lint --config lele.toml --check crates/e2e-orchestrator
    lele-bevy-lint --config lele.toml --check crates/lobby-room/plugin
    lele-bevy-lint crates/protocols
    lele-bevy-lint crates/e2e-orchestrator
    lele-bevy-lint crates/lobby-room/plugin

# Regenerate the mtds indexes after adding or removing #[atomic_delegates] shells.
[group('dev')]
[doc('Regenerate mtds indexes after adding/removing atomic shells.')]
sync-methods:
    lele-lint --sync-methods crates/protocols
    lele-lint --sync-methods crates/freenet
    lele-lint --sync-methods crates/e2e-orchestrator
    lele-lint --sync-methods crates/libp2p
    lele-lint --sync-methods crates/lobby-room/plugin
    lele-lint --sync-methods crates/lobby-room/contract
    lele-lint --sync-methods crates/lobby-room/shared

[group('gate')]
[doc('Run the full workspace test suite (nextest, lavapipe ICD).')]
test:
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --all-targets --all-features

[group('gate')]
[doc('Fast suite plus every preview (before UI pushes or a large batch).')]
test-all: test previews slow

# every feature combination users can pick must compile
[group('gate')]
[doc('Check every feature combination users can pick.')]
features:
    cargo check {{ _isolated_check }} -p leyline-protocols --no-default-features
    cargo check {{ _isolated_check }} -p leyline-protocols --no-default-features --features testing
    cargo check {{ _isolated_check }} -p leyline-protocols
    cargo check {{ _isolated_check }} -p leyline-e2e-orchestrator
    cargo check {{ _isolated_check }} -p leyline-libp2p
    cargo check {{ _isolated_check }} -p leyline-libp2p --features testing
    cargo check {{ _isolated_check }} -p leyline-freenet --no-default-features
    cargo check {{ _isolated_check }} -p leyline-freenet --features testing
    cargo check {{ _isolated_check }} -p leyline-freenet --features embedded-node
    cargo check {{ _isolated_check }} -p leyline-freenet
    cargo check {{ _isolated_check }} -p lobby-room-plugin --no-default-features
    cargo check {{ _isolated_check }} -p lobby-room-plugin --no-default-features --features testing
    cargo check {{ _isolated_check }} -p lobby-room-plugin
    cargo check {{ _isolated_check }} -p lobby-room-plugin --features testing
    cargo check --workspace --all-targets --all-features

[group('gate')]
[doc('Check the wasm32 targets (leyline-vocabulary, lobby-room-shared).')]
wasm:
    cargo check {{ _wasm_check }} -p leyline-vocabulary --target wasm32-unknown-unknown
    cargo check {{ _wasm_check }} -p lobby-room-shared --target wasm32-unknown-unknown

[group('gate')]
[doc('Run the full prek gate on all files (same as CI).')]
check:
    prek run --all-files

[group('gate')]
[doc('Full gate: build, features, check.')]
ci: build features check

[group('gate')]
[doc('Install the prek git hooks (one-time per clone).')]
setup:
    prek install -t pre-commit -t pre-push -t commit-msg

[doc('commit-msg hook: a commit that changes a real lele.toml must carry a Lele-Config-Request: trailer (the user request it implements).')]
lele-config-guard MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    changed=$(git diff --cached --name-only | grep -E '(^|/)lele\.toml$' | grep -vE '(^|/)(lele-lint-test-crates|rule_examples|interactions|tests/fixtures)/' || true)
    [ -z "$changed" ] && exit 0
    echo "lele.toml changed in this commit:" >&2
    git diff --cached --stat -- $changed >&2
    git diff --cached -- $changed | grep -E '^[+-][^+-]' | grep -E 'level|reason|exempt|path|replaced_by|\[' >&2 || true
    if ! grep -qE '^Lele-Config-Request: .+' "{{ MSG_FILE }}"; then
        echo "lele.toml changed: add a 'Lele-Config-Request: <what the user asked>' trailer. Agents: only when the user asked for this change in this conversation." >&2
        exit 1
    fi

# UI layer on the local network (real libp2p + FakeFreenet seam), default for e2e.
# Telegram stays silent. `just e2e direct_dial` runs one name pattern.
# Filter: only rstest local cases (`...::case_N_local`). Mainnet cases are
# `#[ignore]`d and selected by `just e2e-mainnet` with `--run-ignored only`.
# `--ignore-default-filter` is required because `.config/nextest.toml`'s default
# filter excludes e2e story/case tests inside e2e binaries.
[group('e2e')]
[doc('Run e2e BRP tests on the local network (optional name pattern).')]
[linux]
e2e TEST="":
    #!/usr/bin/env bash
    set -euo pipefail
    VK_ICD_FILENAMES={{ _lavapipe }} TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_local$/)' --all-features -- --nocapture

# Real freenet on loopback: each test spawns its own `freenet network --is-gateway`
# (testing::harness::TestNet) and the windows' embedded nodes join it. Needs a `freenet`
# binary matching the workspace pin (E2E_FREENET_BINARY=/path, else `freenet` on PATH).
# Testnet cases are `#[ignore]`d, so `--run-ignored only`. Gateway logs: .local-run/testnet/.
[group('e2e')]
[doc('Run e2e BRP tests against a local real-freenet test ring (optional name pattern).')]
[linux]
e2e-testnet TEST="":
    #!/usr/bin/env bash
    set -euo pipefail
    VK_ICD_FILENAMES={{ _lavapipe }} TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter --run-ignored only -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_testnet$/)' --all-features -- --nocapture

# Windows e2e is not supported yet and windows will be on top; gdigrab recording comes later.
# E2E_WINDOW_MODE is not read by the harness yet.
[group('e2e')]
[doc('Run e2e BRP tests on the local network (optional name pattern).')]
[windows]
e2e TEST="":
    $env:TELEGRAM_BOT_TOKEN=""; $env:TELEGRAM_CHAT_ID=""; $env:E2E_WINDOW_MODE="on-top"; cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_local$/)' --all-features -- --nocapture

[group('e2e')]
[doc('Run e2e BRP tests on the fake network (optional name pattern).')]
[macos]
e2e TEST="":
    #!/usr/bin/env bash
    set -euo pipefail
    echo "e2e on macOS is not supported yet" >&2
    exit 1

# UI layer on the local network, one recorded video per test sent to Telegram.
# Needs an Xvfb (E2E_XVFB=/path/to/Xvfb when it is not on PATH) and
# TELEGRAM_BOT_TOKEN + TELEGRAM_CHAT_ID (env or .env).
# Encode without sending: E2E_RECORD_DRY_RUN=1 just e2e-record
[group('e2e')]
[doc('Run e2e BRP tests on local, recording one video per test.')]
[linux]
e2e-record TEST="":
    #!/usr/bin/env bash
    set -euo pipefail
    E2E_RECORD=1 VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_local$/)' --all-features -- --nocapture

# Windows e2e is not supported yet and windows will be on top; gdigrab recording comes later.
# E2E_WINDOW_MODE is not read by the harness yet.
[group('e2e')]
[doc('Run e2e BRP tests on local, recording one video per test.')]
[windows]
e2e-record TEST="":
    $env:E2E_RECORD="1"; $env:E2E_WINDOW_MODE="on-top"; cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_local$/)' --all-features -- --nocapture

[group('e2e')]
[doc('Run e2e BRP tests on fake, recording one video per test.')]
[macos]
e2e-record TEST="":
    #!/usr/bin/env bash
    set -euo pipefail
    echo "e2e on macOS is not supported yet" >&2
    exit 1

# The matching BRP tests on the public network, one at a time with PAUSE seconds
# between them (the 90 s gap lets the previous test's peers leave the ring).
# Repeats the whole selection RUNS times with PAUSE between runs (never before
# the first); counts how many runs had failures and exits 1 if any did.
# Records every test and sends its video to Telegram unless E2E_RECORD=0 / E2E_RECORD_DRY_RUN=1.
# `--ignore-default-filter` is required because `.config/nextest.toml`'s default
# filter excludes e2e story/case tests inside e2e binaries.
[group('e2e')]
[doc('Run e2e BRP tests on mainnet, RUNS times, PAUSE s apart.')]
[linux]
e2e-mainnet TEST="" PAUSE="90" RUNS="1":
    #!/usr/bin/env bash
    set -euo pipefail
    # LOBBY_RUST_LOG default is loop-only; an exported value still wins.
    export LOBBY_RUST_LOG="${LOBBY_RUST_LOG:-{{ e2e_log_filter }}}"
    export E2E_RECORD="${E2E_RECORD:-1}"
    names="$(cargo nextest list -p lobby_room_e2e -p starboard_e2e --test e2e --all-features --run-ignored only --ignore-default-filter --message-format oneline -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_mainnet$/)' 2>/dev/null | sed -n 's/^lobby_room_e2e::e2e //p; s/^starboard_e2e::e2e //p')"
    if [ -z "$names" ]; then
        echo "e2e-mainnet: no test matches '{{ TEST }}'" >&2
        exit 1
    fi
    bad_runs=0
    for run in $(seq 1 {{ RUNS }}); do
        if [ "$run" -gt 1 ]; then sleep {{ PAUSE }}; fi
        echo "e2e-mainnet: run $run of {{ RUNS }}"
        first=1
        failed=()
        while IFS= read -r name; do
            if [ "$first" = 0 ]; then sleep {{ PAUSE }}; fi
            first=0
            echo "e2e-mainnet: $name"
            if ! VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E "test(=$name)" --all-features --run-ignored only -- --nocapture; then
                failed+=("$name")
            fi
        done <<< "$names"
        if [ "${#failed[@]}" -gt 0 ]; then
            echo "e2e-mainnet: run $run: ${#failed[@]} failed:" >&2
            printf '  %s\n' "${failed[@]}" >&2
            bad_runs=$((bad_runs + 1))
        else
            echo "e2e-mainnet: run $run passed"
        fi
    done
    echo "e2e-mainnet: $bad_runs of {{ RUNS }} runs had failures"
    [ "$bad_runs" = 0 ]

# Windows e2e is not supported yet and windows will be on top; gdigrab recording comes later.
# E2E_WINDOW_MODE is not read by the harness yet.
[group('e2e')]
[doc('Run e2e BRP tests on mainnet, RUNS times, PAUSE s apart.')]
[windows]
e2e-mainnet TEST="" PAUSE="90" RUNS="1":
    if (-not $env:LOBBY_RUST_LOG) { $env:LOBBY_RUST_LOG = '{{ e2e_log_filter }}' }
    if (-not $env:E2E_RECORD) { $env:E2E_RECORD = '1' }
    $env:E2E_WINDOW_MODE="on-top"; $names = cargo nextest list -p lobby_room_e2e -p starboard_e2e --test e2e --all-features --run-ignored only --ignore-default-filter --message-format oneline -E 'test(/{{ TEST }}/) & test(/::case_[0-9]+_mainnet$/)' | ForEach-Object { $_ -replace '^lobby_room_e2e::e2e ', '' -replace '^starboard_e2e::e2e ', '' } | Where-Object { $_ -ne '' }
    if (-not $names) { Write-Host "e2e-mainnet: no test matches '{{ TEST }}'"; exit 1 }
    $bad_runs = 0
    for ($run = 1; $run -le {{ RUNS }}; $run++) { if ($run -gt 1) { Start-Sleep -Seconds {{ PAUSE }} }; Write-Host "e2e-mainnet: run $run of {{ RUNS }}"; $first = 1; $failed = @(); foreach ($name in $names) { if ($first -eq 0) { Start-Sleep -Seconds {{ PAUSE }} }; $first = 0; Write-Host "e2e-mainnet: $name"; cargo nextest run -p lobby_room_e2e -p starboard_e2e --no-fail-fast -j 1 --test e2e --ignore-default-filter -E "test(=$name)" --all-features --run-ignored only -- --nocapture; if ($LASTEXITCODE -ne 0) { $failed += $name } }; if ($failed.Count -gt 0) { Write-Host "e2e-mainnet: run ${run}: $($failed.Count) failed"; $failed | ForEach-Object { Write-Host "  $_" }; $bad_runs++ } else { Write-Host "e2e-mainnet: run $run passed" } }
    Write-Host "e2e-mainnet: $bad_runs of {{ RUNS }} runs had failures"
    if ($bad_runs -ne 0) { exit 1 }

[group('e2e')]
[doc('Run e2e BRP tests on mainnet, RUNS times, PAUSE s apart.')]
[macos]
e2e-mainnet TEST="" PAUSE="90" RUNS="1":
    #!/usr/bin/env bash
    set -euo pipefail
    echo "e2e on macOS is not supported yet" >&2
    exit 1

# Input-fidelity e2e: proves the synthetic e2e input writes the same Bevy input
# messages as real XTest input. Starts its own Xvfb (never :0); prints the diff
# when the two logs disagree. Repeat and SameFrame stay synthetic-only (see SYNTHETIC_ONLY_SCRIPT).
[group('e2e')]
[doc('Prove synthetic e2e input matches real XTest input.')]
[linux]
input-fidelity TEST="synthetic_input_matches_real_os_input":
    #!/usr/bin/env bash
    set -euo pipefail
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run -p input_fidelity_e2e --test e2e --all-features --run-ignored all -j 1 -E 'test(/{{ TEST }}/)' -- --nocapture

[group('e2e')]
[doc('Prove synthetic e2e input matches real XTest input.')]
[windows]
input-fidelity TEST="synthetic_input_matches_real_os_input":
    Write-Host "input-fidelity is Linux-only (XTest)"; exit 1

[group('e2e')]
[doc('Prove synthetic e2e input matches real XTest input.')]
[macos]
input-fidelity TEST="synthetic_input_matches_real_os_input":
    #!/usr/bin/env bash
    set -euo pipefail
    echo "input-fidelity is Linux-only (XTest)" >&2
    exit 1

# Contract CRDT-law suite (freenet-contract-harness) against the lobby contract.
[group('e2e')]
[doc('Run the contract CRDT-law suite against the lobby contract.')]
freenet-harness:
    cargo nextest run -p lobby_room_e2e --test freenet_harness --all-features --run-ignored all -- --nocapture

[group('demo')]
[doc('Run the lobby_room example detached (defaults: --username lele --ui default).')]
[unix]
lobby-room-demo *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -n "{{ ARGS }}" ]; then just _detached lobby_room {{ ARGS }}; else just _detached lobby_room --username lele --ui default; fi

[group('demo')]
[doc('Run the lobby_room example detached (defaults: --username lele --ui default).')]
[windows]
lobby-room-demo *ARGS:
    if ('{{ ARGS }}' -ne '') { just _detached lobby_room {{ ARGS }} } else { just _detached lobby_room --username lele --ui default }

[group('demo')]
[doc('Run the starboard example detached (default: --username lele).')]
[unix]
starboard-demo *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -n "{{ ARGS }}" ]; then just _detached starboard {{ ARGS }}; else just _detached starboard --username lele; fi

[group('demo')]
[doc('Run the starboard example detached (default: --username lele).')]
[windows]
starboard-demo *ARGS:
    if ('{{ ARGS }}' -ne '') { just _detached starboard {{ ARGS }} } else { just _detached starboard --username lele }

[private]
[unix]
_detached BIN *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build -p {{ BIN }}
    mkdir -p .local-run
    log=".local-run/{{ BIN }}.log"
    setsid "$CARGO_TARGET_DIR/debug/{{ BIN }}" {{ ARGS }} >"$log" 2>&1 &
    echo "{{ BIN }} running detached - log: $log"

[private]
[windows]
_detached BIN *ARGS:
    cargo build -p {{ BIN }}
    New-Item -ItemType Directory -Force -Path .local-run | Out-Null
    $log = ".local-run/{{ BIN }}.log"
    Start-Process -FilePath "$env:CARGO_TARGET_DIR/debug/{{ BIN }}.exe" -ArgumentList '{{ ARGS }}' -RedirectStandardOutput $log -RedirectStandardError $log
    Write-Host "{{ BIN }} running detached - log: $log"

[group('previews')]
[doc('Render UI previews; pass --resend to re-send every preview to Telegram.')]
previews *FLAGS:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ " {{ FLAGS }} " == *" --resend "* ]]; then export LELE_PREVIEW_RESEND_ALL=1; fi
    LP_NUM_THREADS=4 VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --all-targets --all-features --ignore-default-filter -E 'test(/_(png|scene|mp4)_preview(::|$)/)'

[group('gate')]
[doc('Every *_slow test (over 30 s; not in just test).')]
slow *FLAGS:
    VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --all-targets --all-features --ignore-default-filter -E 'test(/_slow(::|$)/)' {{ FLAGS }}

# The only way to rebuild the lobby contract wasm. build.rs was removed because it
# inherited RUSTC_WORKSPACE_WRAPPER=clippy-driver from `cargo clippy`, which rebuilt
# the same source to different bytes. This recipe clears the wrappers so the output
# is repeatable, then copies the result over the canonical committed file.
[group('tools')]
[doc('Rebuild the lobby contract wasm (repeatable bytes) and refresh the committed file.')]
contract:
    #!/usr/bin/env bash
    set -euo pipefail
    env -u RUSTC_WRAPPER -u RUSTC_WORKSPACE_WRAPPER -u CLIPPY_ARGS cargo build -p lobby-room-contract --release --target wasm32-unknown-unknown --config 'resolver.feature-unification="selected"'
    cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/lobby_room_contract.wasm" crates/lobby-room/contract/lobby_room_contract.wasm
    wc -c crates/lobby-room/contract/lobby_room_contract.wasm
    sha256sum crates/lobby-room/contract/lobby_room_contract.wasm

[group('tools')]
[doc('Print a fresh game id (lobby/token namespace).')]
new-game-id:
    cargo run -p leyline-vocabulary --bin new-game-id

# Reject AI attribution trailers in commit messages (commit-msg hook).
no-coauthor MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    if grep -qiE '^(Co-Authored-By:|.*Generated with \[?Claude)' "{{ MSG_FILE }}"; then
        echo "Commit message has an AI attribution trailer (Co-Authored-By / Generated with). Remove it." >&2
        exit 1
    fi
