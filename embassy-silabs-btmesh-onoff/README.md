# embassy-silabs-btmesh-onoff

Bluetooth Mesh Generic OnOff node on **BRD4186C** / **BRD4187C**, based on [`embassy-silabs-btmesh-empty`](../embassy-silabs-btmesh-empty/). Press **BTN0** to publish ON or **BTN1** to publish OFF. Incoming Set messages control **LED1**. LED0 is still the heartbeat, and the LCD shows provisioning status.

## Prerequisites

Use a Simplicity SDK installation with the BLE and Mesh libraries (2026.12 layout), Python 3 for SDK generators, and the same Rust and Arm GCC toolchains as [`embassy-silabs-bt-empty`](../embassy-silabs-bt-empty/README.md):

```bash
export SILABS_SDK=/path/to/simplicity-sdk
```

Target: `thumbv8m.main-none-eabi`. Flash via probe-rs (see `.cargo/config.toml`).

## Build for a board

### BRD4186C (default, +10 dBm / EFR32MG24B210)

```bash
cd embassy-silabs-btmesh-onoff
cargo build --release
cargo run --release
```

The checked-in probe runner uses `EFR32MG24B210F1536IM48`.

### BRD4187C (+20 dBm / EFR32MG24B220)

```bash
cd embassy-silabs-btmesh-onoff
cargo build --release --no-default-features --features btmesh-onoff,board-brd4187c,lcd
CARGO_TARGET_THUMBV8M_MAIN_NONE_EABI_RUNNER='probe-rs run --chip EFR32MG24B220F1536IM48 --chip-description-path target-desc/EFR32MG24_Series.yaml' \
cargo run --release --no-default-features --features btmesh-onoff,board-brd4187c,lcd
```

Build this firmware separately from the other examples so Cargo does not unify their SDK features and composition.

## Device Composition Data

Element 0 in the [composition](config/btmeshconf/dcd_config.btmeshconf) contains Configuration Server (`0x0000`), Health Server (`0x0002`), Generic OnOff Server (`0x1000`), and Generic OnOff Client (`0x1001`). The firmware uses the public `sl_btmesh_api.h` bindings for both OnOff models.

## Configure and test

1. Provision the board. If you are switching an already-provisioned board from the empty example, remove/reset the old node and provision again so the provisioner reads the new composition.
2. Bind the same AppKey to this node’s OnOff Client and to the destination OnOff Server. Set the client’s publication address to the destination element’s unicast address, or to a group the destination server subscribes to. The buttons send unacknowledged Set messages.
3. Press BTN0 and BTN1 and check the destination state and the `OnOff Set published` RTT logs. To test reception, bind an AppKey to this board’s OnOff Server and send it a Set from another client. LED1 should update and RTT should log `OnOff Set received`.

The local LED state starts OFF after reboot; the Mesh stack retains the node’s provisioned network configuration.
