//! Bluetooth Mesh (provisionee node on top of the BLE stack).
//!
//! Enable the `btmesh` feature (implies `ble`). Mesh shares the same
//! [`crate::ble::step`] pump as the BLE host.

pub use crate::ble;
/// Raw bindings to the public SDK `sl_btmesh_api.h` API.
pub use silabs_btmesh_sys as raw;
