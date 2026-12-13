# CLAUDE.md

Rust library for building Zigbee nodes (coordinator / router) on ESP32-C6, on top of Espressif's `esp-zigbee-sdk` 2.x (C). Stack: ESP-IDF 6.1.x + `esp-idf-sys/-svc/-hal` (std, FreeRTOS), Embassy async on the application side.

Current focus:

- **{user fills in here}**

Previous focus (achieved):

- `apps/demo/2` — an IAS CIE coordinator reading a Wiser CCT591011 door/window sensor.
	- Works. ✅


## Layers (workspace: raw, api, apps, config)

- `raw/` (`ezb-node-raw`): bindgen bindings (`wrap.h`, `build.rs`) plus thin hand-written helpers on the
  bindgen types in `bindings.rs` (constructors, `Default` impls, conversions); filtering — `raw/src/lib.rs`
  re-exports just what `api` needs. **Rule: nothing from `raw` may leak to `apps`**; `api` wraps everything
  the application sees. No Rust features (see DESIGN.md).
  This is the `ESP_IDF_SYS_ROOT_CRATE`, so `[package.metadata.esp-idf-sys]` lives here.
- `config/` (`ezb-node-config`): host-side library, NOT an ESP-IDF project. Turns `app.toml` into Rust
  source (`apps/demo/**/.conf.rs` — generated, git-ignored, never edit by hand). Used as a
  build-dependency.
- `api/` (`ezb-node`): Rust-native API. C types/functions must NOT leak into the public interface.
  Features (documentation + API visibility, not binary size; see `api/Cargo.toml`): role (`coordinator` / `router`),
  our endpoint's device type (`dt_*`), remote cluster access (`remote_cl_*`, one source file each), remote device
  types (`remote_dt_*` = bundles of `remote_cl_*`). `cd api && just build-all` builds both roles with all and with
  minimal features.
- `apps/`: demos (`demo/1/light`, `demo/1/switch`, `demo/2`) plus shared `src/`. The application owns
  `sdkconfig.defaults` and `partitions.csv`.

Dependency direction: apps → api → (raw, config). Do not use `raw` types in `apps` code.

## Cargo configuration and symlinks

- Single source of truth: `.cargo/config.espidf.toml` (target `riscv32imac-esp-espidf`,
  `ESP_IDF_VERSION`, `ESP_IDF_COMPONENTS`, runner = espflash).
- `api/.cargo/config.toml`, `apps/.cargo/config.toml` and `raw/.cargo/config.toml` are SYMLINKS to it.
  Edit only the original; never replace a symlink with a regular file. There is intentionally no
  root-level `.cargo/config.toml` (`config/` is a host crate).
- Therefore always build from a sub-project directory (`cd apps`, etc.), not from the workspace root.
- The target directory is global (in the VM: `~/target`); `cargo metadata` reports the path.

**Important advice for agent:**

- Rust target folder is common for all projects at `~/target` (not the usual `./target`).
- Avoid `cargo clean` unless really needed; clean builds take >1min, due to `esp-idf-sys`. A clean build should be needed only after ESP-IDF version changes, and/or for build debugging.
- `Justfile`s are developer helpers and the source of truth for build commands, but documentation (`README`s etc.) aims at prefering raw `cargo` commands.
  - The developer *may* leave HTML comments in `.md` files explaining the intent of a section/command. Use them to tell a real documentation error (compared to the `Justfile` contents) from an intentional difference; point out real errors, don't fix doc/Justfile drift unasked.

## Commands

Allowed without asking (build / check only):
- `cd config && just build`, `cargo test` (host)
- `cd api && just build` / `just build-all`
- `cd apps && just lb | sb | db` (light / switch / door build). A full build is slow (minutes):
  run it in the background and tell the user.
- `cargo check` / `cargo clippy` in sub-projects (same features as in `apps/Justfile`).
- `tools/check-docs.sh` (read-only; only runs `just --dry-run`).

ASK FIRST (or leave for the user to run):
- `cargo clean`, `rm -rf ~/target …`, `rm -rf ~/.espressif` — rebuilding ESP-IDF takes long and
  downloads ~5 GB.
- ANYTHING that flashes or touches the device: `espflash …`, `cargo run`, `just lr | sr | dr`
  (`cargo run` uses the runner `espflash flash --monitor`), `idf.py`. A devkit is attached, but the
  user runs flashing and monitoring manually and pastes the logs into the conversation.
- Changes to `ESP_IDF_VERSION` / `ESP_IDF_COMPONENTS` / `sdkconfig.defaults` / `partitions.csv`
  (they force a full ESP-IDF rebuild or change the flash layout).
- Commits and pushes only on request.

## Code style

- Use `Self` inside impl blocks instead of repeating the type name (DETAILS.md).
- Toolchain: nightly (`rust-toolchain.toml`), edition 2024, `rust-version = "1.99"`.
- `unsafe` FFI calls only in the `api` layer; wrap C return codes with `EzbError::wrap` / `EspError::wrap`.
- C calls from the application thread must hold `ZigbeeGuard::acquire()` (see `api/src/node/mod.rs`,
  `NodeApi`).
- Zigbee callbacks (`api/src/node/zigbee_task.rs`) must not block; they convert the event and send it
  to `CHANNEL`.
- One Zigbee cluster (or protocol feature) per source file, e.g. `apps/demo/2/my_coordinator/ias_zone_client.rs`
  and `power_config_client.rs`, `api/src/node/node_api/remote_cl_ias_zone.rs`. Keeps the whole manageable for humans;
  don't merge such files, and add a new file for a new cluster.
- Comment conventions: `tbd.` = open item, `#feedback` = feedback for Espressif, `//r` = removed/old,
  `#[cfg(false)]` = parked code.

## Documentation

README.md (overview), DESIGN.md, DETAILS.md, TRACK.md (upstream tracking), TODO_AI.md (open design questions, in Finnish), `apps/README.md`, `apps/demo/2/README.md`, `DEVS/`.

- `DEVS/` has more informal (casual) notes to other developers. It shall not be referenced from the rest of the repo.

- `docs/Zigbee_<topic>.md`

	- A protocol note for each non-trivial Zigbee use case, so that a developer gets the protocol without reading the Zigbee spec. (e.g. `docs/Zigbee_ias_cie.md`).
	- Map each step to the `ezb-node` API; mark unverified assumptions as *(unverified)*. Write/update one when implementing such a use case.

	- There does not need to be a link to such `.md` file. Human developers (who it's for) are expected to find it on their own.
