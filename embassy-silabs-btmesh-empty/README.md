# embassy-silabs-btmesh-empty

Bluetooth Mesh provisionee on **BRD4186C** / **BRD4187C** (EFR32MG24), using the Silicon Labs Mesh stack on top of the same Embassy BLE runtime as the BLE example.

## Stack and application API

Applications can use `embassy_silabs::btmesh::raw` for the public `sl_btmesh_api.h` bindings, and `silabs_bluetooth_sys` for the public `sl_bt_api.h` bindings. The example handles Mesh events in `src/mesh_app.rs`.

The shared event pump forwards BLE events to the Mesh stack before the app sees them. After BLE startup, the app calls `sl_btmesh_node_init()` from the pump task. When the node reports that it is unprovisioned, the pump starts both PB-ADV and PB-GATT. The app does not start a separate BLE advertiser or add custom Mesh models.

## Prerequisites

Use a Simplicity SDK installation with the BLE and Mesh libraries (2026.12 layout), Python 3 for SDK generators, and the same Rust and Arm GCC toolchains as [`embassy-silabs-bt-empty`](../embassy-silabs-bt-empty/README.md):

```bash
export SILABS_SDK=/path/to/simplicity-sdk
```

Target: `thumbv8m.main-none-eabi`. Flash via probe-rs (see `.cargo/config.toml`).

## Build for a board

### BRD4186C (default, +10 dBm / EFR32MG24B210)

```bash
cd embassy-silabs-btmesh-empty
cargo build --release
cargo run --release
```

The checked-in probe runner uses `EFR32MG24B210F1536IM48`.

### BRD4187C (+20 dBm / EFR32MG24B220)

```bash
cd embassy-silabs-btmesh-empty
cargo build --release --no-default-features --features btmesh-empty,board-brd4187c,lcd
CARGO_TARGET_THUMBV8M_MAIN_NONE_EABI_RUNNER='probe-rs run --chip EFR32MG24B220F1536IM48 --chip-description-path target-desc/EFR32MG24_Series.yaml' \
cargo run --release --no-default-features --features btmesh-empty,board-brd4187c,lcd
```

## Relation to `embassy-silabs-bt-empty`

This crate reuses the board features, memory layout, and BLE platform runtime of [`embassy-silabs-bt-empty`](../embassy-silabs-bt-empty/). The SDK initialization and linker hooks live in `silabs-csdk`; they are not application APIs.

See [`embassy-silabs-bt-empty/NOTES.md`](../embassy-silabs-bt-empty/NOTES.md) for linker wraps and BLE bring-up details.

## Device Composition Data

The build generates Mesh DCD Page 0 from [`silabs-csdk/btmesh/dcd_config.btmeshconf`](../silabs-csdk/btmesh/dcd_config.btmeshconf). Element 0 (`Main`) contains the Configuration Server (`0x0000`) and Health Server (`0x0002`). There are no additional elements or models. DCD is read after provisioning; it is not part of the unprovisioned advertisement.

On an unprovisioned board, RTT logs the provisioning UUID and `mesh unprovisioned beaconing start accepted (PB-ADV + PB-GATT)`, and the LCD shows `Unprovisioned` / `Beaconing...`. Look for the UUID in Mesh Provisioning service data (`0x1827`, PB-GATT) or a Mesh Beacon advertising field (`0x2B`, PB-ADV). When provisioning completes, RTT logs the assigned unicast address and the LCD switches to `Provisioned`. After reboot, expect the same LCD status, `mesh node initialized; provisioned=true` in RTT, and no unprovisioned beacon.
